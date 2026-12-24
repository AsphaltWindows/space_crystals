//! The leash ring: while the local player has a launched drone selected, or the operator it is on the leash of, a ring
//! on the ground round the operator where the leash ends, each operator's once ([`leashes`]). It is the line the
//! drone's centre crosses as its Silhouette comes its leash from the operator's centre (`sc_sim::tether::past_leash`;
//! `systems/combat.md > Range Measurement`): the drone's Silhouette is round, and the line a circle, the leash and the
//! drone's radius from the operator's centre; for a box that never turns, the square of its half extents rounded by the
//! leash ([`ring`]). Past it the drone falls and explodes. Each point is
//! drawn at the terrain's height, as a cast's circle is ([`super::cast`]), at the back of the indicators. Placeholder
//! look: a thin pale blue line.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use sc_sim::tech_effects::TechEffects;
use sc_sim::{Map, Object, ObjectId, PlayerId, SU_PER_GU, Sim, tether};

use crate::coords::{drawn_position, view_to_world};
use crate::selection::Selection;
use crate::shapes::ColorMesh;

/// The line's width, su, its colour, and the segments of each of its four arcs (placeholders).
const WIDTH: f32 = 2.5;
pub const LEASH_COLOR: Color = Color::srgba(0.55, 0.85, 1.0, 0.8);
const ARC_SEGMENTS: usize = 24;

/// A drone on its leash, by its operator's id and its own.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Leash {
    pub operator: ObjectId,
    pub drone: ObjectId,
}

/// The leashes whose rings show to `player`, whose `selection` this is (module docs): of its selected drones, and of its
/// selected operators whose drones are out, each operator's once, in the operators' id order.
pub fn leashes(sim: &Sim, selection: &Selection, player: PlayerId) -> Vec<Leash> {
    let leash = |o: &Object| match (o.tether, o.drone) {
        (Some(tether), _) => Some(Leash {
            operator: tether.operator,
            drone: o.id,
        }),
        (None, Some(drone)) => Some(Leash { operator: o.id, drone }),
        (None, None) => None,
    };
    let held = |leash: &Leash| (sim.object(leash.operator)).is_some_and(|o| o.drone == Some(leash.drone));
    let mut leashes: Vec<Leash> = (selection.ids())
        .filter_map(|id| sim.object(id))
        .filter(|o| o.owner == Some(player))
        .filter_map(leash)
        .filter(held)
        .collect();
    leashes.sort_unstable();
    leashes.dedup();
    leashes
}

/// Where `leash`'s ring runs on the ground, at the render `alpha` (module docs): the points of its four arcs, each the
/// leash's radius round a corner of the square of the drone's half extents, from the east round to
/// the east again, its last point its first; the straight lines between the arcs join their ends. A round drone's
/// square is its centre, and the arcs' radius the leash and its own radius: a circle. The leash is the drone's with its
/// owner's research (`effects`, `Sim::tech_effects`; `tether::leash`). None if either has left the game, or the
/// drone's type has no leash.
pub fn ring(sim: &Sim, leash: Leash, alpha: f32, effects: &TechEffects) -> Option<Vec<Vec2>> {
    let operator = sim.object(leash.operator)?;
    let drone = sim.object(leash.drone)?;
    let reach = tether::leash(drone, effects)? * SU_PER_GU;
    let def = drone.kind.def();
    let (half, reach) = match def.radius() {
        Some(radius) => (Vec2::ZERO, reach + radius),
        None => (def.half_extents().unwrap_or(Vec2::ZERO), reach),
    };
    let centre = operator.prev_pos.lerp(operator.pos, alpha);
    let corners = [
        Vec2::new(1.0, 1.0),
        Vec2::new(-1.0, 1.0),
        Vec2::new(-1.0, -1.0),
        Vec2::new(1.0, -1.0),
    ];
    let mut points: Vec<Vec2> = (corners.into_iter().enumerate())
        .flat_map(|(quarter, corner)| {
            (0..=ARC_SEGMENTS).map(move |i| {
                let a = (quarter as f32 + i as f32 / ARC_SEGMENTS as f32) * FRAC_PI_2;
                centre + half * corner + Vec2::new(a.cos(), a.sin()) * reach
            })
        })
        .collect();
    points.push(points[0]);
    Some(points)
}

/// Draws a ring through the ground `points` ([`ring`]), each at the terrain's height, at `z`.
pub(super) fn draw(mesh: &mut ColorMesh, map: &Map, points: &[Vec2], z: f32) {
    let drawn: Vec<Vec2> = (points.iter())
        .map(|&p| view_to_world(drawn_position(map, p)))
        .collect();
    for pair in drawn.windows(2) {
        mesh.segment(pair[0], pair[1], WIDTH, z, LEASH_COLOR);
    }
}
