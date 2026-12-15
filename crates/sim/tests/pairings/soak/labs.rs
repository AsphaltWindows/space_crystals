//! The GDO, Syndicate and Cults sides' research in the soak's fight (`super::fight`, [`Labs`]): the GDO's Arsenal,
//! Career Campus, Advanced Mechanics and Propulsion Labs (`factions/gdo/structures/propulsion_labs.md > Research`), and
//! the Syndicate's Optics Lab, Chemical Plant, Null Chamber, Forge and Orbital Command
//! (`factions/syndicate/structures/optics_lab.md > Research`, `factions/syndicate/structures/chemical_plant.md >
//! Research`, `factions/syndicate/structures/null_chamber.md > Research`, `factions/syndicate/structures/forge.md >
//! Research`, `factions/syndicate/structures/orbital_command.md > Research`), among their extras, queue their
//! technologies at random through the real commands, paid, and some are cancelled (`core/tech_and_research.md >
//! Research > Shared Rules`). The Cults' Temple, Gunworks, Grease Pit and Scrap Hangar
//! (`factions/cults/structures/temple.md > Research`, `factions/cults/structures/gunworks.md > Research`,
//! `factions/cults/structures/grease_pit.md > Research`, `factions/cults/structures/scrap_hangar.md > Research`)
//! research only while Recruits staff them (`core/tech_and_research.md > Research > Faction Exceptions > Cults —
//! research is staffed by Recruits`): their side's idle Recruits enter a lab with room, and now and then one is
//! released or all are ejected (`factions/cults/economy.md > Cults Building Mechanics`), so that a lab with research
//! queued is played full, part staffed and empty, its research held while empty (checked). Once in each game, a Cults
//! side's lab with staff inside and research queued is destroyed, and its staff's evacuation and the refunds checked
//! (`factions/cults/economy.md > Cults Building Mechanics > Evacuation on Destruction`; `core/tech_and_research.md >
//! Research > Shared Rules`). The gated presses, at random, before and after their technology
//! (`core/tech_and_research.md > Tech Gates`), a press the gate refuses for want of it counted, not issued: the GDO's
//! Peacekeepers press Raise and Lower Shield, before and after Shield Training (`factions/gdo/units/peacekeeper.md >
//! Riot Shield`); the Syndicate's Shadebringers, Phantoms and Assault Bikes press Refract, before and after the Optics
//! Lab's Refract (`factions/syndicate/units/shadebringer.md > Refract (ability)`,
//! `factions/syndicate/units/phantom.md > Refract (ability)`, `factions/syndicate/units/assault_bike.md > Refract
//! (ability)`).

use std::collections::{BTreeMap, BTreeSet};

use sc_sim::combat::weapons_in_hand;
use sc_sim::defs::{OnSelfEffect, OnUnitEffect, SpellDef, Tech};
use sc_sim::holding::{holds, staffed};
use sc_sim::{
    Ability, Command, DebugCommand, Faction, HoldCommand, Object, ObjectId, ObjectKind, OrderKind, PlayerCommand,
    PlayerId, ProductionCommand, QueueEntry, RecruitKind, Reject, Rng, SU_PER_GU, Sim, SimEvent, TICKS_PER_SECOND,
    Tick, Vec2,
};

use super::Tally;
use super::destruction::check_evacuation;

/// What a side keeps in the bank beside a technology's price before it queues one, in Space Crystals (as the
/// Carriers' arm does, `fight::RESERVE`) and in Supplies, so that the opening's commands of the same step are paid
/// first.
const RESERVE: u32 = 500;
const SUPPLY_RESERVE: u32 = 10;
/// One in how many ticks a side cancels the last entry of a lab's queue of two or more, and presses a Peacekeeper's
/// Riot Shield or a unit's Refract.
const CANCEL_ODDS: u32 = 12 * TICKS_PER_SECOND;
const PRESS_ODDS: u32 = 3 * TICKS_PER_SECOND;
/// The Tunnel tier a Syndicate side is granted on its first step, for its lines' levels 2 and 3 and its one-offs that
/// need one (`factions/syndicate/overview.md > Research`; `TechDef::requires_tunnel_tier`).
const TUNNEL_TIER: u8 = 3;
/// The Alloys, Essence and Flux a Colonists side is granted on its first step.
const REFINED: u32 = 500;
/// The Colonists' labs, whose technologies are theirs ([`Labs::after`]'s count).
const COLONISTS_LABS: [ObjectKind; 6] = [
    ObjectKind::FusionCore,
    ObjectKind::StructuralAnalyzer,
    ObjectKind::ExophysicsEngine,
    ObjectKind::PsionicAmplifier,
    ObjectKind::NavigationSpire,
    ObjectKind::RelayArray,
];
/// The Syndicate's labs, whose technologies are its own ([`Labs::after`]'s count).
const SYNDICATE_LABS: [ObjectKind; 5] = [
    ObjectKind::OpticsLab,
    ObjectKind::ChemicalPlant,
    ObjectKind::NullChamber,
    ObjectKind::Forge,
    ObjectKind::OrbitalCommand,
];

/// The Cults' labs, whose technologies are theirs ([`Labs::after`]'s count).
const CULTS_LABS: [ObjectKind; 4] = [
    ObjectKind::Temple,
    ObjectKind::Gunworks,
    ObjectKind::GreasePit,
    ObjectKind::ScrapHangar,
];
/// One in how many ticks a Cults side moves the staff of one of its labs, at random: idle Recruits in, one out, or
/// all out.
const STAFF_ODDS: u32 = 2 * TICKS_PER_SECOND;
/// The most ticks a Cults side has a lab staffed with research queued before one is destroyed: the seed picks how
/// many.
const DOOM_SKIP: u32 = 60 * TICKS_PER_SECOND;
/// The kinds a released Recruit may be, tried in turn.
const RECRUIT_KINDS: [RecruitKind; 4] = [
    RecruitKind::Plain,
    RecruitKind::Constitution,
    RecruitKind::Metabolism,
    RecruitKind::Both,
];

/// The research and the gated presses of the fight's GDO, Syndicate and Cults sides, and the Cults' staff, on their
/// own random numbers.
pub(super) struct Labs {
    rng: Rng,
    /// Whether the sides queue their gate's technology, Shield Training or Refract, before any other (the seed's
    /// pick).
    gate_first: bool,
    /// The players granted the research's means in the step being prepared ([`Labs::granting`]), and what each
    /// player's research of that step paid, Space Crystals and Supplies, for the books.
    granting: BTreeSet<PlayerId>,
    paid: BTreeMap<PlayerId, (u32, u32)>,
    /// The Riot Shield presses the gate refused for want of a technology, the Raises it took, and the Refract presses
    /// it refused for want of Refract, since the last [`Labs::after`].
    gated: u32,
    raises: u32,
    refract_gated: u32,
    /// The Stasis presses of a Colonists Shield Battery the gate refused for want of Stasis Shield.
    stasis_gated: u32,
    /// Each Cults side's lab destruction (module docs), from its first research step.
    doom: BTreeMap<PlayerId, Doom>,
    /// The Cults labs with research queued and no staff after the last step: the entry in progress, and its progress.
    held: BTreeMap<ObjectId, (QueueEntry, u32)>,
}

/// A Cults side's lab destruction (module docs).
enum Doom {
    /// The ticks with a lab staffed and research queued still to pass before it.
    Waiting(u32),
    /// The lab removed, checked after the step to its tick.
    Removed(LabRemoval),
    Done,
}

/// The lab a [`Doom`] removed, as the step that removed it found it.
struct LabRemoval {
    tick: Tick,
    lab: ObjectId,
    /// Its footprint's corners, in space units.
    min: Vec2,
    max: Vec2,
    /// Its staff, and the kind each comes out as.
    units: Vec<(ObjectId, ObjectKind)>,
    /// The technologies queued, each refunded in full.
    refunds: Vec<(Tech, u32)>,
}

impl Labs {
    pub(super) fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed, 0);
        let gate_first = rng.below(2) == 1;
        Self {
            rng,
            gate_first,
            granting: BTreeSet::new(),
            paid: BTreeMap::new(),
            gated: 0,
            stasis_gated: 0,
            raises: 0,
            refract_gated: 0,
            doom: BTreeMap::new(),
            held: BTreeMap::new(),
        }
    }

    /// Whether `player` is granted the research's means in the step being prepared: their books skip it.
    pub(super) fn granting(&self, player: PlayerId) -> bool {
        self.granting.contains(&player)
    }

    /// What `player`'s research of the step being prepared pays, in Space Crystals and in Supplies.
    pub(super) fn paid(&self, player: PlayerId) -> (u32, u32) {
        self.paid.get(&player).copied().unwrap_or((0, 0))
    }

    /// Forgets the last step's grants and payments, as the fight prepares the next.
    pub(super) fn clear(&mut self) {
        self.granting.clear();
        self.paid.clear();
    }

    /// `player`'s commands for the step to `tick`, `first` its first played one, each one the gate takes now: on the
    /// first, the means of the research (a GDO side starts with one Supply, and nothing in the soak brings it more; a
    /// Syndicate side's Tunnels are set to [`TUNNEL_TIER`] too); then at most one research command a step (a queue, or
    /// a cancel of a queue's last entry, so that the research under way goes on), the bank covering the price and
    /// [`RESERVE`], and now and then a Riot Shield or a Refract press. A Cults side's step moves its staff now and then
    /// ([`STAFF_ODDS`]), or is only its lab's destruction ([`Labs::doom`]).
    pub(super) fn commands(
        &mut self,
        sim: &Sim,
        player: PlayerId,
        faction: Faction,
        first: bool,
        army: &[&Object],
    ) -> Vec<PlayerCommand> {
        let mut commands = Vec::new();
        let Some(p) = sim.player(player) else {
            return commands;
        };
        if !matches!(
            faction,
            Faction::Gdo | Faction::Syndicate | Faction::Cults | Faction::Colonists
        ) {
            return commands;
        }
        let labs: Vec<&Object> = (army.iter().copied())
            .filter(|o| o.def().structure.as_ref().is_some_and(|s| s.research.is_some()))
            .collect();
        if !first
            && faction == Faction::Cults
            && let Some(removal) = self.doom(sim, player, &labs)
        {
            commands.push(removal);
            return commands;
        }
        let offered = |lab: &Object| -> Vec<Tech> {
            (lab.def().structure.as_ref())
                .and_then(|s| s.research.as_ref())
                .map_or(Vec::new(), |r| r.techs.to_vec())
        };
        let mut give = |command: Command| {
            let c = PlayerCommand { player, command };
            let takes = sim.validate(&c);
            if takes.is_ok() {
                commands.push(c);
            }
            takes
        };
        if first {
            // Every technology's price once, whatever is cancelled and queued again being refunded.
            let techs: Vec<Tech> = labs.iter().flat_map(|lab| offered(lab)).collect();
            let crystals: u32 = techs.iter().map(|t| t.def().cost).sum();
            let supplies: u32 = techs.iter().map(|t| t.def().supplies).sum();
            // A Colonists side holds refined resources as it plays on, though no technology of theirs prices any.
            let refined = if faction == Faction::Colonists { REFINED } else { 0 };
            let grant = DebugCommand::SetResources {
                player,
                crystals: p.crystals + crystals,
                supplies: p.supplies + supplies + SUPPLY_RESERVE,
                alloys: p.alloys + refined,
                essence: p.essence + refined,
                flux: p.flux + refined,
            };
            if give(Command::Debug(grant)).is_ok() {
                self.granting.insert(player);
            }
            let tunnels = (sim.objects())
                .filter(|o| o.owner == Some(player) && o.tunnel.as_ref().is_some_and(|t| t.tier < TUNNEL_TIER));
            for tunnel in tunnels {
                let tier = DebugCommand::SetTier {
                    id: tunnel.id,
                    tier: TUNNEL_TIER,
                };
                if give(Command::Debug(tier)).is_ok() {
                    self.granting.insert(player);
                }
            }
            return commands;
        }
        let cancel = self.rng.below(CANCEL_ODDS) == 0;
        let long = (labs.iter()).find(|lab| lab.production.as_ref().is_some_and(|p| p.queue.len() >= 2));
        if cancel && let Some(lab) = long {
            give(Command::Production {
                objects: vec![lab.id],
                command: ProductionCommand::CancelProduction,
            })
            .ok();
        } else {
            let affordable =
                |t: &Tech| p.crystals >= t.def().cost + RESERVE && p.supplies >= t.def().supplies + SUPPLY_RESERVE;
            let queue = |lab: ObjectId, tech: Tech| PlayerCommand {
                player,
                command: Command::Production {
                    objects: vec![lab],
                    command: ProductionCommand::Research(tech),
                },
            };
            let choices: Vec<(ObjectId, Tech)> = (labs.iter())
                .flat_map(|lab| offered(lab).into_iter().map(|t| (lab.id, t)))
                .filter(|&(lab, t)| affordable(&t) && sim.validate(&queue(lab, t)).is_ok())
                .collect();
            let gate = (choices.iter())
                .find(|&&(_, t)| matches!(t, Tech::ShieldTraining | Tech::Refract | Tech::StasisShield));
            let pick = match gate {
                Some(&choice) if self.gate_first => Some(choice),
                _ if choices.is_empty() => None,
                _ => Some(choices[self.rng.below(choices.len() as u32) as usize]),
            };
            if let Some((lab, tech)) = pick
                && give(queue(lab, tech).command).is_ok()
            {
                let paid = self.paid.entry(player).or_default();
                paid.0 += tech.def().cost;
                paid.1 += tech.def().supplies;
            }
        }
        if faction == Faction::Cults && !labs.is_empty() && self.rng.below(STAFF_ODDS) == 0 {
            let lab = labs[self.rng.below(labs.len() as u32) as usize];
            let recruits = || (army.iter().copied()).filter(|o| o.kind == ObjectKind::Recruit);
            let walking = recruits()
                .filter(|o| {
                    (o.orders.as_ref())
                        .and_then(|orders| orders.current.as_ref())
                        .is_some_and(|a| a.order.kind == OrderKind::Enter(lab.id))
                })
                .count();
            let capacity = holds(lab).map_or(0, |h| h.capacity as usize);
            let room = capacity.saturating_sub(sim.held_in(lab.id).len() + walking);
            let idle: Vec<ObjectId> = recruits()
                .filter(|o| o.orders.as_ref().is_none_or(|orders| orders.is_idle()))
                .map(|o| o.id)
                .take(room)
                .collect();
            match self.rng.below(4) {
                0 | 1 if !idle.is_empty() => {
                    give(Command::Order {
                        units: idle,
                        kind: OrderKind::Enter(lab.id),
                        queue: false,
                    })
                    .ok();
                }
                0 | 1 => {}
                2 => {
                    let release = |kind| Command::Holding {
                        objects: vec![lab.id],
                        command: HoldCommand::ReleaseOne(kind),
                    };
                    RECRUIT_KINDS.iter().any(|&kind| give(release(kind)).is_ok());
                }
                _ => {
                    give(Command::Holding {
                        objects: vec![lab.id],
                        command: HoldCommand::EjectAll,
                    })
                    .ok();
                }
            }
        }
        let peacekeepers: Vec<&Object> = (army.iter().copied())
            .filter(|o| matches!(o.kind, ObjectKind::Peacekeeper | ObjectKind::PeacekeeperShielded))
            .collect();
        if !peacekeepers.is_empty() && self.rng.below(PRESS_ODDS) == 0 {
            let pk = peacekeepers[self.rng.below(peacekeepers.len() as u32) as usize];
            let raise = pk.kind == ObjectKind::Peacekeeper;
            match give(Command::Ability {
                units: vec![pk.id],
                ability: Ability::RiotShield { raise },
            }) {
                Ok(_) if raise => self.raises += 1,
                Err(Reject::RequiresTech(_)) => self.gated += 1,
                _ => {}
            }
        }
        let refracting: Vec<&Object> = (army.iter().copied()).filter(|o| refracts(o)).collect();
        if !refracting.is_empty() && self.rng.below(PRESS_ODDS) == 0 {
            let unit = refracting[self.rng.below(refracting.len() as u32) as usize];
            let press = give(Command::Ability {
                units: vec![unit.id],
                ability: Ability::CastSelf {
                    spell: OnSelfEffect::Refract,
                },
            });
            if let Err(Reject::RequiresTech(_)) = press {
                self.refract_gated += 1;
            }
        }
        let batteries: Vec<&Object> = (army.iter().copied())
            .filter(|o| o.kind == ObjectKind::ShieldBattery)
            .collect();
        let targets: Vec<&Object> = (army.iter().copied())
            .filter(|o| {
                o.def().unit.is_some()
                    && !matches!(
                        o.kind,
                        ObjectKind::ShieldBattery | ObjectKind::Carrier | ObjectKind::Talon
                    )
            })
            .collect();
        if !batteries.is_empty() && !targets.is_empty() && self.rng.below(PRESS_ODDS) == 0 {
            let battery = batteries[self.rng.below(batteries.len() as u32) as usize];
            let target = targets[self.rng.below(targets.len() as u32) as usize];
            let press = give(Command::Ability {
                units: vec![battery.id],
                ability: Ability::CastOn {
                    spell: OnUnitEffect::Stasis,
                    target: target.id,
                },
            });
            if let Err(Reject::RequiresTech(_)) = press {
                self.stasis_gated += 1;
            }
        }
        commands
    }

    /// A Cults side's lab destruction (module docs) for the step to the next tick: once it has had a lab staffed with
    /// research queued for its [`Doom::Waiting`] ticks, the first such lab's removal. `None` before then, and after.
    fn doom(&mut self, sim: &Sim, player: PlayerId, labs: &[&Object]) -> Option<PlayerCommand> {
        let rng = &mut self.rng;
        let doom = (self.doom.entry(player)).or_insert_with(|| Doom::Waiting(rng.below(DOOM_SKIP)));
        let Doom::Waiting(skip) = doom else {
            return None;
        };
        let researching = |lab: &&&Object| lab.production.as_ref().is_some_and(|p| !p.queue.is_empty());
        let lab = (labs.iter()).filter(researching).find(|lab| sim.staff(lab.id) > 0)?;
        if *skip > 0 {
            *skip -= 1;
            return None;
        }
        let placement = lab.placement.expect("a lab has a footprint");
        let min = placement.origin.corner();
        let max = min + Vec2::new(placement.w as f32, placement.h as f32) * SU_PER_GU;
        let units = (sim.held_in(lab.id).iter())
            .map(|held| (held.object.id, held.object.kind))
            .collect();
        let refunds = (lab.production.as_ref().into_iter())
            .flat_map(|p| p.queue.iter().filter_map(|entry| entry.tech()))
            .map(|tech| (tech, tech.def().cost))
            .collect();
        *doom = Doom::Removed(LabRemoval {
            tick: sim.tick() + 1,
            lab: lab.id,
            min,
            max,
            units,
            refunds,
        });
        Some(PlayerCommand {
            player,
            command: Command::Debug(DebugCommand::Remove { id: lab.id }),
        })
    }

    /// After the step: the technologies completed, the GDO's, the Syndicate's and the Cults' apart, the hits raised by
    /// a weapon line and those on armour raised by a line (`core/tech_and_research.md > Research`), the presses, and
    /// the Refracts cast; the Recruits' entries into a lab, the lab ticks with research queued and no staff, its
    /// progress held while it stays so (module docs); and a lab's destruction, checked in its tick.
    pub(super) fn after(&mut self, sim: &Sim, tally: &mut Tally) {
        tally.gated += std::mem::take(&mut self.gated);
        tally.raises += std::mem::take(&mut self.raises);
        tally.refract_gated += std::mem::take(&mut self.refract_gated);
        tally.stasis_gated += std::mem::take(&mut self.stasis_gated);
        let research = sim.research();
        for e in sim.events() {
            match *e {
                SimEvent::ResearchCompleted { tech, .. } if syndicate(tech) => tally.syndicate_researched += 1,
                SimEvent::ResearchCompleted { tech, .. } if offered_by(&COLONISTS_LABS, tech) => {
                    tally.colonists_researched += 1
                }
                SimEvent::ResearchCompleted { tech, .. } if offered_by(&CULTS_LABS, tech) => {
                    tally.cults_researched += 1
                }
                SimEvent::EnteredBuilding { building, .. } if sim.object(building).is_some_and(staffed_lab) => {
                    tally.lab_entries += 1;
                }
                SimEvent::ResearchCompleted { .. } => tally.researched += 1,
                SimEvent::Refracted { .. } => tally.refracts += 1,
                SimEvent::Hit { attacker, target, .. } => {
                    if let Some(a) = sim.object(attacker) {
                        let levels = research.lines_of(a);
                        let raised =
                            (weapons_in_hand(a).iter()).any(|w| w.upgrade.is_some_and(|u| levels.level(u.line) > 0));
                        tally.weapon_line_hits += u32::from(raised);
                    }
                    if let Some(t) = sim.object(target) {
                        let raised =
                            (t.def().armor_upgrade.as_ref()).is_some_and(|u| research.lines_of(t).level(u.line) > 0);
                        tally.armour_line_hits += u32::from(raised);
                    }
                }
                _ => {}
            }
        }
        let entered: BTreeSet<ObjectId> = (sim.events().iter())
            .filter_map(|e| match *e {
                SimEvent::EnteredBuilding { building, .. } => Some(building),
                _ => None,
            })
            .collect();
        let mut held = BTreeMap::new();
        for lab in sim.objects().filter(|o| staffed_lab(o)) {
            let Some(production) = lab.production.as_ref() else {
                continue;
            };
            let Some(&front) = production.queue.first() else {
                continue;
            };
            if sim.staff(lab.id) > 0 {
                continue;
            }
            tally.held_research += 1;
            if let Some(&(was, progress)) = self.held.get(&lab.id)
                && was == front
                && !entered.contains(&lab.id)
            {
                assert_eq!(
                    production.progress,
                    progress,
                    "tick {}: {:?} {:?}'s {front:?} went on with no staff",
                    sim.tick(),
                    lab.kind,
                    lab.id
                );
            }
            held.insert(lab.id, (front, production.progress));
        }
        self.held = held;
        for doom in self.doom.values_mut() {
            let Doom::Removed(removal) = doom else { continue };
            if removal.tick != sim.tick() {
                continue;
            }
            let tick = removal.tick;
            check_evacuation(sim, removal.lab, removal.min, removal.max, &removal.units, "lab");
            let mut refunded: Vec<(Tech, u32)> = (sim.events().iter())
                .filter_map(|e| match *e {
                    SimEvent::ResearchCancelled { producer, tech, refund } if producer == removal.lab => {
                        Some((tech, refund))
                    }
                    _ => None,
                })
                .collect();
            let mut owed = std::mem::take(&mut removal.refunds);
            refunded.sort();
            owed.sort();
            assert_eq!(refunded, owed, "tick {tick}: the lab's refunds");
            tally.labs_destroyed += 1;
            tally.staff_evacuated += u32::try_from(removal.units.len()).unwrap_or(u32::MAX);
            *doom = Doom::Done;
        }
    }
}

/// Whether `o` is a lab its staff research in (module docs): one that researches and holds Recruits.
fn staffed_lab(o: &Object) -> bool {
    staffed(o.kind) && (o.def().structure.as_ref()).is_some_and(|s| s.research.is_some())
}

/// Whether `o` casts Refract on itself (`factions/syndicate/units/shadebringer.md > Refract (ability)`).
fn refracts(o: &Object) -> bool {
    (o.def().unit.as_ref()).is_some_and(|unit| {
        (unit.spells.iter()).any(|spell| matches!(spell, SpellDef::OnSelf(s) if s.effect == OnSelfEffect::Refract))
    })
}

/// Whether `tech` is one of the Syndicate's, offered by one of its labs ([`SYNDICATE_LABS`]).
fn syndicate(tech: Tech) -> bool {
    offered_by(&SYNDICATE_LABS, tech)
}

/// Whether one of `labs` offers `tech`.
fn offered_by(labs: &[ObjectKind], tech: Tech) -> bool {
    labs.iter().any(|kind| {
        (kind.def().structure.as_ref())
            .and_then(|s| s.research.as_ref())
            .is_some_and(|r| r.techs.contains(&tech))
    })
}
