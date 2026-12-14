//! The Lay Mine order's behaviour (`OrderKind::LayMine`), `factions/gdo/units/twister.md > Mines`: a unit lays a mine
//! from its stock (`crate::stock`) at a point, anywhere on the map.
//!
//! - **The drive**: the unit heads for its own destination, as a Move to the point does: a group's is the magic box's
//!   (`systems/controls/commands.md > Group Destinations (Magic Box)`, `Order::slot`), given at the click, so a group
//!   outside the box lays its mines in its own shape, and one converging lays them where the crowd stops each unit
//!   ([`run`]).
//! - **The stop**: once its move has ended, arrived or not, it stands for its mine's laying frames
//!   (`MineDef::lay_frames`, `Behaviour::LayMine`), × its owner's research (`Job::LayMine`, `crate::tech_effects`).
//! - **The lay** is the step right after phase 5a (`Sim::step_lays`, `crate::combat::mines`), since behaviours bring
//!   no object into the game: the mine comes into the game where the unit stands then, its stock holds one less, and the
//!   order ends; its queued orders go on from the next tick. A Lay Mine that starts with an empty stock (a queued one,
//!   judged as it was given, as a Launch is) ends there in its first tick, with no lay.

use glam::Vec2;

use super::state::Behaviour;
use super::steps::{OrderGate, Run, Steps, path_group};
use super::world::{Unit, World};
use super::{Order, OrderKind, kinds};
use crate::augmentation::Research;
use crate::combat::mines;
use crate::defs::Job;
use crate::ids::ObjectId;
use crate::mover::{MoveGoal, MoveStatus};
use crate::object::Object;
use crate::sim::Reject;
use crate::units::Tick;

/// One tick of a Lay Mine (module docs): once the unit's move has ended, it stops, and its laying runs until
/// `tick` plus its mine's laying frames at its owner's research (`research`, `crate::tech_effects::time`). Never
/// complete: the step after the phase ends it.
pub(super) fn run(until: &mut Option<Tick>, unit: &mut Unit, tick: Tick, research: Research) -> bool {
    if until.is_none() && unit.mover.status != MoveStatus::Moving {
        unit.mover.stop();
        let ratio = crate::tech_effects::time(research, unit.owner, unit.kind, Job::LayMine);
        let frames = mines::carried(unit.kind).map_or(0, |def| ratio.frames(def.lay_frames));
        *until = Some(tick.saturating_add(frames));
    }
    false
}

/// What `o`'s current order is to the step right after phase 5a, if it is a Lay Mine (module docs): `Some(true)` once
/// its laying is done by `tick`, `Some(false)` while it drives or lays.
pub(crate) fn laying(o: &Object, tick: Tick) -> Option<bool> {
    let active = o.orders.as_ref()?.current.as_ref()?;
    match (active.order.kind, &active.state) {
        (OrderKind::LayMine(_), Behaviour::LayMine { until }) => Some(until.is_some_and(|until| until <= tick)),
        (OrderKind::LayMine(_), _) => Some(false),
        _ => None,
    }
}

/// `factions/gdo/units/twister.md > Mines`: the units whose stock holds mines take it, with a mine in stock (the
/// gate). It heads for the point, not laying yet.
impl Steps for kinds::LayMine {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, _at: Vec2) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_lay_mine(units)
    }

    /// The unit heads for its own destination, the group's path field anchored on the clicked point.
    fn start(&self, order: &Order, at: Vec2, unit: &mut Unit, world: &World) -> Behaviour {
        let goal = MoveGoal::Point(order.slot.unwrap_or(at));
        unit.mover.go_to(goal, Some(path_group(order, at)), world.tick);
        Behaviour::LayMine { until: None }
    }

    fn run(&self, _order: &mut Order, _at: Vec2, state: &mut Behaviour, cx: &mut Run) -> bool {
        let Behaviour::LayMine { until } = state else {
            return true;
        };
        run(until, cx.unit, cx.world.tick, cx.world.research)
    }
}
