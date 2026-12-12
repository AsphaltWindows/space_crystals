//! The Phase Anchor in flight (`systems/mechanics/anchored_teleport.md > Stage 1: launch`): a small amber diamond
//! with a ring, flying straight over everything at its position now, which every player sees while that point is over
//! a tile they see; it has no vision of its own. It is gone with the anchor (landed, fizzled, its caster shifted),
//! as `Sim::anchor_of` has it. Its look is **Placeholder (not in the design: the anchor's look)**.

use bevy::prelude::*;
use sc_sim::anchor::Anchor;
use sc_sim::{Sim, VisibilityState};

use super::blasts::ring;
use crate::coords::{drawn_at_height, view_to_world};
use crate::fog::Sight;
use crate::shapes::ColorMesh;

const ANCHOR_COLOR: Srgba = Srgba::rgb(1.0, 0.72, 0.2);
/// The diamond's half-height and the ring's radius and width, su.
const DIAMOND: f32 = 9.0;
const RING_RADIUS: f32 = 14.0;
const RING_WIDTH: f32 = 2.0;
/// How high above its point on the ground it flies, su.
const FLIGHT_LIFT: f32 = 24.0;

/// An anchor to draw: where it is (view space).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct AnchorMark {
    pub center: Vec2,
}

/// The anchors in flight that `sight` sees, at their interpolated positions.
pub fn anchor_marks(sim: &Sim, sight: &Sight, alpha: f32) -> Vec<AnchorMark> {
    (sim.objects())
        .filter_map(|o| sim.anchor_of(o.id))
        .filter_map(|(_, anchor)| anchor_mark(sim, sight, alpha, &anchor))
        .collect()
}

/// `anchor`'s mark, if the point it is at over a tile `sight` sees.
pub fn anchor_mark(sim: &Sim, sight: &Sight, alpha: f32, anchor: &Anchor) -> Option<AnchorMark> {
    let now = anchor.at(sim.tick());
    let before = anchor.at(sim.tick().saturating_sub(1));
    let pos = before.lerp(now, alpha);
    (sight.at(now) == VisibilityState::Visible).then(|| AnchorMark {
        center: drawn_at_height(pos, sim.map().height_at(pos)) + Vec2::new(0.0, FLIGHT_LIFT),
    })
}

/// Draws `mark`: a diamond inside a ring.
pub(super) fn anchor_shape(mesh: &mut ColorMesh, mark: AnchorMark, z: f32) {
    let c = view_to_world(mark.center);
    let diamond = [
        c + Vec2::new(0.0, DIAMOND),
        c + Vec2::new(DIAMOND * 0.7, 0.0),
        c + Vec2::new(0.0, -DIAMOND),
        c + Vec2::new(-DIAMOND * 0.7, 0.0),
    ];
    mesh.polygon(&diamond, z, ANCHOR_COLOR.into());
    ring(mesh, c, RING_RADIUS, RING_WIDTH, ANCHOR_COLOR.with_alpha(0.6).into(), z);
}
