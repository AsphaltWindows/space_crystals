//! The Syndicate side's Sonic Grenades in the soak's fight (`super::fight`, [`Grenades`];
//! `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`):
//! - **The throws**: now and then a Grenadier on the map with enemy infantry near throws at the nearest one's spot
//!   through the real command, a `Command::Cast`, or now and then a Move with the throw Shift-queued behind it
//!   (`OrderKind::ThrowGrenade`). One that has thrown tries too: the gate refuses it, and the refusal is counted, not
//!   issued.
//! - **The rearm**: now and then a Grenadier that has thrown Enters its owner's Tunnel, the network rearming it while
//!   they own a Vault (`factions/syndicate/structures/vault.md`), and is ejected at a random time after it is in, some
//!   before its rearm time is up (it then comes out empty, and its turn starts over the next time in).
//!
//! After each step it counts the throws and the rearms, from each Grenadier's `Object::grenade_thrown`, and the
//! infantry each burst slowed.

use std::collections::BTreeMap;

use sc_sim::buffs::{self, BuffKind};
use sc_sim::network::Place;
use sc_sim::sonic_grenade::throws;
use sc_sim::{
    AreaAbility, Command, Faction, Object, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Rng, SU_PER_GU,
    Sim, SimEvent, TICKS_PER_SECOND, Target, Tick, TunnelCommand, Vec2,
};

use super::Tally;

/// How near enemy infantry must be for a Grenadier to throw at it: past the throw's reach, its weapon's Range
/// (`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`), by a short walk, which the throw makes first.
const THROW_REACH: f32 = 6.0 * SU_PER_GU;
/// One in how many ticks a Grenadier with enemy infantry near throws, and one in how many throws is Shift-queued
/// behind a Move; how far from the Grenadier that Move goes, sideways to the throw.
const THROW_ODDS: u32 = 4 * TICKS_PER_SECOND;
const QUEUED_ODDS: u32 = 3;
const SIDESTEP: f32 = SU_PER_GU;
/// One in how many ticks a Grenadier that has thrown is sent into the network, and the longest it is held before it
/// is ejected: twice the grenade's rearm time (`factions/syndicate/units/grenadier.md > Sonic Grenade placeholders`),
/// so that about half come out before it is up.
const REARM_ODDS: u32 = 6 * TICKS_PER_SECOND;
const LET_OUT: u32 = 2 * 80;

/// Where a Grenadier the rearm sent is: on its way in, or held, to be ejected from the tick given.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Sent {
    Going,
    Held(Tick),
}

/// The throws and the rearm of the fight's Syndicate sides, on their own random numbers.
pub(super) struct Grenades {
    rng: Rng,
    /// The Grenadiers the rearm sent into the network, until they are out again.
    sent: BTreeMap<ObjectId, Sent>,
    /// Whether each Grenadier in the game had thrown its grenade as the last step left it.
    thrown: BTreeMap<ObjectId, bool>,
    /// The throws the gate refused since the last [`Grenades::after`].
    refused: u32,
}

impl Grenades {
    pub(super) fn new(seed: u64) -> Self {
        Self {
            rng: Rng::new(seed, 0),
            sent: BTreeMap::new(),
            thrown: BTreeMap::new(),
            refused: 0,
        }
    }

    /// `player`'s commands for the step to `tick` (module docs), each one the gate takes now; `army` their extras on
    /// the map.
    pub(super) fn commands(
        &mut self,
        sim: &Sim,
        player: PlayerId,
        faction: Faction,
        tick: Tick,
        army: &[&Object],
    ) -> Vec<PlayerCommand> {
        let mut commands = Vec::new();
        if faction != Faction::Syndicate {
            return commands;
        }
        let mut give = |command: Command| {
            let c = PlayerCommand { player, command };
            let takes = sim.validate(&c).is_ok();
            if takes {
                commands.push(c);
            }
            takes
        };
        let tunnel = (sim.objects())
            .find(|o| o.owner == Some(player) && o.kind == ObjectKind::Tunnel && o.is_operational())
            .map(|o| o.id);
        // The rearm's Grenadiers: in, out at their tick, forgotten once out (or dead, or their Enter ended).
        let sent: Vec<(ObjectId, Sent)> = self.sent.iter().map(|(&id, &s)| (id, s)).collect();
        for (id, state) in sent {
            let held = sim.held_unit(id).is_some_and(|h| h.place == Place::Network);
            let on_map = sim.object(id);
            match state {
                Sent::Going if held => {
                    let at = tick + Tick::from(self.rng.below(LET_OUT));
                    self.sent.insert(id, Sent::Held(at));
                }
                Sent::Going if on_map.is_none_or(|o| o.orders.as_ref().is_none_or(|orders| orders.is_idle())) => {
                    self.sent.remove(&id);
                }
                Sent::Held(_) if !held => {
                    self.sent.remove(&id);
                }
                Sent::Held(at) if tick >= at => {
                    if let Some(tunnel) = tunnel {
                        give(Command::Tunnel {
                            tunnel,
                            command: TunnelCommand::Eject {
                                kind: ObjectKind::Grenadier,
                            },
                        });
                    }
                }
                _ => {}
            }
        }
        let grenadiers: Vec<&Object> = (army.iter().copied())
            .filter(|o| throws(o) && !self.sent.contains_key(&o.id))
            .collect();
        for o in grenadiers {
            if o.grenade_thrown
                && let Some(tunnel) = tunnel
                && self.rng.below(REARM_ODDS) == 0
            {
                if give(Command::Order {
                    units: vec![o.id],
                    kind: OrderKind::Enter(tunnel),
                    queue: false,
                }) {
                    self.sent.insert(o.id, Sent::Going);
                }
                continue;
            }
            let near = (sim.objects())
                .filter(|e| {
                    e.owner.is_some_and(|owner| owner != player)
                        && AreaAbility::SonicGrenade.affects(e.kind)
                        && e.pos.distance(o.pos) <= THROW_REACH
                })
                .min_by(|a, b| a.pos.distance_squared(o.pos).total_cmp(&b.pos.distance_squared(o.pos)));
            let Some(at) = near.map(|e| e.pos) else { continue };
            if self.rng.below(THROW_ODDS) != 0 {
                continue;
            }
            let thrown = if self.rng.below(QUEUED_ODDS) == 0 {
                let aside = (at - o.pos).normalize_or_zero().perp() * SIDESTEP;
                give(Command::Order {
                    units: vec![o.id],
                    kind: OrderKind::Move(Target::Point(o.pos + aside)),
                    queue: false,
                });
                give(Command::Order {
                    units: vec![o.id],
                    kind: OrderKind::ThrowGrenade { at },
                    queue: true,
                })
            } else {
                give(Command::Cast {
                    casters: vec![o.id],
                    ability: AreaAbility::SonicGrenade,
                    at,
                })
            };
            self.refused += u32::from(!thrown);
        }
        commands
    }

    /// After the step to `sim.tick()`: the throws refused, the grenades thrown and rearmed (each Grenadier's
    /// `Object::grenade_thrown` set, and cleared, which only a Vault does), and the infantry each burst slowed (those
    /// in its circle whose slow starts in this tick).
    pub(super) fn after(&mut self, sim: &Sim, tally: &mut Tally) {
        tally.grenades_refused += std::mem::take(&mut self.refused);
        let held = sim.held().map(|h| &h.object);
        for o in sim.objects().chain(held).filter(|o| throws(o)) {
            let before = self.thrown.insert(o.id, o.grenade_thrown).unwrap_or(false);
            match (before, o.grenade_thrown) {
                (false, true) => tally.grenades_thrown += 1,
                (true, false) => tally.grenades_rearmed += 1,
                _ => {}
            }
        }
        let until = sim.tick() + AreaAbility::SonicGrenade.duration();
        let slow = BuffKind::Area(AreaAbility::SonicGrenade);
        let bursts: Vec<Vec2> = (sim.events().iter())
            .filter_map(|e| match *e {
                SimEvent::Cast {
                    ability: AreaAbility::SonicGrenade,
                    at,
                    ..
                } => Some(at),
                _ => None,
            })
            .collect();
        for at in bursts {
            let slowed = (sim.objects()).filter(|u| {
                buffs::in_circle(AreaAbility::SonicGrenade, at, u.pos)
                    && u.buffs.iter().any(|b| b.ability == slow && b.until == until)
            });
            tally.slowed += slowed.count() as u32;
        }
    }
}
