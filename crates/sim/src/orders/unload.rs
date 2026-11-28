//! (M6-ST1) The Unload All order's behaviour (`OrderKind::UnloadAll`, plan decision T94),
//! `factions/syndicate/units/subterranean_transport.md > Placeholder stats`: "**Unloading**: **F: Unload All** (above
//! ground only; they come out around it)" (`crate::carry`).
//!
//! - **It stops**: the order's start stops the carrier, as every order's but a Move to a point does
//!   (`super::run::start`).
//! - **The unload** is a step of the economy phase (`Sim::step_unloads`, beside the buildings' that let units out),
//!   since behaviours bring no object onto the map: it waits for the carrier to come to rest (`Mover::momentum`: a
//!   tracked vehicle brakes off its speed over a few ticks), then puts its passengers on the map round it and ends the
//!   order; its queued orders go on from the next tick, as after any order that completed
//!   (`systems/controls/commands.md > Unit Command`). So the behaviour itself never completes ([`run`]).
//!   `systems/mechanics/carrying.md > Unloading`: "**On the move, it stops first**: the passengers come out once the
//!   carrier is at rest".
//! - **A queued Unload All** that starts with no one aboard, or with the carrier no longer one that loads, ends with no
//!   unload: the gate judged it as it was given.
//!
//! (M6-R2) **A Landing carrier's orders** (`systems/mechanics/carrying.md > Landing carrier`, `crate::carry`): its
//! targeted Unload All (`OrderKind::UnloadAllAt`, [`run_at`]) and its Load (`OrderKind::Load`, [`run_load`]) fly it
//! to land by Field landing, asking for it in each tick until it is on its spot (`Mover::land_at`;
//! `systems/mechanics/aircraft_landing.md > Field landing`: "a blocked spot means the nearest free spot"). Down, the
//! economy phase's steps do the rest and end the order (`Sim::step_unloads`, `Sim::step_loads`): "On the move, it stops
//! first" is its landing. Neither behaviour completes by itself.

use glam::Vec2;

use super::OrderKind;
use super::world::{Unit, World};
use crate::ids::ObjectId;
use crate::mover::{MoveGoal, MoveStatus};
use crate::object::Object;
use crate::units::Tick;

/// One tick of an Unload All (module docs): never complete, the economy phase's step ending it.
pub(super) fn run() -> bool {
    false
}

/// (M6-R2) One tick of a targeted Unload All at `at` (module docs): until the carrier is on a spot, it asks to land at
/// the free one nearest `at`. Never complete.
pub(super) fn run_at(at: Vec2, unit: &mut Unit) -> bool {
    if unit.landing().is_none() {
        unit.mover.land_at(at);
    }
    false
}

/// (M6-R2) One tick of a Load of unit `target` (module docs): until the carrier is on a spot, it asks to land at the
/// free one nearest the unit, beside it, the unit itself in the way (`Sim::field_spot`). Never complete: with the
/// unit gone from the map (aboard, or out of the game), the economy phase's step ends it.
pub(super) fn run_load(target: ObjectId, unit: &mut Unit, world: &World) -> bool {
    if unit.landing().is_none()
        && let Some(target) = world.get(target)
    {
        unit.mover.land_at(target.pos);
    }
    false
}

/// Whether `o`'s current order is an Unload All, untargeted or (M6-R2) targeted, for the economy phase's step (module
/// docs).
pub(crate) fn unloading(o: &Object) -> bool {
    (o.orders.as_ref())
        .and_then(|orders| orders.current.as_ref())
        .is_some_and(|active| matches!(active.order.kind, OrderKind::UnloadAll | OrderKind::UnloadAllAt(_)))
}

/// One tick of a Drop at `at` (`crate::paradrop`): once the carrier is off any spot and not on a take-off run
/// (`Mover::holds_orders`: no one jumps during it), its flight to the point, `sent` once; there (its glide arrived), the
/// drop is due from this tick (`next`), for the economy phase's step, which ends the order (`Sim::step_drops`). Never
/// complete.
pub(super) fn run_drop(at: Vec2, sent: &mut bool, next: &mut Option<Tick>, unit: &mut Unit, world: &World) -> bool {
    if next.is_some() || unit.mover.holds_orders() || unit.landing().is_some() {
        return false;
    }
    if !*sent {
        unit.mover.go_to(MoveGoal::Point(at), None, world.tick);
        *sent = true;
    } else if unit.mover.status != MoveStatus::Moving {
        *next = Some(world.tick);
    }
    false
}
