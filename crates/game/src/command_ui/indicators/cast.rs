//! The circle of a cast that awaits its point: while a Shrine's Q or W awaits its point, a ring on the ground around
//! the point under the pointer, of the ability's radius, following the terrain's height, with a faint fill, so that the
//! player sees which units the cast would reach. In the Cast pointer's pink over a point the player sees now
//! (`crate::command_ui::cursor::CAST_COLOR`; `sc_sim::Sim::sees_point`), else in a muted grey: a click there would be
//! an invalid target. A Radar Station's Scan shows the circle it reveals (`factions/gdo/structures/radar_station.md >
//! Placeholder stats`), pink anywhere on the map, seen or not, grey off it ([`takes_point`]). Placeholder look.

use std::f32::consts::TAU;

use bevy::prelude::*;
use sc_sim::{AbilityArea, AreaAbility, Map, PlayerId, SU_PER_GU, Sim};

use crate::command_ui::cursor::CAST_COLOR;
use crate::command_ui::interface::{InterfaceState, PanelCommand};
use crate::coords::{drawn_position, view_to_world};
use crate::shapes::ColorMesh;

/// The ring's line width, su, its segments, and the opacity of the fill inside it (placeholders).
const WIDTH: f32 = 3.0;
const SEGMENTS: usize = 64;
const FILL_ALPHA: f32 = 0.12;
/// The ring's colour over a point the player doesn't see now: the Inactive pointer's grey, darker.
const OUT_OF_SIGHT_COLOR: Color = Color::srgb(0.62, 0.64, 0.68);

/// The radius of the circle a cast of `ability` reaches, su: its "Area" (`sc_sim::AbilityDef::radius`, grid units).
pub fn radius(ability: AreaAbility) -> f32 {
    ability.def().radius * SU_PER_GU
}

/// Whether a click at the ground point `at` casts `ability` for `player`, as the gate judges its point
/// (`crate::command_ui::resolution::target_resolution`): a Shrine's cast a point the player sees now
/// (`Sim::sees_point`), a Scan or a Suppress (a direction only) any point on the map.
pub fn takes_point(sim: &Sim, player: PlayerId, ability: AreaAbility, at: Vec2) -> bool {
    match ability.def().area {
        AbilityArea::AnyPoint | AbilityArea::Toward { .. } => sim.map().contains_point(at),
        _ => sim.sees_point(player, at),
    }
}

/// The ability whose point `interface` awaits: a Shrine's Q or W (`PanelCommand::Cast`), a Radar Station's
/// Q; none for anything else.
pub fn awaited(interface: InterfaceState) -> Option<AreaAbility> {
    match interface.pending()? {
        PanelCommand::Cast(ability) => Some(ability),
        _ => None,
    }
}

/// The edge directions of the wedge of a direction cast of arc `arc` from `from` toward the pointer at `to`, radians
/// (`sc_sim::math`: 0 east): centred on the direction to `to`. A pointer on `from` itself gives the wedge along east.
pub fn wedge_edges(from: Vec2, to: Vec2, arc: f32) -> (f32, f32) {
    let centre = (to - from).try_normalize().map_or(0.0, |d| d.to_angle());
    (centre - arc / 2.0, centre + arc / 2.0)
}

/// Draws the wedge of a direction cast of `ability` from the caster at `from` toward the pointer at `to`, at `z`: a
/// faint fill and its edges, in the Cast pink while a click there casts it (`valid`), else grey. **Placeholder (not in
/// the design: the look of the wedge while awaiting)**.
pub(super) fn draw_wedge(
    mesh: &mut ColorMesh,
    map: &Map,
    ability: AreaAbility,
    from: Vec2,
    to: Vec2,
    valid: bool,
    z: f32,
) {
    let AbilityArea::Toward { arc } = ability.def().area else {
        return;
    };
    let color = if valid { CAST_COLOR } else { OUT_OF_SIGHT_COLOR };
    let r = radius(ability);
    let (a, b) = wedge_edges(from, to, arc);
    let steps = 16;
    let point = |angle: f32| view_to_world(drawn_position(map, from + Vec2::from_angle(angle) * r));
    let angle = |i: usize| a + (b - a) * i as f32 / steps as f32;
    let centre = view_to_world(drawn_position(map, from));
    let fill = color.with_alpha(FILL_ALPHA);
    for i in 0..steps {
        mesh.triangle(
            [centre, point(angle(i)), point(angle(i + 1))].map(|p| p.extend(z)),
            fill,
        );
    }
    for i in 0..steps {
        mesh.segment(point(angle(i)), point(angle(i + 1)), WIDTH, z, color);
    }
    for side in [a, b] {
        mesh.segment(centre, point(side), WIDTH, z, color);
    }
}

/// Draws the circle of a cast of `ability` around the ground point `at` (module docs), at `z`: a faint fill and a
/// ring, each point of it drawn at the terrain's height there; in the Cast pink while a click there casts it
/// (`valid`, [`takes_point`]), else grey.
pub(super) fn draw(mesh: &mut ColorMesh, map: &Map, ability: AreaAbility, at: Vec2, valid: bool, z: f32) {
    let color = if valid { CAST_COLOR } else { OUT_OF_SIGHT_COLOR };
    let r = radius(ability);
    let edge = |i: usize| {
        let a = i as f32 * TAU / SEGMENTS as f32;
        view_to_world(drawn_position(map, at + Vec2::new(a.cos(), a.sin()) * r))
    };
    let center = view_to_world(drawn_position(map, at)).extend(z);
    let fill = color.with_alpha(FILL_ALPHA);
    for i in 0..SEGMENTS {
        mesh.triangle([center, edge(i).extend(z), edge(i + 1).extend(z)], fill);
    }
    for i in 0..SEGMENTS {
        mesh.segment(edge(i), edge(i + 1), WIDTH, z, color);
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, PI};

    use super::*;

    /// The wedge is centred on the direction to the pointer, for a pointer ahead and one behind, 90° wide.
    #[test]
    fn wedge_centres_on_the_pointer() {
        let from = Vec2::new(100.0, 100.0);
        let (a, b) = wedge_edges(from, from + Vec2::new(50.0, 0.0), FRAC_PI_2);
        assert!((a + FRAC_PI_2 / 2.0).abs() < 1e-5 && (b - FRAC_PI_2 / 2.0).abs() < 1e-5);
        let (a, b) = wedge_edges(from, from - Vec2::new(50.0, 0.0), FRAC_PI_2);
        assert!(((a + b) / 2.0 - PI).abs() < 1e-5 && (b - a - FRAC_PI_2).abs() < 1e-5);
    }

    /// The Suppress's radius is its 5 grid units.
    #[test]
    fn wedge_reaches_the_ability_radius() {
        assert_eq!(
            radius(AreaAbility::Suppress),
            AreaAbility::Suppress.def().radius * SU_PER_GU
        );
    }
}
