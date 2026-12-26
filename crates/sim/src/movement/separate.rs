//! Idle units that overlap move apart — `systems/units.md > UnitCollision > Units that already overlap > Idle units
//! push apart`.
//!
//! - **Who**: a unit that yields (`yielding::can_yield`: an owner, no order at all, no goal, not in an attack
//!   sequence, able to move) and is at rest, whose box overlaps another unit's of its layer by I1's own predicate
//!   (`space::overlaps`; ground and underground, the layers with hard collision). Only the exceptions of
//!   `space::blocks` ever bring two boxes to overlap, so today it is a Drone whose Gather ended inside another.
//! - **Which way**: away from the overlapping unit with the lowest id, along the axis on which it is out soonest
//!   (the smaller overlap; x on a tie). On an axis where the two centres coincide, the unit with the lower id goes
//!   the negative way (west, north) and the other the positive: no randomness, and two idle units part.
//!   If nothing lets it move that way (a wall, a unit it doesn't overlap), it tries the other axis, then the
//!   two ways back through the unit.
//! - **How far**: `Movement::separate_speed_su` a tick, at most its own speed, and no farther than to where the two
//!   boxes touch: minimal, just until clear. It is a plain step for every movement model but StrideMovement, like a
//!   yielding unit's sidestep: a unit with momentum takes it without any, so it neither overshoots nor swings back.
//!   A StrideMovement unit walks to where it is clear instead, in its stride's steps ([`step`]).
//! - **Collision stays hard**: the step goes through `World::shuffle` like any other, so it never enters a unit
//!   the mover doesn't already overlap, nor a blocked tile. A unit shut in on every side stays where it is.
//!
//! A stack of `n` idle units on one point comes apart one unit at a time, the highest id first: within
//! `51 × (n − 1)` ticks for Drones (the box around a Drone's diamond, about 51 su, at 1 su a tick each), and sooner
//! while two of them move at once (`tests/movement_separate.rs`).

use glam::Vec2;

use super::collide::World;
use super::space::{Body, overlaps, resting};
use super::stride;
use crate::defs::MovementAttrs;
use crate::mover::{Locomotion, Mover, Orientation};
use crate::ruleset::rules;

/// One tick of an idle unit at rest (module docs): if its box overlaps another unit's, it takes a step off it.
/// Returns whether it overlapped one, moved or not. `facing` is its facing, and `turned` gets the angle it turned.
///
/// A StrideMovement unit walks its step off (`systems/units.md > StrideMovement > Rules`, Unordered moves are walked
/// too): to where it is clear along the way found, turning towards it at its TurnRate and taking its stride's steps
/// (`stride::walk_to`), so it ends facing the way it moved; its stride is back at its start once it overlaps no unit.
pub(super) fn step(
    pos: &mut Vec2,
    facing: &mut f32,
    turned: &mut f32,
    mover: &mut Mover,
    movement: &MovementAttrs,
    world: &mut World,
    touched: &mut Vec<usize>,
) -> bool {
    let tuning = &rules().tuning.movement;
    let me = *world.body();
    let Some(other) = overlapping(world, &me, *pos).map(|index| world.bodies[index]) else {
        return false;
    };
    let (offset, reach) = (*pos - other.pos, me.half + other.half);
    let overlap = reach - offset.abs();
    // The way out on each axis: away from the other's middle; where the middles coincide, by id.
    let away = |axis: usize| {
        if offset[axis] != 0.0 {
            offset[axis] > 0.0
        } else {
            me.id > other.id
        }
    };
    let near = usize::from(overlap.y < overlap.x);
    let step = (movement.max_speed() * mover.speed_factor).min(tuning.separate_speed_su);
    let from = *pos;
    let walks = matches!(movement, MovementAttrs::Stride { .. });
    let mut spot = None;
    for (axis, positive) in [
        (near, away(near)),
        (1 - near, away(1 - near)),
        (near, !away(near)),
        (1 - near, !away(1 - near)),
    ] {
        // Where the two boxes touch on that side, and a step towards it.
        let clear = resting(other.pos[axis], reach[axis], !positive) - from[axis];
        let mut d = Vec2::ZERO;
        d[axis] = if positive { clear.min(step) } else { clear.max(-step) };
        touched.clear();
        let to = world.shuffle(from, d, touched);
        if to != from {
            if walks {
                let mut clear_at = from;
                clear_at[axis] += clear;
                spot = Some(clear_at);
            } else {
                *pos = to;
            }
            break;
        }
    }
    // Turning in place, it stands this tick.
    if let Some(d) = spot.and_then(|spot| stride::walk_to(movement, mover, from, facing, turned, spot)) {
        touched.clear();
        *pos = world.shuffle(from, d, touched);
        // A walker's step cut to nothing stops its stride (`systems/units.md > UnitCollision > Collision Response`).
        if walks && *pos == from && d != Vec2::ZERO {
            mover.end_stride();
        }
    }
    mover.sidestep = None;
    mover.velocity = *pos - from;
    mover.locomotion = if mover.velocity == Vec2::ZERO {
        Locomotion::Stationary
    } else {
        Locomotion::Moving
    };
    mover.orientation = match spot {
        Some(spot) if *turned > 0.0 => Orientation::Turning(spot),
        _ => Orientation::Maintaining,
    };
    if walks && overlapping(world, &me, *pos).is_none() {
        // Clear: it stands, and sets off again at its stride's first step.
        mover.end_stride();
    }
    mover.blocked_ticks = 0;
    true
}

/// The unit of `me`'s layer with the lowest id whose box overlaps `me`'s at `pos`, by index: bodies are in id order.
fn overlapping(world: &World, me: &Body, pos: Vec2) -> Option<usize> {
    let layer = world.layer?;
    let mut first: Option<usize> = None;
    layer.near(pos - me.half, pos + me.half, |index| {
        let other = &world.bodies[index as usize];
        if other.id != me.id && overlaps(me, pos, other) {
            first = Some(first.map_or(index as usize, |found| found.min(index as usize)));
        }
    });
    first
}
