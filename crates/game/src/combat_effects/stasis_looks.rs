//! The Shield Battery's looks (`factions/colonists/units/shield_battery.md > Stasis Shield`, `> Regeneration Field`):
//! a pale shell round each unit in stasis (`sc_sim::stasis`), drawn over its body under its bars, which every player
//! who sees the unit sees; and a faint ring of the field's radius on the ground round each Battery whose field gives,
//! not held (`sc_sim::regeneration_field::gives`), in its owner's colour, under everything else, seen as the Battery's bars are. The
//! shell is the design's, its colour and size **Placeholder (not in the design: the shell's look)**; the ring's look and
//! who sees it are **Placeholder (not in the design: the field's look, who sees it)**.

use bevy::prelude::*;
use sc_sim::{SU_PER_GU, Sim};

use super::blasts::ring;
use super::locks::{body_center, reach};
use crate::coords::{drawn_at_height, view_to_world};
use crate::fog::Sight;
use crate::object_render::player_color;
use crate::shapes::ColorMesh;
use crate::tuning::ClientTuning;

/// The shell's pale cyan, the width of its outline and how far outside the body's reach it stands, su.
const SHELL_COLOR: Srgba = Srgba::rgb(0.65, 0.95, 1.0);
const SHELL_WIDTH: f32 = 2.0;
const SHELL_GAP: f32 = 4.0;
const SHELL_SEGMENTS: usize = 24;
/// The ring's width, su, and its opacity.
const FIELD_WIDTH: f32 = 3.0;
const FIELD_ALPHA: f32 = 0.30;

/// A stasis shell: its middle (view space) and radius, su.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shell {
    pub center: Vec2,
    pub radius: f32,
}

/// A Regeneration Field's ring on the ground: its middle (view space), radius, su, and its owner's colour.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FieldRing {
    pub center: Vec2,
    pub radius: f32,
    pub color: Color,
}

/// The shells to draw: one round each unit in stasis that `sight` sees, at its interpolated position and its body's
/// height.
pub fn stasis_shells(sim: &Sim, sight: &Sight, alpha: f32, tuning: &ClientTuning) -> Vec<Shell> {
    (sim.objects())
        .filter(|o| sc_sim::stasis::holds(o) && sight.sees(o))
        .map(|o| Shell {
            center: body_center(sim, o, alpha, &tuning.look),
            radius: reach(o) + SHELL_GAP,
        })
        .collect()
}

/// The rings to draw: one round each object `sight` sees whose Regeneration Field gives, as far as the field reaches.
pub fn field_rings(sim: &Sim, sight: &Sight, alpha: f32) -> Vec<FieldRing> {
    (sim.objects())
        .filter(|o| sc_sim::regeneration_field::gives(o) && sight.sees(o))
        .filter_map(|o| {
            let def = sc_sim::regeneration_field::def_of(o.kind)?;
            let pos = o.prev_pos.lerp(o.pos, alpha);
            Some(FieldRing {
                center: drawn_at_height(pos, sim.map().height_at(pos)),
                radius: def.radius * SU_PER_GU,
                color: player_color(o.owner),
            })
        })
        .collect()
}

/// Draws `shell`: a faint disc inside an outline.
pub(super) fn shell_shape(mesh: &mut ColorMesh, shell: Shell, z: f32) {
    let center = view_to_world(shell.center);
    let disc: Vec<Vec2> = (0..SHELL_SEGMENTS)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / SHELL_SEGMENTS as f32;
            center + Vec2::new(a.cos(), a.sin()) * shell.radius
        })
        .collect();
    mesh.polygon(&disc, z, SHELL_COLOR.with_alpha(0.15).into());
    ring(
        mesh,
        center,
        shell.radius,
        SHELL_WIDTH,
        SHELL_COLOR.with_alpha(0.85).into(),
        z,
    );
}

/// Draws `field`'s ring.
pub(super) fn field_ring_shape(mesh: &mut ColorMesh, field: FieldRing, z: f32) {
    let color = field.color.with_alpha(FIELD_ALPHA);
    ring(mesh, view_to_world(field.center), field.radius, FIELD_WIDTH, color, z);
}
