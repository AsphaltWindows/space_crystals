//! The movement models with momentum, which carry a unit's velocity from tick to tick (`Mover::momentum`): DragMovement
//! (`super::drag`), FixedTurnRadiusMovement (`super::wheeled`) and SpeedTurnRadiusMovement (`super::tracked`). Each
//! replaces only the part of a unit's tick (`docs/movement.md > 6.3`, `> 6.7`): the shared rules give it the step a
//! unit without momentum would take (`super::follow`), and the model drives towards it. A unit of TurnRateMovement
//! stops within the tick and has none, and a Glider flies by its own model (`super::glider`).

use glam::Vec2;

use super::collide::World;
use super::drag::{Drag, Terms};
use super::tracked::Tracked;
use super::wheeled::Wheeled;
use crate::defs::MovementAttrs;
use crate::math;
use crate::mover::Mover;

/// One unit's model with momentum for this tick.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum Model {
    Drag(Drag),
    Wheeled(Wheeled),
    Tracked(Tracked),
}

impl Model {
    /// The model of a unit with these movement numbers and this mover, `None` for one that stops within the tick.
    /// `terms` are mostly what only DragMovement asks: whether the tile under its centre is Rugged terrain
    /// (`systems/units.md > HoverVehicle > RuggedTerrain`), and whether its base brakes by drag alone; and, for every
    /// model, whether it restarts pressed against an obstacle (`Terms::pressed`).
    pub(super) fn of(movement: &MovementAttrs, mover: &Mover, terms: Terms) -> Option<Self> {
        Drag::with(movement, mover.speed_factor, terms)
            .map(Model::Drag)
            .or_else(|| Wheeled::of(movement, mover).map(|model| Model::Wheeled(model.pressed(terms.pressed))))
            .or_else(|| Tracked::of(movement, mover).map(|model| Model::Tracked(model.pressed(terms.pressed))))
    }

    /// Whether the leg drives backwards (`Mover::reverses`): a wheeled or tracked unit's, on the Reverse order.
    pub(super) fn reverses(&self) -> bool {
        match self {
            Model::Wheeled(wheeled) => wheeled.reverses(),
            Model::Tracked(tracked) => tracked.reverses(),
            Model::Drag(_) => false,
        }
    }

    /// The speed the unit approaches a goal `dist` space units along its path at, from which it stops on it.
    pub(super) fn approach(&self, dist: f32) -> f32 {
        match self {
            Model::Drag(drag) => drag.approach(dist),
            Model::Wheeled(wheeled) => wheeled.approach(dist),
            Model::Tracked(tracked) => tracked.approach(dist),
        }
    }

    /// For a unit held to the line along the unit vector `dir` (a doorway's walk): its speed along `dir` this tick,
    /// towards `want`, and the angle it turned towards `dir` (a DragMovement unit at most `turn_rate`).
    pub(super) fn along(&self, dir: Vec2, want: f32, facing: &mut f32, turn_rate: f32, momentum: Vec2) -> (f32, f32) {
        match self {
            Model::Drag(drag) => drag.along(dir, want, facing, turn_rate, momentum),
            Model::Wheeled(wheeled) => wheeled.along(dir, want, facing, momentum),
            Model::Tracked(tracked) => tracked.along(dir, want, facing, momentum),
        }
    }

    /// A tick of a unit facing `facing`, with `momentum`, driving at the point `to` away with nothing in its way (a
    /// DragMovement unit turning at most `turn_rate`): its move, its momentum after (`super::drive_open`).
    pub(super) fn open(&self, to: Vec2, facing: &mut f32, turn_rate: f32, momentum: Vec2) -> Vec2 {
        match self {
            Model::Drag(drag) => drag.open(to, facing, turn_rate, momentum),
            Model::Wheeled(wheeled) => wheeled.open(to, facing, momentum),
            Model::Tracked(tracked) => tracked.open(to, facing, momentum),
        }
    }

    /// The velocity of a tick of [`Model::coast`] off `momentum`, facing `facing`, before what blocks it.
    pub(super) fn braked(&self, momentum: Vec2, facing: f32) -> Vec2 {
        let ahead = math::facing_vector(facing);
        match self {
            Model::Drag(drag) => drag.braking(momentum, facing).0,
            Model::Wheeled(wheeled) => ahead * wheeled.braking(momentum, ahead),
            Model::Tracked(tracked) => ahead * tracked.braking(momentum, ahead),
        }
    }

    /// A unit that isn't steering this tick brakes off the momentum it still has (`Locomotion::Stopping`).
    pub(super) fn coast(
        &self,
        pos: &mut Vec2,
        facing: f32,
        mover: &mut Mover,
        world: &mut World,
        touched: &mut Vec<usize>,
    ) {
        match self {
            Model::Drag(drag) => drag.coast(pos, facing, mover, world, touched),
            Model::Wheeled(wheeled) => wheeled.coast(pos, facing, mover, world, touched),
            Model::Tracked(tracked) => tracked.coast(pos, facing, mover, world, touched),
        }
    }
}
