//! The effects' mesh: one vertex-coloured, alpha-blended mesh in the overlays layer, rebuilt every frame while
//! anything shows, with the death markers at the back, then the casts and the blasts on the ground, the tracers, the
//! projectiles in the air, the shimmers of the units in a Transport's delay, the HP bars, the buffs' marks and the Target Locks' reticles (placeholders until the art
//! direction).

use bevy::prelude::*;
use sc_sim::Map;

use super::anchors::{anchor_marks, anchor_shape};
use super::beams::{Beam, beams, relay_beams, style_of};
use super::blasts::blast_shape;
use super::bomb_marks::{bomb_mark_shape, bomb_marks};
use super::buffs::{blight_marks, blight_shape, buff_marks, mark_shape};
use super::burrowing::{reserved_spots, spot_shape};
use super::casts::cast_shape;
use super::disables::{disabled_marks, disabled_shape, tether_shape, tethers};
use super::locks::{lock_marks, lock_shape};
use super::projectiles::{homing_missiles, missile_shape, projectile_shape};
use super::shimmers::{shimmer_shape, shimmers};
use super::stasis_looks::{field_ring_shape, field_rings, shell_shape, stasis_shells};
use super::{
    Aboard, CombatEffects, CombatEffectsMesh, DeathMarker, HpBar, ShotStyle, Tracer, age, hp_bars, shot_spans,
    shows_blast, shows_cast, shows_death, shows_flight,
};
use crate::coords::{DrawLayer, drawn_at_height, view_to_world};
use crate::fog::LocalSight;
use crate::object_render::player_color;
use crate::selection::ControlStates;
use crate::shapes::{ColorMesh, darken, lighten};
use crate::sim_driver::{RenderAlpha, SimRes};
use crate::sprites::Muzzles;
use crate::tuning::ClientTuning;

/// A shot leaves a unit this far up the screen from its ground point, su, as from its body rather than its feet; so
/// does a projectile (`super::projectiles`).
pub(super) const MUZZLE_LIFT: f32 = 8.0;
/// A shield bar's fill (placeholder colour, until the art direction).
pub(super) const SHIELD_FILL: Color = Color::srgb(0.35, 0.72, 1.0);
/// An energy bar's fill: Placeholder (not in the design: the art direction), a violet, apart from the HP
/// bar's green, yellow and red and the shield bar's blue.
const ENERGY_FILL: Color = Color::srgb(0.72, 0.45, 1.0);
/// An ammo pip's fill, a round left: Placeholder (not in the design: the art direction), an amber, apart
/// from the bars' colours; a spent round's pip is its dark frame alone.
const AMMO_FILL: Color = Color::srgb(1.0, 0.68, 0.15);
/// The tank bar's fill: Placeholder (not in the design: the art direction), the sludge's olive brown
/// (`crate::patches_view`); while a toggle is on, lightened by [`TANK_ON_LIGHTEN`].
const TANK_FILL: Srgba = Srgba::rgb(0.55, 0.50, 0.16);
const TANK_ON_LIGHTEN: f32 = 0.45;
/// A carried Supply's pip's fill: Placeholder (not in the design: the art direction), a teal, apart from
/// the bars' colours and the ammo's amber.
/// The fill of a set-off mine's fuse bar. Placeholder (not in the design: the art direction).
const FUSE_FILL: Color = Color::srgb(1.0, 0.55, 0.1);
const SUPPLY_FILL: Color = Color::srgb(0.25, 0.85, 0.75);
/// The fill of a burrowing or surfacing unit's progress bar. Placeholder (not in the design: the art direction).
const BURROW_FILL: Color = Color::srgb(0.75, 0.62, 0.40);
/// A passenger pip's fill, a place taken aboard a carrier: Placeholder (not in the design: the art
/// direction), a pale ivory, apart from the bars' colours and the ammo's amber; a free place's pip is its
/// dark frame alone.
const PASSENGER_FILL: Color = Color::srgb(0.93, 0.91, 0.80);
/// The Charged mark over a Hangar carrier's passenger pip, a bright cyan strip along its top edge, a third of its
/// height: Placeholder (not in the design: the art direction).
const CHARGED_FILL: Color = Color::srgb(0.35, 0.95, 1.0);
/// Above the path overlay, in the overlays layer.
const EFFECTS_Z: f32 = 1.0;

/// The z of the mesh's entity, which the renderer sorts by (the vertices' z is relative to it).
pub(super) fn mesh_z() -> f32 {
    DrawLayer::Overlays.base_z() + EFFECTS_Z
}

/// A red laser's glow and core (placeholders).
const LASER_GLOW: Srgba = Srgba::rgb(1.0, 0.12, 0.10);
const LASER_CORE: Srgba = Srgba::rgb(1.0, 0.62, 0.58);
/// A Laser Battery's constant beam: a thin line (widths in su, alphas) under the surges' tracers.
const BEAM_GLOW_WIDTH: f32 = 3.0;
const BEAM_CORE_WIDTH: f32 = 1.0;
const BEAM_GLOW_ALPHA: f32 = 0.25;
const BEAM_CORE_ALPHA: f32 = 0.8;

pub(super) fn spawn_effects_mesh(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // A mesh without vertices makes the renderer warn: a zero-area stand-in until the first effect.
    let mut placeholder = ColorMesh::triangles();
    placeholder.rect(Vec2::ZERO, Vec2::ZERO, 0.0, Color::NONE);
    commands.spawn((
        Name::new("Combat effects"),
        CombatEffectsMesh,
        Mesh2d(meshes.add(placeholder.into_mesh())),
        // White and alpha-blended (`ColorMaterial::default`): the vertex colours fade the effects.
        MeshMaterial2d(materials.add(ColorMaterial::default())),
        Transform::from_xyz(0.0, 0.0, mesh_z()),
        Visibility::Hidden,
    ));
}

/// Rebuilds the effects mesh: death markers at the back, then casts, blasts, tracers, projectiles (the homing missiles too),
/// HP bars, the buffs' marks and the Target Locks' reticles (alpha blending draws a mesh's triangles in order), each
/// only where the local player sees it. Hidden while nothing shows. How long each lasts, the bars' sizes
/// and the air units' lift are the [`ClientTuning`]'s.
#[expect(clippy::too_many_arguments, reason = "a system's parameters")]
pub(super) fn draw_effects(
    sim: Res<SimRes>,
    alpha: Res<RenderAlpha>,
    tuning: Res<ClientTuning>,
    effects: Res<CombatEffects>,
    states: Res<ControlStates>,
    sight: LocalSight,
    muzzles: Muzzles,
    mut meshes: ResMut<Assets<Mesh>>,
    mut entity: Query<(&Mesh2d, &mut Visibility), With<CombatEffectsMesh>>,
) {
    let Ok((mesh2d, mut visibility)) = entity.single_mut() else {
        return;
    };
    let sight = sight.get();
    let (tuning, feedback) = (&*tuning, &tuning.feedback);
    let z = 0.0;
    let mut mesh = ColorMesh::triangles();
    for ring in field_rings(&sim, &sight, alpha.0) {
        field_ring_shape(&mut mesh, ring, z);
    }
    for death in effects.deaths.iter().filter(|d| shows_death(&sight, d)) {
        let fade = 1.0 - age(&sim, alpha.0, death.tick) / feedback.death_marker_ticks as f32;
        death_marker(&mut mesh, sim.map(), death, fade, z);
    }
    for cast in effects.casts.iter().filter(|c| shows_cast(&sim, &sight, c, tuning)) {
        let t = age(&sim, alpha.0, cast.tick) / feedback.cast_ticks as f32;
        cast_shape(&mut mesh, sim.map(), cast, t, z);
    }
    for blast in effects.blasts.iter().filter(|b| shows_blast(&sim, &sight, b, tuning)) {
        let t = age(&sim, alpha.0, blast.tick) / feedback.blast_ticks as f32;
        blast_shape(&mut mesh, sim.map(), blast, t, z);
    }
    let relayed = relay_beams(&sim, &sight, alpha.0, tuning);
    let shot_from = |id, tick| muzzles.of(id, tick);
    for beam in beams(&sim, &effects.held, &sight, alpha.0, tuning, style_of, shot_from)
        .into_iter()
        .chain(relayed)
    {
        for &span in &beam.spans {
            beam_line(&mut mesh, sim.map(), &beam, span, z);
        }
    }
    for tracer in &effects.tracers {
        let fade = 1.0 - age(&sim, alpha.0, tracer.tick) / feedback.tracer_ticks as f32;
        for span in shot_spans(&sim, &sight, tracer, tuning) {
            tracer_line(
                &mut mesh,
                sim.map(),
                tracer,
                ShotStyle::of(tracer.weapon),
                span,
                fade,
                z,
            );
        }
    }
    for flight in &effects.flights {
        let progress = flight.progress(&sim, alpha.0);
        if shows_flight(&sim, &sight, flight, progress) {
            projectile_shape(&mut mesh, sim.map(), flight, progress, z);
        }
    }
    for missile in homing_missiles(&sim, &sight, alpha.0, tuning, |p| effects.homing.of(p)) {
        missile_shape(&mut mesh, &missile, z);
    }
    let selection = states.selection(sight.player());
    for spot in reserved_spots(&sim, &sight) {
        spot_shape(&mut mesh, spot, z);
    }
    for shell in stasis_shells(&sim, &sight, alpha.0, tuning) {
        shell_shape(&mut mesh, shell, z);
    }
    for mark in disabled_marks(&sim, &sight, alpha.0, tuning) {
        disabled_shape(&mut mesh, mark, z);
    }
    for tether in tethers(&sim, &sight, alpha.0, tuning) {
        tether_shape(&mut mesh, tether, z);
    }
    for mark in anchor_marks(&sim, &sight, alpha.0) {
        anchor_shape(&mut mesh, mark, z);
    }
    for bar in hp_bars(&sim, &sight, alpha.0, tuning, |id| selection.contains(id)) {
        hp_bar_shape(&mut mesh, bar, tuning.look.bar_height, z);
    }
    for shimmer in shimmers(&sim, &sight, alpha.0, tuning) {
        shimmer_shape(&mut mesh, &shimmer, z);
    }
    for mark in buff_marks(&sim, &sight, alpha.0, tuning) {
        mark_shape(&mut mesh, mark, z);
    }
    for mark in blight_marks(&sim, &sight, alpha.0, tuning) {
        blight_shape(&mut mesh, mark, z);
    }
    for mark in lock_marks(&sim, &sight, alpha.0, tuning) {
        lock_shape(&mut mesh, &mark, z);
    }
    for mark in bomb_marks(&sim, &sight, &effects.flights, alpha.0) {
        bomb_mark_shape(&mut mesh, &mark, z);
    }
    if mesh.vertex_count() == 0 {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    if let Err(error) = meshes.insert(&mesh2d.0, mesh.into_mesh()) {
        error!("combat effects rebuild failed: {error}");
    }
    visibility.set_if_neq(Visibility::Inherited);
}

/// Where a shot leaves or reaches a unit standing at `ground`, in Bevy world space; one in flight, `lift`
/// levels above it (`Tracer::lift`): at `offset` from its drawn ground point, su in view axes (its sprites' muzzle,
/// `Tracer::muzzle`), else [`MUZZLE_LIFT`] up.
fn muzzle(map: &Map, ground: Vec2, lift: f32, offset: Option<Vec2>) -> Vec2 {
    let offset = offset.unwrap_or(Vec2::new(0.0, -MUZZLE_LIFT));
    view_to_world(drawn_at_height(ground, map.height_at(ground) + lift) + offset)
}

/// A bright core inside a glow, both fading out, in the shot's style ([`ShotStyle`]: the glow in the shooter's colour,
/// or a red laser): the part `span` of the line from the attacker's muzzle to the target's ([`visible_spans`]:
/// fractions of the way).
/// A [`ShotStyle::Streak`] is only the part of it that has reached [`streak_window`]; a [`ShotStyle::HeldBeam`]'s hit
/// is a flash along its beam, in the shooter's colour.
fn tracer_line(
    mesh: &mut ColorMesh,
    map: &Map,
    tracer: &Tracer,
    style: ShotStyle,
    span: (f32, f32),
    fade: f32,
    z: f32,
) {
    let fade = fade.clamp(0.0, 1.0);
    let span = if style == ShotStyle::Streak {
        let Some(span) = streak_window(span, 1.0 - fade) else {
            return;
        };
        span
    } else {
        span
    };
    let (muzzle_from, muzzle_to) = (
        muzzle(map, tracer.from, tracer.lift.0, tracer.muzzle),
        muzzle(map, tracer.to, tracer.lift.1, None),
    );
    let (from, to) = (muzzle_from.lerp(muzzle_to, span.0), muzzle_from.lerp(muzzle_to, span.1));
    let (glow, core) = match style {
        // A grenade takes effect by its blast, never as a shot, and a missile where it lands: drawn as a
        // tracer, were they one.
        ShotStyle::Tracer
        | ShotStyle::Grenade
        | ShotStyle::Missile
        | ShotStyle::Ballistic
        | ShotStyle::HeldBeam
        | ShotStyle::Streak => (
            lighten(player_color(tracer.owner).to_srgba(), 0.3),
            Srgba::rgb(1.0, 0.96, 0.7),
        ),
        ShotStyle::RedLaser => (LASER_GLOW, LASER_CORE),
    };
    mesh.segment(from, to, 5.0, z, glow.with_alpha(0.45 * fade).into());
    mesh.segment(from, to, 2.0, z, core.with_alpha(fade).into());
}

/// The part of a streak's `span` (fractions of the shot's path) that its bright segment covers `progress` of the way
/// through the shot's frames (0 to 1): a fixed fraction of the path long, running from the shooter past the target,
/// none outside `span`.
pub fn streak_window(span: (f32, f32), progress: f32) -> Option<(f32, f32)> {
    const LENGTH: f32 = 0.3;
    let head = progress.clamp(0.0, 1.0) * (1.0 + LENGTH);
    let (start, end) = ((head - LENGTH).max(span.0), head.min(span.1));
    (end > start).then_some((start, end))
}

/// The part `span` of a beam ([`Beam`]): a thin line, constant, not fading: a Laser Battery's red, or a held beam's in
/// its owner's colour.
fn beam_line(mesh: &mut ColorMesh, map: &Map, beam: &Beam, span: (f32, f32), z: f32) {
    let (glow, core) = match beam.owner {
        Some(owner) => (
            lighten(player_color(Some(owner)).to_srgba(), 0.3),
            Srgba::rgb(1.0, 0.96, 0.7),
        ),
        None => (LASER_GLOW, LASER_CORE),
    };
    let (a, b) = (
        muzzle(map, beam.from, beam.lift.0, beam.muzzle),
        muzzle(map, beam.to, beam.lift.1, None),
    );
    let (from, to) = (a.lerp(b, span.0), a.lerp(b, span.1));
    mesh.segment(from, to, BEAM_GLOW_WIDTH, z, glow.with_alpha(BEAM_GLOW_ALPHA).into());
    mesh.segment(from, to, BEAM_CORE_WIDTH, z, core.with_alpha(BEAM_CORE_ALPHA).into());
}

/// A dark scorch with a cross in the dead object's colour, fading out.
fn death_marker(mesh: &mut ColorMesh, map: &Map, death: &DeathMarker, fade: f32, z: f32) {
    let fade = fade.clamp(0.0, 1.0);
    let center = view_to_world(drawn_at_height(death.pos, map.height_at(death.pos)));
    let radius = death.kind.def().half_extents().map_or(12.0, |h| h.max_element()) + 4.0;
    let scorch: Vec<Vec2> = (0..12)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 12.0;
            center + Vec2::new(a.cos(), a.sin() * 0.7) * radius
        })
        .collect();
    mesh.polygon(&scorch, z, Color::srgba(0.06, 0.05, 0.04, 0.7 * fade));
    let color = darken(player_color(death.owner).to_srgba(), 0.8).with_alpha(fade);
    let arm = radius * 0.6;
    for diagonal in [Vec2::new(arm, arm), Vec2::new(arm, -arm)] {
        mesh.segment(center - diagonal, center + diagonal, 3.0, z, color.into());
    }
}

/// A dark frame around the bar's fill, each bar `height` su high (`LookTuning::bar_height`): green above 60%, yellow
/// above 30%, red below. The shield bar, if any, right above it, its fill in [`SHIELD_FILL`]; the energy
/// bar, if any, right under it, its fill in [`ENERGY_FILL`]; an aircraft's ammo pips under them, one square
/// a round, as high as a bar, centred under it, those of the rounds left filled in [`AMMO_FILL`] from the left;
/// a unit's tank bar under those, in [`TANK_FILL`], lighter while a toggle is on;
/// a Supply Chopper's Supplies under those, one pip a Supply up to `SUPPLY_PIPS`, filled in [`SUPPLY_FILL`];
/// a carrier's passenger pips over them all, one square a place, as the ammo pips are, those of the places
/// taken filled in [`PASSENGER_FILL`] from the left; a Hangar carrier's, each passenger's filled to its health
/// and marked in [`CHARGED_FILL`] while it is Charged ([`health_pips_shape`]).
fn hp_bar_shape(mesh: &mut ColorMesh, bar: HpBar, height: f32, z: f32) {
    let center = view_to_world(bar.center);
    if bar.pips_only {
        if let Some(ammo) = bar.ammo {
            pips_shape(mesh, center, ammo, height, AMMO_FILL, z);
        }
        return;
    }
    let size = Vec2::new(bar.width, height);
    bar_shape(mesh, center, size, bar.fraction, hp_fill(bar.fraction), z);
    let mut above = center;
    if let Some(shields) = bar.shields {
        above += Vec2::new(0.0, height + 1.0);
        bar_shape(mesh, above, size, shields, SHIELD_FILL, z);
    }
    if let Some((taken, capacity)) = bar.passengers {
        above += Vec2::new(0.0, height + 3.0);
        match bar.aboard {
            Some(aboard) => health_pips_shape(mesh, above, aboard, capacity, height, z),
            None => pips_shape(mesh, above, (taken, capacity), height, PASSENGER_FILL, z),
        }
    }
    let mut under = center;
    if let Some(energy) = bar.energy {
        under -= Vec2::new(0.0, height + 1.0);
        bar_shape(mesh, under, size, energy, ENERGY_FILL, z);
    }
    if let Some(ammo) = bar.ammo {
        under -= Vec2::new(0.0, height + 3.0);
        pips_shape(mesh, under, ammo, height, AMMO_FILL, z);
    }
    if let Some((fraction, on)) = bar.tank {
        under -= Vec2::new(0.0, height + 1.0);
        let fill = if on {
            lighten(TANK_FILL, TANK_ON_LIGHTEN)
        } else {
            TANK_FILL
        };
        bar_shape(mesh, under, size, fraction, fill.into(), z);
    }
    if let Some(fuse) = bar.fuse_left {
        under -= Vec2::new(0.0, height + 1.0);
        bar_shape(mesh, under, size, fuse, FUSE_FILL, z);
    }
    if let Some(done) = bar.burrow_done {
        under -= Vec2::new(0.0, height + 1.0);
        bar_shape(mesh, under, size, done, BURROW_FILL, z);
    }
    if let Some(carried) = bar.supplies {
        under -= Vec2::new(0.0, height + 3.0);
        let (step, shown) = (height + 3.0, carried.min(super::SUPPLY_PIPS));
        let first = under.x - step * (shown as f32 - 1.0) / 2.0;
        for pip in 0..shown {
            let at = Vec2::new(first + step * pip as f32, under.y);
            bar_shape(mesh, at, Vec2::splat(height), 1.0, SUPPLY_FILL, z);
        }
    }
}

/// A row of pips centred on `center` (Bevy world space), `of.1` of them, each a square `height` su a side in a dark
/// frame, 3 su apart, the first `of.0` filled in `fill` from the left: the ammo's, the passengers'.
fn pips_shape(mesh: &mut ColorMesh, center: Vec2, of: (u32, u32), height: f32, fill: Color, z: f32) {
    let (filled, count) = of;
    let step = height + 3.0;
    let first = center.x - step * (count as f32 - 1.0) / 2.0;
    for pip in 0..count {
        let at = Vec2::new(first + step * pip as f32, center.y);
        let full = if pip < filled { 1.0 } else { 0.0 };
        bar_shape(mesh, at, Vec2::splat(height), full, fill, z);
    }
}

/// The HP bar's fill at `fraction` of MaxHP: green, then yellow, then red.
fn hp_fill(fraction: f32) -> Color {
    match fraction {
        f if f > 0.6 => Color::srgb(0.30, 0.85, 0.30),
        f if f > 0.3 => Color::srgb(0.95, 0.80, 0.20),
        _ => Color::srgb(0.95, 0.25, 0.20),
    }
}

/// A Hangar carrier's `capacity` passenger pips centred on `center`, as [`pips_shape`] lays them out: the first ones
/// its passengers' (`aboard`), each filled from the left to its health, coloured as the HP bar at it ([`hp_fill`]), with
/// a Charged passenger's mark along its top ([`CHARGED_FILL`]).
fn health_pips_shape(mesh: &mut ColorMesh, center: Vec2, aboard: Aboard, capacity: u32, height: f32, z: f32) {
    let step = height + 3.0;
    let first = center.x - step * (capacity as f32 - 1.0) / 2.0;
    for pip in 0..capacity {
        let at = Vec2::new(first + step * pip as f32, center.y);
        let health = aboard.health().get(pip as usize).copied();
        let fill = health.map_or(PASSENGER_FILL, hp_fill);
        bar_shape(mesh, at, Vec2::splat(height), health.unwrap_or(0.0), fill, z);
        if aboard.charged().get(pip as usize).copied().unwrap_or(false) {
            let strip = Vec2::new(height, height / 3.0);
            let corner = at + Vec2::new(-height / 2.0, height / 2.0 - strip.y);
            mesh.rect(corner, corner + strip, z, CHARGED_FILL);
        }
    }
}

/// A bar centred on `center` (Bevy world space), of `size` su: a dark frame, `fraction` of it filled in `fill` from
/// the left.
fn bar_shape(mesh: &mut ColorMesh, center: Vec2, size: Vec2, fraction: f32, fill: Color, z: f32) {
    let half = size / 2.0;
    mesh.rect(
        center - half - 1.0,
        center + half + 1.0,
        z,
        Color::srgb(0.05, 0.05, 0.05),
    );
    let left = center - half;
    mesh.rect(left, left + Vec2::new(size.x * fraction, size.y), z, fill);
}

#[cfg(test)]
mod muzzle_tests {
    use sc_sim::testing::ScenarioBuilder;

    use super::*;

    /// A shot leaves its attacker at the offset its sprites' muzzle gives (`Tracer::muzzle`) from its drawn ground
    /// point, levelled up with its flight; one from an attacker without muzzles [`MUZZLE_LIFT`] up from it.
    #[test]
    fn a_shot_leaves_its_muzzle_else_the_fixed_lift() {
        let sim = sc_sim::Sim::new(&ScenarioBuilder::new(&vec![".".repeat(8); 8].join("\n")).build());
        let (map, ground) = (sim.map(), Vec2::new(200.0, 160.0));
        let drawn = drawn_at_height(ground, map.height_at(ground) + 1.0);
        let at = Vec2::new(-54.4, -28.8);
        assert_eq!(muzzle(map, ground, 1.0, Some(at)), view_to_world(drawn + at));
        let fixed = view_to_world(drawn - Vec2::new(0.0, MUZZLE_LIFT));
        assert_eq!(muzzle(map, ground, 1.0, None), fixed);
    }
}

#[cfg(test)]
mod mesh_z_tests {
    #[test]
    fn the_mesh_sorts_over_the_air_band() {
        assert!(super::mesh_z() > crate::coords::air_top_z());
    }
}
