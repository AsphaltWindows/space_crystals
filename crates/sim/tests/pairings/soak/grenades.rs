//! The Syndicate side's grenades in the soak's fight (`super::fight`, [`Grenades`]): the Grenadiers' Sonic Grenades
//! (`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`) and the Guards' EMP Grenades
//! (`factions/syndicate/units/guard.md > EMP Grenade (ability)`), each thrower its own (`sc_sim::grenades::thrown`):
//! - **The throws**: now and then a thrower on the map with an enemy its grenade affects near (infantry for a Sonic
//!   Grenade; a vehicle that can be disabled for an EMP one, `systems/mechanics/disabled.md > Who can be disabled`)
//!   throws at the nearest one's spot through the real command, a `Command::Cast`, or now and then a Move with the
//!   throw Shift-queued behind it (`OrderKind::ThrowGrenade`). One that has thrown tries too: the gate refuses it, and
//!   the refusal is counted, not issued.
//! - **The rearm**: now and then a thrower that has thrown Enters its owner's Tunnel, the network rearming it while
//!   they own a Vault (`factions/syndicate/structures/vault.md`), and is ejected at a random time after it is in, some
//!   before its rearm time is up (it then comes out empty, and its turn starts over the next time in).
//!
//! After each step it counts the throws, each grenade apart, and the rearms, from each thrower's
//! `Object::grenade_thrown`, the infantry each Sonic burst slowed, and the vehicles each EMP burst disabled.

use std::collections::BTreeMap;

use sc_sim::buffs::{self, BuffKind};
use sc_sim::disabled;
use sc_sim::grenades::{thrown, throws};
use sc_sim::network::Place;
use sc_sim::{
    AreaAbility, Command, Faction, Object, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Rng, SU_PER_GU,
    Sim, SimEvent, TICKS_PER_SECOND, Target, Tick, TunnelCommand, Vec2,
};

use super::Tally;

/// How near an enemy must be for a thrower to throw at it: past the throw's reach, its weapon's Range
/// (`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`,
/// `factions/syndicate/units/guard.md > EMP Grenade (ability)`), by a short walk, which the throw makes first.
const THROW_REACH: f32 = 6.0 * SU_PER_GU;
/// One in how many ticks a thrower with an enemy its grenade affects near throws, and one in how many throws is
/// Shift-queued behind a Move; how far from the thrower that Move goes, sideways to the throw.
const THROW_ODDS: u32 = 4 * TICKS_PER_SECOND;
const QUEUED_ODDS: u32 = 3;
const SIDESTEP: f32 = SU_PER_GU;
/// One in how many ticks a thrower that has thrown is sent into the network, and the longest it is held before it
/// is ejected: twice the Sonic Grenade's rearm time
/// (`factions/syndicate/units/grenadier.md > Sonic Grenade placeholders`), so that about half come out before it is up.
const REARM_ODDS: u32 = 6 * TICKS_PER_SECOND;
const LET_OUT: u32 = 2 * 80;

/// Where a thrower the rearm sent is: on its way in, or held, to be ejected from the tick given.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Sent {
    Going,
    Held(Tick),
}

/// The throws and the rearm of the fight's Syndicate sides, on their own random numbers.
pub(super) struct Grenades {
    rng: Rng,
    /// The throwers the rearm sent into the network, until they are out again.
    sent: BTreeMap<ObjectId, Sent>,
    /// Whether each thrower in the game had thrown its grenade as the last step left it.
    thrown: BTreeMap<ObjectId, bool>,
    /// The Sonic and the EMP throws the gate refused since the last [`Grenades::after`].
    refused: u32,
    emp_refused: u32,
}

impl Grenades {
    pub(super) fn new(seed: u64) -> Self {
        Self {
            rng: Rng::new(seed, 0),
            sent: BTreeMap::new(),
            thrown: BTreeMap::new(),
            refused: 0,
            emp_refused: 0,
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
        // The rearm's throwers: in, out at their tick, forgotten once out (or dead, or their Enter ended).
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
                        let kind = sim.held_unit(id).map_or(ObjectKind::Grenadier, |h| h.object.kind);
                        give(Command::Tunnel {
                            tunnel,
                            command: TunnelCommand::Eject { kind },
                        });
                    }
                }
                _ => {}
            }
        }
        let throwers: Vec<(&Object, AreaAbility)> = (army.iter().copied())
            .filter(|o| !self.sent.contains_key(&o.id))
            .filter_map(|o| Some((o, thrown(o)?)))
            .collect();
        for (o, ability) in throwers {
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
                        && affects(ability, e)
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
                    ability,
                    at,
                })
            };
            match ability {
                AreaAbility::EmpGrenade => self.emp_refused += u32::from(!thrown),
                _ => self.refused += u32::from(!thrown),
            }
        }
        commands
    }

    /// After the step to `sim.tick()`: the throws refused, the grenades thrown, each grenade apart, and rearmed (each
    /// thrower's `Object::grenade_thrown` set, and cleared, which only a Vault does), the infantry each Sonic burst
    /// slowed (those in its circle whose slow starts in this tick), and the vehicles each EMP burst disabled (the
    /// `SimEvent::TimedDisable`s of a step with an EMP burst, its only timed source, `sc_sim::disabled`).
    pub(super) fn after(&mut self, sim: &Sim, tally: &mut Tally) {
        tally.grenades_refused += std::mem::take(&mut self.refused);
        tally.emp_refused += std::mem::take(&mut self.emp_refused);
        let held = sim.held().map(|h| &h.object);
        for o in sim.objects().chain(held).filter(|o| throws(o)) {
            let before = self.thrown.insert(o.id, o.grenade_thrown).unwrap_or(false);
            match (before, o.grenade_thrown, thrown(o)) {
                (false, true, Some(AreaAbility::EmpGrenade)) => tally.emp_thrown += 1,
                (false, true, _) => tally.grenades_thrown += 1,
                (true, false, _) => tally.grenades_rearmed += 1,
                _ => {}
            }
        }
        let emp = (sim.events().iter()).any(|e| {
            matches!(
                e,
                SimEvent::Cast {
                    ability: AreaAbility::EmpGrenade,
                    ..
                }
            )
        });
        if emp {
            let disabled = (sim.events().iter()).filter(|e| matches!(e, SimEvent::TimedDisable { .. }));
            tally.emp_disabled += disabled.count() as u32;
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

/// Whether `ability`'s burst affects `e` (module docs): an EMP Grenade's, a vehicle that can be disabled; any other's,
/// a unit of a type it affects.
fn affects(ability: AreaAbility, e: &Object) -> bool {
    match ability {
        AreaAbility::EmpGrenade => disabled::can_be(e),
        _ => ability.affects(e.kind),
    }
}
