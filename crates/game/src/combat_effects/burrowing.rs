//! A unit burrowing or surfacing: its progress bar ([`burrow_done`], drawn by `super::HpBar::burrow_done`), and, while
//! it surfaces, the outline of the spot it has reserved ([`reserved_spots`]; `factions/syndicate/units/
//! subterranean_transport.md > Looks`). Placeholders until the art pass.
//!
//! Both read the sim's own state (`sc_sim::vehicle_deploy::under_way`, `sc_sim::underground::reserved_as`) and show to
//! whoever sees the unit (`Sight::sees`): the sim gives the client nothing to tell the owner's view from another's,
//! and the spot is an obstacle that every player's ground units collide with.

use bevy::prelude::*;
use sc_sim::{Object, SU_PER_GU, Sim};

use crate::fog::Sight;
use crate::shapes::ColorMesh;

/// The outline's colour: Placeholder (not in the design: the art direction), a pale cyan.
const SPOT_COLOR: Color = Color::srgba(0.75, 0.95, 1.0, 0.85);
/// The outline's thickness, su.
const SPOT_WIDTH: f32 = 2.0;

/// The share done of `o`'s burrow or surface under way, if one is: its vehicle deploy takes it into or out of the
/// ground (`sc_sim::underground::is_underground`).
pub fn burrow_done(o: &Object) -> Option<f32> {
    let (into, progress) = sc_sim::vehicle_deploy::under_way(o)?;
    let underground = sc_sim::underground::is_underground;
    (underground(o.kind) != underground(into)).then(|| progress.ratio().clamp(0.0, 1.0))
}

/// A spot reserved by a surfacing unit, as its Silhouette lies on it: its centre (view space), its half extents, su,
/// and the sim facing its box is turned by (0 for a Silhouette that doesn't turn, `ObjectDef::silhouette_turns`).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ReservedSpot {
    pub center: Vec2,
    pub half: Vec2,
    pub facing: f32,
}

impl ReservedSpot {
    /// Its box's corners in their turn (view space), each of its sides moved `inset` su inwards.
    pub fn corners(&self, inset: f32) -> [Vec2; 4] {
        let along = sc_sim::math::facing_vector(self.facing);
        let (a, b) = (along * (self.half.x - inset), along.perp() * (self.half.y - inset));
        let c = self.center;
        [c - a - b, c + a - b, c + a + b, c - a + b]
    }
}

/// The spots reserved by the surfacing units among those `sight` sees, each as the ground unit it becomes would stand
/// on it: where it surfaces (`sc_sim::underground::surface_pos`), turned with its facing.
pub fn reserved_spots(sim: &Sim, sight: &Sight) -> Vec<ReservedSpot> {
    sim.objects()
        .filter(|o| sight.sees(o))
        .filter_map(|o| {
            let into = sc_sim::underground::reserved_as(o)?;
            Some(ReservedSpot {
                center: sc_sim::underground::surface_pos(o),
                half: into.def().half_extents().unwrap_or(Vec2::splat(SU_PER_GU / 2.0)),
                facing: if into.def().silhouette_turns() { o.facing } else { 0.0 },
            })
        })
        .collect()
}

/// `spot`'s outline: four thin bands on the ground along its box's sides, inside its extents.
pub fn spot_shape(mesh: &mut ColorMesh, spot: ReservedSpot, z: f32) {
    let world = |corners: [Vec2; 4]| corners.map(crate::coords::view_to_world);
    let (outer, inner) = (world(spot.corners(0.0)), world(spot.corners(SPOT_WIDTH)));
    for i in 0..4 {
        let j = (i + 1) % 4;
        // Counter-clockwise in world space: the view's +y south mirrors the corners' turn.
        mesh.polygon(&[outer[j], outer[i], inner[i], inner[j]], z, SPOT_COLOR);
    }
}
