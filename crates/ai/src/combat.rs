//! The combat AI (`core/arena.md > The fight`): the computer side of an Arena fight, which fights with what was placed
//! for it and nothing else. No economy, no faction's module, no building, training or research. It thinks as
//! [`Ai`](crate::Ai) does, once a tick before the step, from what its player knows ([`View`]), each command checked by
//! the gate ([`Turn`]); any faction's player can be its.
//!
//! - **Hold** ([`CombatMode::Hold`]): its first think gives every unit of its on the map a Hold order; then it gives
//!   nothing. A held unit stays where it was placed and fires at what comes into its reach, where an idle one would go
//!   after what its acquisition reach finds; units held in a structure fire by themselves.
//! - **Attack-move** ([`CombatMode::AttackMove`]): each unit of its on the map has a target of its own ([`aim`]): the
//!   enemy object nearest the centroid of its units on the map that the unit can hit, ties broken by the lower
//!   `ObjectId`, or the nearest of all when it can hit none. It can hit one by the gate's test for an Attack
//!   (`systems/combat.md > ValidTarget` 3): one of its weapons hits the domain the enemy is targeted in, as its player
//!   knows it ([`domain`]). So ground units go for the ground army, not an aircraft hovering over them. A unit keeps
//!   its target while the target is there (the player knows of it: not destroyed, nor hidden) and is still one it
//!   would aim at. It is sent (an Attack Move to where its target is) when its target changes, and, at rest (no order,
//!   not fighting nor returning by itself), when its target is more than [`RESEND_GU`] from where it was last sent: so
//!   a unit at rest beside a target it can't reach isn't ordered again each tick. The units sent to one target on one
//!   tick share one order.
//! - **Deterministic**, as `Ai`: its commands depend only on the game's state, each unit's target and where it was
//!   sent, and whether it has held; no clock, no randomness of its own.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use sc_sim::defs::Domain;
use sc_sim::{Command, Object, ObjectId, OrderKind, PlayerCommand, PlayerId, Sim, Vec2, combat, gu};

use crate::army::{at_rest, attack_move};
use crate::tuning::combat::RESEND_GU;
use crate::{Known, Profile, Turn, View};

/// How a combat AI fights, chosen per fight (`core/arena.md > The fight`, Combat AI modes).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CombatMode {
    /// Its units Attack Move at the other side's objects (module docs).
    AttackMove,
    /// Its units hold where they were placed (module docs).
    Hold,
}

/// A combat AI: one player's, fighting in one mode (module docs).
#[derive(Clone, Debug)]
pub struct CombatAi {
    player: PlayerId,
    mode: CombatMode,
    /// Hold: whether its units have had their Hold order.
    held: bool,
    /// Attack-move: each unit's target and where it was last sent, by unit; a unit gone from the map is dropped.
    aims: BTreeMap<ObjectId, Aim>,
}

/// Attack-move: a unit's target and where the unit was last sent (module docs).
#[derive(Copy, Clone, Debug, PartialEq)]
struct Aim {
    target: ObjectId,
    /// Where the target was when the unit was last sent to it.
    sent: Vec2,
}

/// An enemy object as the player knows it ([`aim`]): where it is and the domain it is targeted in ([`domain`]).
#[derive(Copy, Clone, Debug, PartialEq)]
struct Enemy {
    id: ObjectId,
    at: Vec2,
    domain: Domain,
}

impl CombatAi {
    /// A combat AI for `player`, fighting in `mode`.
    pub fn new(player: PlayerId, mode: CombatMode) -> Self {
        Self {
            player,
            mode,
            held: false,
            aims: BTreeMap::new(),
        }
    }

    /// The player it plays.
    pub fn player(&self) -> PlayerId {
        self.player
    }

    pub fn mode(&self) -> CombatMode {
        self.mode
    }

    /// Attack-move: `unit`'s target (module docs), while it has one.
    pub fn target(&self, unit: ObjectId) -> Option<ObjectId> {
        self.aims.get(&unit).map(|aim| aim.target)
    }

    /// The player's commands for the step to tick `sim.tick() + 1`, from the game as it is now (module docs). None once
    /// the player is defeated or the game is over: the gate would refuse them.
    pub fn think(&mut self, sim: &Sim) -> Vec<PlayerCommand> {
        // No start location is needed: it neither builds nor gathers.
        let view = View::new(sim, self.player, &[]);
        if !view.in_game() {
            return Vec::new();
        }
        // It plays no profile: its turn's is the default, which nothing of its reads.
        let mut turn = Turn::new(&view, Profile::default(), None);
        match self.mode {
            CombatMode::Hold => self.hold(&mut turn),
            CombatMode::AttackMove => self.attack_move(sim, &mut turn),
        }
        turn.into_commands()
    }

    /// Hold (module docs): every unit of its on the map holds, once.
    fn hold(&mut self, turn: &mut Turn<'_, '_>) {
        if std::mem::replace(&mut self.held, true) {
            return;
        }
        let units: Vec<ObjectId> = units(turn.view()).map(|o| o.id).collect();
        if !units.is_empty() {
            turn.give(Command::Order {
                units,
                kind: OrderKind::Hold,
                queue: false,
            });
        }
    }

    /// Attack-move (module docs): each unit's target, and one Attack Move to each target for the units sent to it.
    fn attack_move(&mut self, sim: &Sim, turn: &mut Turn<'_, '_>) {
        let view = turn.view();
        let army: Vec<&Object> = units(view).collect();
        self.aims
            .retain(|id, _| army.binary_search_by_key(id, |o| o.id).is_ok());
        let Some(centre) = centroid(army.iter().map(|o| o.pos)) else {
            return;
        };
        let enemies: Vec<Enemy> = (view.known().iter())
            .filter(|k| k.owner.is_some_and(|p| p != view.player()) && k.hp.is_some())
            .map(|k| Enemy {
                id: k.id,
                at: k.pos,
                domain: domain(sim, k),
            })
            .collect();
        let research = sim.research();
        // The units to send, by target, with where the target is.
        let mut sent: BTreeMap<ObjectId, (Vec2, Vec<ObjectId>)> = BTreeMap::new();
        for o in army {
            let mut slots = combat::WeaponSlots::default();
            let weapons = combat::weapons(o, research, &mut slots);
            let last = self.aims.get(&o.id).copied();
            let Some(target) = aim(last.map(|a| a.target), centre, &enemies, |d| weapons.can_hit(d)) else {
                self.aims.remove(&o.id);
                continue;
            };
            let send = last.is_none_or(|last| {
                last.target != target.id || (at_rest(o) && last.sent.distance(target.at) > gu(RESEND_GU))
            });
            if send {
                let aim = Aim {
                    target: target.id,
                    sent: target.at,
                };
                self.aims.insert(o.id, aim);
                sent.entry(target.id)
                    .or_insert_with(|| (target.at, Vec::new()))
                    .1
                    .push(o.id);
            }
        }
        for (to, units) in sent.into_values() {
            attack_move(turn, &units, to);
        }
    }
}

/// The player's units on the map, in id order: those that take orders.
fn units<'a>(view: &View<'a>) -> impl Iterator<Item = &'a Object> + 'a {
    view.own().filter(|o| o.orders.is_some())
}

/// The domain `enemy` is targeted in, as the player knows it, as the gate has it: its own while the player sees it
/// (`combat::object_domain`: Ground for an aircraft down on an Airfield's slot), its type's while the player remembers
/// it (`combat::kind_domain`).
fn domain(sim: &Sim, enemy: &Known) -> Domain {
    match sim.object(enemy.id) {
        Some(o) if enemy.in_sight => combat::object_domain(o),
        _ => combat::kind_domain(enemy.kind),
    }
}

/// A unit's target (module docs): `current` while it is one of those the unit may aim at, else the one of those
/// nearest `centre` (the centroid of the unit's army), ties broken by the lower id. Those it may aim at are the
/// `enemies` it can hit (`hits`: whether it can hit a target in a domain), or all of them when it can hit none. `None`
/// without an enemy.
fn aim(current: Option<ObjectId>, centre: Vec2, enemies: &[Enemy], hits: impl Fn(Domain) -> bool) -> Option<Enemy> {
    let any = enemies.iter().any(|e| hits(e.domain));
    let may = |e: &&Enemy| !any || hits(e.domain);
    let kept = current.and_then(|id| enemies.iter().filter(may).find(|e| e.id == id));
    let distance = |e: &Enemy| e.at.distance_squared(centre);
    let nearest =
        || (enemies.iter().filter(may)).min_by(|a, b| distance(a).total_cmp(&distance(b)).then(a.id.cmp(&b.id)));
    kept.or_else(nearest).copied()
}

/// The mean of `points`; `None` for none.
fn centroid(points: impl Iterator<Item = Vec2>) -> Option<Vec2> {
    let (sum, n) = points.fold((Vec2::ZERO, 0u32), |(sum, n), p| (sum + p, n + 1));
    (n > 0).then(|| sum / n as f32)
}
