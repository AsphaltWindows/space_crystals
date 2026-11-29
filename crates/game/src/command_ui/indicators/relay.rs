//! The Relay's highlights: while the Relay awaits its target Prism (`factions/syndicate/units/laser_battery.md > Relay
//! (ability, deployed only) > Giving the order`), a ring round each Prism that every selected Battery can reach, which
//! the sim says (`sc_sim::Sim::relay_targets`: the gate's own search). Placeholder look: a thin pale blue ring, as the
//! leash's, round the Prism's box.

use std::f32::consts::TAU;

use bevy::prelude::*;
use sc_sim::{ObjectId, PlayerId, Sim};

use super::leash::LEASH_COLOR;
use crate::command_ui::interface::{InterfaceState, PanelCommand, recipients};
use crate::coords::{drawn_position, view_to_world};
use crate::selection::Selection;
use crate::shapes::ColorMesh;

/// The ring's gap from the Prism's box, its width (su) and its segments (placeholders).
const GAP: f32 = 10.0;
const WIDTH: f32 = 2.5;
const SEGMENTS: usize = 32;

/// The Prisms to ring: those the selected Batteries can reach while the Relay awaits its target, in id order, none
/// otherwise.
pub fn highlights(sim: &Sim, player: PlayerId, selection: &Selection, interface: InterfaceState) -> Vec<ObjectId> {
    if interface.pending() != Some(PanelCommand::Relay) {
        return Vec::new();
    }
    sim.relay_targets(player, &recipients(selection, PanelCommand::Relay))
}

/// Draws the ring round Prism `id`, at the render `alpha`, at `z`.
pub(super) fn draw(mesh: &mut ColorMesh, sim: &Sim, id: &ObjectId, alpha: f32, z: f32) {
    let Some(o) = sim.object(*id) else { return };
    let radius = o.kind.def().half_extents().map_or(0.0, |half| half.max_element()) + GAP;
    let centre = o.prev_pos.lerp(o.pos, alpha);
    let point = |i: usize| {
        let a = i as f32 / SEGMENTS as f32 * TAU;
        view_to_world(drawn_position(sim.map(), centre + Vec2::new(a.cos(), a.sin()) * radius))
    };
    for i in 0..SEGMENTS {
        mesh.segment(point(i), point(i + 1), WIDTH, z, LEASH_COLOR);
    }
}
