//! The landing marker of a falling bomb (`factions/syndicate/units/specter.md > Looks`): while a bomb is in the air,
//! on the ground it lands on, a ring that closes in as it falls with a cross at its middle, in the bomb owner's
//! colour. Only the owner sees it: another player sees the bomb fall ([`super::projectiles`]) and never where it was
//! aimed, so the marker is not a function of the fog. A bomb is a projectile whose attack falls a fixed time
//! (`sc_sim::defs::units::AttackAttrs::fall_ticks`). Placeholder (not in the design: the art pass): the look.

use bevy::prelude::*;
use sc_sim::{ObjectKind, Sim};

use super::projectiles::Flight;
use crate::coords::{drawn_at_height, view_to_world};
use crate::fog::Sight;
use crate::object_render::player_color;
use crate::shapes::ColorMesh;

/// The ring's radius as the bomb leaves and as it lands, its width, and the cross's arm, su (placeholders).
const RING_FROM: f32 = 40.0;
const RING_TO: f32 = 14.0;
const RING_WIDTH: f32 = 2.5;
const ARM: f32 = 8.0;
/// The ring's segments.
const SEGMENTS: usize = 32;

/// A landing marker (module docs), view space.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BombMark {
    /// The spot the bomb lands on, as drawn.
    pub at: Vec2,
    /// How far it has fallen, 0 as it left to 1 as it lands.
    pub progress: f32,
    pub color: Color,
}

/// Whether `weapon` drops bombs: its attack has a fixed fall.
fn drops_bombs(weapon: Option<ObjectKind>) -> bool {
    let attack = weapon.and_then(|kind| kind.def().unit.as_ref().and_then(|u| u.attack.as_ref()));
    attack.is_some_and(|a| a.fall_ticks.is_some())
}

/// The markers to draw: one for each bomb of `sight`'s player still falling.
pub fn bomb_marks(sim: &Sim, sight: &Sight, flights: &[Flight], alpha: f32) -> Vec<BombMark> {
    flights
        .iter()
        .filter(|f| f.owner == Some(sight.player()) && f.flying(sim) && drops_bombs(f.weapon))
        .map(|f| BombMark {
            at: drawn_at_height(f.to, sim.map().height_at(f.to) + f.lift.1),
            progress: f.progress(sim, alpha),
            color: player_color(f.owner),
        })
        .collect()
}

/// Draws `mark` (module docs).
pub(super) fn bomb_mark_shape(mesh: &mut ColorMesh, mark: &BombMark, z: f32) {
    let center = view_to_world(mark.at);
    let radius = RING_FROM + (RING_TO - RING_FROM) * mark.progress;
    let color: Color = mark.color.with_alpha(0.85);
    let along = |i: usize| {
        let a = i as f32 * std::f32::consts::TAU / SEGMENTS as f32;
        center + Vec2::new(a.cos(), a.sin()) * radius
    };
    for i in 0..SEGMENTS {
        mesh.segment(along(i), along(i + 1), RING_WIDTH, z, color);
    }
    mesh.segment(center - Vec2::X * ARM, center + Vec2::X * ARM, RING_WIDTH, z, color);
    mesh.segment(center - Vec2::Y * ARM, center + Vec2::Y * ARM, RING_WIDTH, z, color);
}

#[cfg(test)]
mod tests;
