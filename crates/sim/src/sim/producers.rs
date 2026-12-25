//! Production in the sim (`crate::production` has the state and the rules it runs): the application of
//! `Command::Production`, whose gate is `producers/queuing.rs`, the producers' step of the economy phase
//! (`producers/step.rs`, with the start check of), the release of a finished unit
//! (`producers/release.rs`; a vehicle's parking round a taken rally point, `producers/park.rs`), and the
//! refund when a producer leaves the game. A producer that holds units makes them of its units inside
//! (`producers/pool.rs`). A Temple researches on its queue, staffed by the units inside
//! (`producers/research.rs`).

mod park;
pub(super) mod pool;
mod queuing;
mod release;
mod research;
mod step;
#[cfg(test)]
mod tests;

pub(super) use release::exit_half;

use super::Sim;
use crate::defs::ProductionDef;
use crate::economy::{ArmyResource, Price, Refund};
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::object::Object;
use crate::orders::Target;
use crate::production::{Production, ProductionStatus, QueueEntry, Rally, Refusal};

/// A `Command::Production` that passed the gate, with what the checks resolved.
pub(super) enum ProductionPlan {
    /// `accepted` queue `entry` and pay for it, in this order, each reserving the units listed with
    /// it (a pool producer's, `producers/pool.rs`; none elsewhere); `refused` don't.
    Train {
        entry: QueueEntry,
        accepted: Vec<(ObjectId, Vec<ObjectId>)>,
        refused: Vec<(ObjectId, Refusal)>,
    },
    /// The producers with something queued, in id order.
    Cancel(Vec<ObjectId>),
    /// The producers, in id order, and the target as the gate resolved it.
    SetRally(Vec<ObjectId>, Target),
}

/// A producer and what its type produces.
fn producer(o: &Object) -> Option<(&Production, &'static ProductionDef)> {
    let def = o.def().structure.as_ref()?.production.as_ref()?;
    Some((o.production.as_ref()?, def))
}

/// Sets the RallyPoint of `o`, a building of a type that has one (`crate::production::takes_rally`), to
/// `rally`. An unfinished one's production waits for its completion (`super::transform::hold_back`), but not its rally
/// point (RallyPoint state must exist from the start of construction): until then a production
/// of its own holds the rally point alone, nothing queued, which its completion keeps (`Sim::start_functions`), and it
/// has none while it has no rally point, so that the states of games that set no such rally point are as they were
/// before (the goldens). A Tunnel, which produces nothing, holds it on its `TunnelState`, which it has from the start
/// of its construction (`TunnelState::rally`).
fn set_rally(o: &mut Object, rally: Option<Rally>) {
    if let Some(tunnel) = &mut o.tunnel {
        tunnel.rally = rally;
    } else if o.is_operational() {
        if let Some(production) = &mut o.production {
            production.rally = rally;
        }
    } else {
        o.production = rally.map(|rally| Production {
            rally: Some(rally),
            ..Production::default()
        });
    }
}

/// The event of `producer`'s entry `entry` leaving its queue unmade, with `refund` Space Crystals back (X, or the
/// producer leaving the game): a unit's `SimEvent::ProductionCancelled`, a Release's `SimEvent::ReleaseCancelled`
/// and an augmentation order's `SimEvent::AugmentCancelled`, which name the unit they had
/// reserved, `reserved`'s first, and a research's `SimEvent::ResearchCancelled`.
pub(super) fn cancelled(producer: ObjectId, entry: QueueEntry, reserved: &[ObjectId], refund: u32) -> Option<SimEvent> {
    match entry {
        QueueEntry::Unit(kind) => Some(SimEvent::ProductionCancelled { producer, kind, refund }),
        QueueEntry::Release => Some(SimEvent::ReleaseCancelled {
            producer,
            unit: *reserved.first()?,
        }),
        QueueEntry::Augment { order } => Some(SimEvent::AugmentCancelled {
            producer,
            unit: *reserved.first()?,
            order,
            refund,
        }),
        QueueEntry::Research { tech } => Some(SimEvent::ResearchCancelled { producer, tech, refund }),
    }
}

impl Sim {
    /// What producer `id` is working on (`factions/gdo/structures/barracks.md > BarracksInstanceState`:
    /// CurrentBuild and CurrentBuildProgress), for the interface: `None` for an object that produces nothing or has
    /// an empty queue. `waiting` says the unit is finished and held inside because the exit doorway is occupied
    /// (shown at 100%); `blocked` names the army cap the unit waits for at 0% (
    /// The owner's Unit Control or Beacon Capacity).
    pub fn production_status(&self, id: ObjectId) -> Option<ProductionStatus> {
        let o = self.objects.get(&id)?;
        let (production, def) = producer(o)?;
        let faction = o.owner.and_then(|owner| self.player(owner)).map(|p| p.faction);
        production.status(def, faction.map(ArmyResource::of))
    }

    /// Applies a checked `Command::Production` of `player`.
    pub(super) fn apply_production(&mut self, player: PlayerId, plan: ProductionPlan) {
        match plan {
            ProductionPlan::Train {
                entry,
                accepted,
                refused,
            } => {
                for (id, units) in accepted {
                    let price = self.objects.get(&id).and_then(producer);
                    let Some(price) = price.map(|(_, def)| Price {
                        crystals: entry.cost(def),
                        supplies: entry.supplies(def),
                        flux: entry.flux(def),
                        alloys: entry.alloys(def),
                        essence: entry.essence(def),
                        recruits: 0,
                    }) else {
                        continue;
                    };
                    let event = match (entry, units.first()) {
                        (QueueEntry::Unit(kind), _) => SimEvent::ProductionQueued { producer: id, kind },
                        (QueueEntry::Release, Some(&unit)) => SimEvent::ReleaseQueued { producer: id, unit },
                        (QueueEntry::Augment { order }, Some(&unit)) => SimEvent::AugmentQueued {
                            producer: id,
                            unit,
                            order,
                        },
                        (QueueEntry::Research { tech }, _) => SimEvent::ResearchQueued { producer: id, tech },
                        (QueueEntry::Release | QueueEntry::Augment { .. }, None) => continue,
                    };
                    // The player pays 50 Space Crystals and the Peacekeeper joins the BuildQueue (the gate checked the
                    // bank, each producer after what the ones before it took); a Release is free, an augmentation order
                    // paid as a unit is (queuing pays at once). A recipe's Supplies, Flux, Alloys and Essence
                    // with its crystals, all or none.
                    let paid = (self.players.iter_mut().find(|p| p.id == player)).is_some_and(|p| p.pay(price));
                    if !paid {
                        continue;
                    }
                    if let Some(production) = self.objects.get_mut(&id).and_then(|o| o.production.as_mut()) {
                        production.push(entry, units);
                        self.events.push(event);
                    }
                }
                if let QueueEntry::Unit(kind) = entry {
                    self.events
                        .extend(refused.into_iter().map(|(id, reason)| SimEvent::ProductionRefused {
                            producer: id,
                            kind,
                            reason,
                        }));
                }
            }
            ProductionPlan::Cancel(producers) => {
                for id in producers {
                    let Some(o) = self.objects.get_mut(&id) else {
                        continue;
                    };
                    let def = o.def().structure.as_ref().and_then(|s| s.production.as_ref());
                    let Some((entry, reserved)) = o.production.as_mut().and_then(Production::cancel_last) else {
                        continue;
                    };
                    // The last entry leaves the BuildQueue and its full cost is refunded to the player. The army cost
                    // goes with the unit in production, and a waiting one never took any, so it cancels for a full
                    // refund. A pool producer's entry returns its reserved Recruit to StoredRecruits
                    // (`factions/cults/structures/armory.md > ObjectInterfaceState[Armory]`). Its Supplies, Flux,
                    // Alloys and Essence are refunded with its crystals.
                    let refund = Refund::Full.of(def.map_or(0, |def| entry.cost(def)));
                    let supplies = Refund::Full.of(def.map_or(0, |def| entry.supplies(def)));
                    let flux = Refund::Full.of(def.map_or(0, |def| entry.flux(def)));
                    let alloys = Refund::Full.of(def.map_or(0, |def| entry.alloys(def)));
                    let essence = Refund::Full.of(def.map_or(0, |def| entry.essence(def)));
                    if let Some(p) = self.players.iter_mut().find(|p| p.id == player) {
                        p.refund(Price {
                            crystals: refund,
                            supplies,
                            flux,
                            alloys,
                            essence,
                            recruits: 0,
                        });
                    }
                    self.unreserve(&reserved);
                    self.events.extend(cancelled(id, entry, &reserved, refund));
                }
            }
            ProductionPlan::SetRally(producers, target) => {
                for id in producers {
                    let rally = match target {
                        Target::Point(p) => Some(Rally::Point(p)),
                        // Setting a production building's rally point on the building itself
                        // clears it (RallyPoint = None).
                        Target::Object(target) if target == id => None,
                        Target::Object(target) => self.rally_on(player, target),
                    };
                    if let Some(o) = self.objects.get_mut(&id) {
                        set_rally(o, rally);
                    }
                }
            }
        }
    }

    /// `factions/gdo/structures/barracks.md > Destroyed while producing`: object `id` is about to leave the game. If it
    /// produces units, its whole BuildQueue is refunded to its owner as if cancelled, the unit in production and a
    /// finished one still waiting inside included: the full Space Crystals cost of each. Of their army cost only the
    /// unit in production's goes, being the only one that took any; a producer that waited for room frees nothing. A
    /// pool producer's entries give their units back to the pool (`Sim::unreserve`), which come out as they are,
    /// Recruits, when the building leaves the game (`factions/cults/economy.md > Cults Building Mechanics > Evacuation
    /// on Destruction`; `sim/holding/evacuation.rs`): all but a finished one, which the evacuation took off the queue
    /// first, its unit coming out trained.
    pub(super) fn refund_production(&mut self, id: ObjectId) {
        let Some(o) = self.objects.get_mut(&id) else {
            return;
        };
        let def = o.def().structure.as_ref().and_then(|s| s.production.as_ref());
        let (Some(production), Some(def)) = (&mut o.production, def) else {
            return;
        };
        let owner = o.owner;
        for (entry, reserved) in production.take_queue() {
            let refund = Refund::Full.of(entry.cost(def));
            // Its Supplies, Flux, Alloys and Essence with its crystals, as if cancelled.
            let supplies = Refund::Full.of(entry.supplies(def));
            let flux = Refund::Full.of(entry.flux(def));
            let alloys = Refund::Full.of(entry.alloys(def));
            let essence = Refund::Full.of(entry.essence(def));
            if let Some(p) = self.players.iter_mut().find(|p| Some(p.id) == owner) {
                p.refund(Price {
                    crystals: refund,
                    supplies,
                    flux,
                    alloys,
                    essence,
                    recruits: 0,
                });
            }
            self.unreserve(&reserved);
            self.events.extend(cancelled(id, entry, &reserved, refund));
        }
    }
}
