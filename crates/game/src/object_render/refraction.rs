//! The refraction of an enemy's invisible unit (`systems/mechanics/stealth_and_detection.md > Invisible units show as a
//! refraction`): while the local player sees the tiles under an enemy's undetected invisible unit, always invisible or
//! refracting (`systems/mechanics/refract.md > Rules`; [`Sight::refracts`]), a faint wobbling blur in its shape is
//! drawn where it is, moving or still. It is a visual of its own, not the unit's (which stays hidden, [`crate::fog`]),
//! and no object: it carries no `ObjectVisual`, so nothing that picks, targets or draws on the minimap sees it. Out of
//! sight, or detected (the unit then shows as it
//! is), it is gone at once.
//!
//! Placeholder (not in the design: the art direction): a pale translucent ellipse with a fainter rim, swelling and
//! shrinking a little, in the blending material of the underground outlines.

use std::collections::BTreeMap;

use bevy::prelude::*;
use sc_sim::{ObjectId, ObjectKind};

use super::structures;
use super::{ObjectVisualAssets, body_height, drawn_kind, object_transform};
use crate::coords::lerp_facing;
use crate::fog::LocalSight;
use crate::shapes::ColorMesh;
use crate::sim_driver::{RenderAlpha, SimRes};
use crate::tuning::ClientTuning;

/// Links a refraction's entity to the invisible unit it blurs.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct Refraction(pub ObjectId);

/// The refractions drawn, by the unit they blur.
#[derive(Resource, Default, Debug)]
pub struct Refractions {
    pub by_id: BTreeMap<ObjectId, Entity>,
    /// The sim's generation they were made for: a replaced sim may reuse its ids.
    generation: Option<u32>,
}

const BASE_Z: f32 = 0.003;
const FILL_ALPHA: f32 = 0.14;
const RIM_ALPHA: f32 = 0.30;
/// How far the blur swells and shrinks, as a share of its size, and how fast (radians per second).
const WOBBLE: f32 = 0.08;
const WOBBLE_RATE: f32 = 5.0;
const TINT: Srgba = Srgba::rgb(0.85, 0.95, 1.0);

/// The mesh of the refraction of a `kind` unit: an ellipse over its body's extents with a thin rim.
pub(super) fn mesh(kind: ObjectKind) -> Mesh {
    let half = kind.def().half_extents().unwrap_or(Vec2::splat(12.0));
    let ellipse = |scale: f32| -> Vec<Vec2> {
        (0..20)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 20.0;
                Vec2::new(half.x * scale * a.cos(), half.y * scale * a.sin())
            })
            .collect()
    };
    let mut mesh = ColorMesh::triangles();
    mesh.polygon(&ellipse(1.2), BASE_Z, TINT.with_alpha(RIM_ALPHA).into());
    mesh.polygon(&ellipse(1.0), BASE_Z + 0.001, TINT.with_alpha(FILL_ALPHA).into());
    mesh.into_mesh()
}

/// Makes the refraction of every invisible unit the local player is shown one of, places it at the unit's drawn
/// position, and removes those no longer shown.
#[expect(clippy::too_many_arguments, reason = "a system's parameters")]
pub(super) fn sync_refractions(
    mut commands: Commands,
    sight: LocalSight,
    sim: Res<SimRes>,
    alpha: Res<RenderAlpha>,
    time: Res<Time>,
    tuning: Res<ClientTuning>,
    mut refractions: ResMut<Refractions>,
    mut assets: ResMut<ObjectVisualAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut placed: Query<&mut Transform, With<Refraction>>,
) {
    let seen = sight.get();
    let generation = Some(sim.generation());
    if refractions.generation != generation {
        for entity in std::mem::take(&mut refractions.by_id).into_values() {
            commands.entity(entity).despawn();
        }
        refractions.generation = generation;
    }
    let mut shown = Vec::new();
    for object in sim.objects().filter(|o| seen.refracts(o)) {
        let drawn = drawn_kind(object);
        let pos = object.prev_pos.lerp(object.pos, alpha.0);
        let height = body_height(sim.map(), object, pos, &tuning.look);
        let facing = lerp_facing(object.prev_facing, object.facing, alpha.0);
        let swell = 1.0 + WOBBLE * (time.elapsed_secs() * WOBBLE_RATE + object.id.0 as f32).sin();
        let transform = object_transform(drawn, pos, height, facing).with_scale(Vec3::new(swell, swell, 1.0));
        match refractions.by_id.get(&object.id) {
            Some(&entity) => {
                if let Ok(mut current) = placed.get_mut(entity) {
                    current.set_if_neq(transform);
                }
            }
            None => {
                let blurred = assets
                    .refractions
                    .entry(drawn)
                    .or_insert_with(|| meshes.add(mesh(drawn)))
                    .clone();
                let material = assets
                    .underground
                    .get_or_insert_with(|| materials.add(structures::underground_material(1.0)))
                    .clone();
                let entity = commands
                    .spawn((
                        Name::new(format!("Refraction #{}", object.id.0)),
                        Refraction(object.id),
                        Mesh2d(blurred),
                        MeshMaterial2d(material),
                        transform,
                    ))
                    .id();
                refractions.by_id.insert(object.id, entity);
            }
        }
        shown.push(object.id);
    }
    refractions.by_id.retain(|id, entity| {
        let keep = shown.contains(id);
        if !keep {
            commands.entity(*entity).despawn();
        }
        keep
    });
}
