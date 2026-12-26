//! The visuals' systems: making and removing them as the sim's objects come and go ([`sync_object_visuals`]), and
//! placing them every frame ([`place_object_visuals`], [`place_riot_shields`]).

use bevy::prelude::*;

use super::{
    FacingTick, FlightShadow, LoadMarker, Look, MeshKey, ObjectVisual, ObjectVisualAssets, ObjectVisuals,
    RiotShieldVisual, SiteProgress, TurretBarrel, body_height, body_turns, drawn_kind, flies, flight, has_tick,
    key_color, load, object_transform, parachute, site, structures, turret, units, visual_mesh,
};
use crate::coords::{facing_to_rotation, lerp_facing};
use crate::kinds::object_label;
use crate::shapes::vertex_color_material;
use crate::sim_driver::{LocalPlayer, RenderAlpha, SimRes};
use crate::sprites::{SpriteDraw, SpritedVisual};
use crate::tuning::ClientTuning;

/// Spawns a visual for every object without one and despawns visuals whose object is gone, or is drawn otherwise
/// now ([`MeshKey`]: its kind, owner, size or tint changed), which then get a new one, children included (tag, tick,
/// Riot Shield, load marker, a finished turret's barrel; a pop-up turret's as it leaves the ground or is down again;
/// an air unit's shadow, [`flight`]). A replaced sim (new generation) starts from scratch, because its ids may
/// repeat the old ones. The local player's illusions are drawn as such for it alone ([`MeshKey::illusion`]), so
/// a change of the local player (the debug player switch, F2) makes them anew.
#[expect(clippy::too_many_arguments, reason = "a system's parameters")]
pub(super) fn sync_object_visuals(
    mut commands: Commands,
    sim: Res<SimRes>,
    player: Res<LocalPlayer>,
    tuning: Res<ClientTuning>,
    mut visuals: ResMut<ObjectVisuals>,
    mut assets: ResMut<ObjectVisualAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut sprite_draw: SpriteDraw,
) {
    if !sim.is_changed() && !player.is_changed() {
        return;
    }
    let viewer = player.0;
    let look = &tuning.look;
    let ObjectVisuals {
        by_id,
        made,
        generation,
    } = &mut *visuals;
    if *generation != Some(sim.generation()) {
        for entity in std::mem::take(by_id).into_values() {
            commands.entity(entity).despawn();
        }
        made.clear();
        *generation = Some(sim.generation());
    }
    by_id.retain(|id, entity| {
        let current = sim
            .object(*id)
            .is_some_and(|o| made.get(id) == Some(&MeshKey::of_object(o, viewer)));
        if !current {
            commands.entity(*entity).despawn();
            made.remove(id);
        }
        current
    });
    let assets = &mut *assets;
    let material = assets
        .material
        .get_or_insert_with(|| materials.add(vertex_color_material()))
        .clone();
    let blended = assets
        .underground
        .get_or_insert_with(|| materials.add(structures::underground_material(1.0)))
        .clone();
    for object in sim.objects() {
        if by_id.contains_key(&object.id) {
            continue;
        }
        let key = MeshKey::of_object(object, viewer);
        let drawn = key.kind;
        let mesh = assets
            .meshes
            .entry(key)
            .or_insert_with(|| meshes.add(visual_mesh(key)))
            .clone();
        let height = body_height(sim.map(), object, object.pos, look);
        // A ground unit whose kind has sprites, above ground, is drawn by them, its visual unturned
        // (`crate::sprites`); any other object by its placeholder shape. `Some(whether it has a turret part)`.
        let sprited = (key.size.is_none() && !key.underground() && drawn.def().unit.is_some() && !flies(drawn))
            .then(|| sprite_draw.of(drawn).map(|s| s.has_turret()))
            .flatten();
        let facing = if body_turns(drawn) && sprited.is_none() {
            object.facing
        } else {
            0.0
        };
        let body = if key.underground() { &blended } else { &material };
        let transform = object_transform(drawn, object.pos, height, facing);
        let name = Name::new(format!("{:?} #{}", drawn, object.id.0));
        let entity = match sprited {
            Some(_) => {
                let root = commands
                    .spawn((name, ObjectVisual(object.id), transform, Visibility::default()))
                    .id();
                let parts = sprite_draw.spawn_parts(
                    &mut commands,
                    &mut meshes,
                    root,
                    drawn,
                    object,
                    key_color(key),
                    look.sprite_shadow_alpha,
                    sim.tick(),
                );
                commands.entity(root).insert(parts);
                root
            }
            None => commands
                .spawn((
                    name,
                    ObjectVisual(object.id),
                    Mesh2d(mesh),
                    MeshMaterial2d(body.clone()),
                    transform,
                ))
                .id(),
        };
        let sprited_turret = sprited == Some(true);
        if let Some(size) = key.size {
            let label = object_label(drawn, object.tunnel.clone());
            commands.spawn((structures::tag(object.id, label, size, 1.0), ChildOf(entity)));
            if key.site {
                let fill = assets
                    .site_fill
                    .get_or_insert_with(|| meshes.add(site::fill_mesh()))
                    .clone();
                commands.spawn((
                    Name::new("Site progress"),
                    SiteProgress::new(object.id, size),
                    Mesh2d(fill),
                    MeshMaterial2d(material.clone()),
                    site::fill_transform(size, 0.0),
                    ChildOf(entity),
                ));
            }
        }
        if units::tagged(drawn) {
            commands.spawn((units::tag(object.id, drawn, key.burrowed), ChildOf(entity)));
        }
        if parachute::drops(drawn) {
            let canopy = assets
                .parachute
                .get_or_insert_with(|| meshes.add(parachute::mesh()))
                .clone();
            commands.spawn((
                Name::new("Parachute"),
                parachute::Parachute(object.id),
                Mesh2d(canopy),
                MeshMaterial2d(material.clone()),
                Visibility::Hidden,
                ChildOf(entity),
            ));
        }
        if flies(drawn) {
            let shadow = assets
                .shadows
                .entry(drawn)
                .or_insert_with(|| meshes.add(flight::shadow_mesh(drawn)))
                .clone();
            commands.spawn((
                Name::new("Flight shadow"),
                FlightShadow(object.id),
                Mesh2d(shadow),
                MeshMaterial2d(blended.clone()),
                flight::shadow_transform(
                    facing_to_rotation(facing),
                    flight::object_lift(object, object.pos, look),
                ),
                ChildOf(entity),
            ));
        }
        // A unit's turret too, turned to its own facing on its body's (`turret::TurretTrack`).
        let unit_turret = (sc_sim::combat::turret_facing(object)).filter(|_| turret::on_unit(drawn));
        if ((Look::of(drawn) == Look::Turret && !key.site && !key.lowered) || unit_turret.is_some()) && !sprited_turret
        {
            let barrel = assets
                .barrel
                .get_or_insert_with(|| meshes.add(turret::barrel_mesh()))
                .clone();
            let turn = unit_turret.map_or(object.facing, |aim| aim - facing);
            let mut barrel = commands.spawn((
                Name::new("Turret barrel"),
                TurretBarrel(object.id),
                Mesh2d(barrel),
                MeshMaterial2d(material.clone()),
                Transform::from_rotation(facing_to_rotation(turn)),
                ChildOf(entity),
            ));
            if let Some(aim) = unit_turret {
                barrel.insert(turret::TurretTrack::new(sim.tick(), aim));
            }
        }
        if has_tick(drawn) && sprited.is_none() {
            let tick = assets
                .ticks
                .entry(drawn)
                .or_insert_with(|| meshes.add(units::tick_mesh(drawn)))
                .clone();
            commands.spawn((
                Name::new("Facing tick"),
                FacingTick(object.id),
                Mesh2d(tick),
                MeshMaterial2d(material.clone()),
                Transform::from_rotation(facing_to_rotation(object.facing)),
                ChildOf(entity),
            ));
        }
        if object.riot_shield().is_some() {
            let shield = assets
                .shields
                .entry(drawn)
                .or_insert_with(|| meshes.add(units::riot_shield_mesh(drawn)))
                .clone();
            commands.spawn((
                Name::new("Riot Shield"),
                RiotShieldVisual(object.id),
                Mesh2d(shield),
                MeshMaterial2d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
                ChildOf(entity),
            ));
        }
        for resource in load::carried(drawn) {
            let marker = assets
                .loads
                .entry((drawn, resource))
                .or_insert_with(|| meshes.add(load::mesh(drawn, resource)))
                .clone();
            commands.spawn((
                Name::new("Load marker"),
                LoadMarker(object.id, resource),
                Mesh2d(marker),
                MeshMaterial2d(material.clone()),
                Transform::from_xyz(0.0, 0.0, 0.004),
                Visibility::Hidden,
                ChildOf(entity),
            ));
        }
        by_id.insert(object.id, entity);
        made.insert(object.id, key);
    }
}

/// `docs/architecture/client-architecture-visuals.md > Client architecture > Visuals > Interpolation`.
pub(super) fn place_object_visuals(
    sim: Res<SimRes>,
    alpha: Res<RenderAlpha>,
    tuning: Res<ClientTuning>,
    mut visuals: Query<(&ObjectVisual, &mut Transform, Has<SpritedVisual>), Without<FacingTick>>,
    mut ticks: Query<(&FacingTick, &mut Transform), Without<ObjectVisual>>,
) {
    for (visual, mut transform, sprited) in &mut visuals {
        let Some(object) = sim.object(visual.0) else {
            continue;
        };
        let drawn = drawn_kind(object);
        let pos = object.prev_pos.lerp(object.pos, alpha.0);
        let facing = lerp_facing(object.prev_facing, object.facing, alpha.0);
        let height = body_height(sim.map(), object, pos, &tuning.look);
        // A sprite shows its facing in its cells (`crate::sprites`): its visual stays unturned.
        let facing = if body_turns(drawn) && !sprited { facing } else { 0.0 };
        let drawn_at = object_transform(drawn, pos, height, facing).with_scale(Vec3::splat(unfold_scale(object)));
        transform.set_if_neq(drawn_at);
    }
    for (tick, mut transform) in &mut ticks {
        let Some(object) = sim.object(tick.0) else {
            continue;
        };
        let facing = lerp_facing(object.prev_facing, object.facing, alpha.0);
        transform.set_if_neq(Transform::from_rotation(facing_to_rotation(facing)));
    }
}

/// The size a body is drawn at: whole, but for a unit that unfolds after its rise out of an air exit door
/// (`sc_sim::Mover::unfold`, `factions/syndicate/units/prism.md > Launch`), which grows from
/// [`UNFOLD_FROM`] of its size to all of it as the unfold is done. **Placeholder (not in the design: the art
/// direction)**: a
/// scaling stands for the unfolding.
fn unfold_scale(object: &sc_sim::Object) -> f32 {
    let Some(unfold) = object.mover.as_ref().and_then(|mover| mover.unfold) else {
        return 1.0;
    };
    let total = (unfold.total.max(1) as f32) * sc_sim::economy::RATIO_ONE as f32;
    UNFOLD_FROM + (1.0 - UNFOLD_FROM) * (unfold.elapsed as f32 / total).clamp(0.0, 1.0)
}

/// How much of its size an unfolding unit starts at. Placeholder (not in the design).
const UNFOLD_FROM: f32 = 0.5;

/// Shows each Riot Shield that isn't down, sized by how far up it is (from 60% of its size, close to the body, to all
/// of it: `sc_sim::ShieldMode::progress`, from the unit's type and the toggle's state), so that only a shield all the
/// way up, the one that protects, is drawn whole; turned with its unit's facing when the body doesn't turn. A raise
/// that waits for its unit's shot (`sc_sim::ShieldMode::Deferred`: the unit is a Peacekeeper (Shielded) from the
/// press) is a shield still down, and shows nothing. Never `Visible`: a shown shield inherits its unit's visibility.
pub(super) fn place_riot_shields(
    sim: Res<SimRes>,
    alpha: Res<RenderAlpha>,
    mut shields: Query<(&RiotShieldVisual, &mut Transform, &mut Visibility)>,
) {
    for (shield, mut transform, mut visibility) in &mut shields {
        let Some(object) = sim.object(shield.0) else {
            continue;
        };
        let (Some(mode), Some(def)) = (sc_sim::riot_shield::mode(object), sc_sim::toggle::def_of(object)) else {
            continue;
        };
        let shown = !matches!(mode, sc_sim::ShieldMode::Lowered | sc_sim::ShieldMode::Deferred);
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let scale = 0.6 + 0.4 * mode.progress(def.ticks);
        let rotation = if body_turns(drawn_kind(object)) {
            Quat::IDENTITY
        } else {
            facing_to_rotation(lerp_facing(object.prev_facing, object.facing, alpha.0))
        };
        transform.set_if_neq(Transform::from_rotation(rotation).with_scale(Vec3::new(scale, scale, 1.0)));
    }
}
