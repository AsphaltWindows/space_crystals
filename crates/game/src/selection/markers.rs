//! What the selection looks like on the map (`docs/architecture/client-architecture-visuals.md > Client
//! architecture > Visuals`): a marker under each object the local player has selected, and the box while
//! a selection box is dragged (`systems/controls/selection.md > BoxSelection`).
//!
//! Placeholders until the art, the design gives none: a ring around a unit's silhouette (a diamond around a turned
//! square's, turned with its facing) and a frame inside a tile-based object's footprint, coloured by the object's
//! relation to the local player (own green, ally blue, enemy red, neutral yellow). Rings are drawn in the unit-decal
//! layer, under the units and over the structures they may stand on (`crate::object_render::draw_layer`); a frame,
//! which the object's visual would cover there, just in front of its object. The ActiveGroup's rings are solid and
//! thick, the other groups' dashed and thin (frames: thick and thin). Meshes are made once per shape, relation and
//! activity; a marker whose object changed its shape (`SimEvent::KindChanged`: a Beacon warping in a bigger building)
//! gets the mesh of its new one. A selected record (a GDO player's remembered SupplyDeliveryStation) is marked where it
//! is shown.

use std::collections::BTreeMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use sc_sim::{ObjectId, ObjectKind, SU_PER_GU};

use super::ControlStates;
use super::pick::{Relation, Selectable};
use crate::coords::{DrawLayer, facing_to_rotation, lerp_facing, view_to_world};
use crate::fog::LocalSight;
use crate::input::ActionState;
use crate::shapes::{ColorMesh, vertex_color_material};
use crate::sim_driver::{LocalPlayer, RenderAlpha};
use crate::tuning::ClientTuning;
use crate::{ClientMode, ClientSystems};

/// Marker colours by relation (placeholders).
const OWN_COLOR: Color = Color::srgb(0.30, 0.95, 0.40);
const ALLY_COLOR: Color = Color::srgb(0.35, 0.75, 1.00);
const ENEMY_COLOR: Color = Color::srgb(1.00, 0.28, 0.22);
const NEUTRAL_COLOR: Color = Color::srgb(1.00, 0.85, 0.30);
/// Line widths of the ActiveGroup's markers and of the other groups'.
const ACTIVE_WIDTH_SU: f32 = 3.0;
const INACTIVE_WIDTH_SU: f32 = 2.0;
/// A unit's ring lies this far outside its silhouette's corners; a frame this far inside a footprint.
const RING_GAP_SU: f32 = 4.0;
const FRAME_INSET_SU: f32 = 4.0;
/// A frame's z over its object's: half a space unit of ground y (`coords::depth_offset`), so it draws over the
/// object and under the objects south of it.
const FRAME_Z: f32 = 0.0005;
/// Segments of a ring; a dashed ring draws every other one.
const RING_SEGMENTS: usize = 28;
/// The pieces of each side of a diamond marker: the inactive one is dashed, every other piece drawn.
const DIAMOND_PIECES: usize = 4;
/// The box being dragged: its colour and line width (placeholders).
const DRAG_BOX_COLOR: Color = Color::srgb(0.45, 1.0, 0.55);
const DRAG_BOX_WIDTH_SU: f32 = 2.0;

/// The colour of markers for objects of this relation.
pub fn relation_color(relation: Relation) -> Color {
    match relation {
        Relation::Own => OWN_COLOR,
        Relation::Ally => ALLY_COLOR,
        Relation::Enemy => ENEMY_COLOR,
        Relation::Neutral => NEUTRAL_COLOR,
    }
}

/// The marker under a selected object.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct SelectionMarker {
    pub id: ObjectId,
    pub relation: Relation,
    /// The object belongs to the ActiveGroup.
    pub active: bool,
}

/// One edge of the box being dragged: top, bottom, left, right.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct DragBoxEdge(pub u8);

/// The marker entity of each object the local player has selected.
#[derive(Resource, Default, Debug)]
pub struct SelectionMarkers {
    pub by_id: BTreeMap<ObjectId, Entity>,
}

/// A marker's outline: a ring for a unit, a diamond for a unit whose Silhouette is a turned square
/// (`sc_sim::ObjectDef::corner_first`), turned with its facing, a frame for a tile-based object of a `w` × `h`
/// footprint. A component of the marker too: the shape its mesh has.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum MarkerShape {
    Ring(ObjectKind),
    Diamond(ObjectKind),
    Frame { w: u32, h: u32 },
}

/// Mesh and material handles, made once and shared.
#[derive(Resource, Default)]
struct MarkerAssets {
    material: Option<Handle<ColorMaterial>>,
    meshes: BTreeMap<(MarkerShape, Relation, bool), Handle<Mesh>>,
}

pub struct SelectionMarkersPlugin;

impl Plugin for SelectionMarkersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MarkerAssets>()
            .init_resource::<SelectionMarkers>()
            .add_systems(Startup, spawn_drag_box)
            .add_systems(Update, (sync_markers, draw_drag_box).in_set(ClientSystems::Present));
    }
}

/// What the markers show: the local player's selection in a game mode (none in the editor), drawn where the frame
/// draws the objects, or the records shown in their place.
#[derive(SystemParam)]
struct Shown<'w> {
    mode: Res<'w, ClientMode>,
    sight: LocalSight<'w>,
    alpha: Res<'w, RenderAlpha>,
    tuning: Res<'w, ClientTuning>,
    player: Res<'w, LocalPlayer>,
    states: Res<'w, ControlStates>,
}

impl Shown<'_> {
    /// Each selected object as it is drawn, its marker's shape, whether it is in the ActiveGroup, and its facing as
    /// drawn (0 for a record).
    fn markers(&self) -> Vec<(Selectable, MarkerShape, bool, f32)> {
        if !self.mode.is_game() {
            return Vec::new();
        }
        let (sim, sight) = (self.sight.sim(), self.sight.get());
        let selection = self.states.selection(self.player.0);
        selection
            .ids()
            .filter_map(|id| {
                let (shown, placement, facing) = match sim.object(id).filter(|o| sight.sees(o)) {
                    Some(object) => {
                        let pos = object.prev_pos.lerp(object.pos, self.alpha.0);
                        let shown = Selectable::of(object, self.player.0, sim.map(), pos, &self.tuning.look);
                        let facing = lerp_facing(object.prev_facing, object.facing, self.alpha.0);
                        (shown, object.placement, facing)
                    }
                    None => {
                        let record = sight.remembered_record(id)?;
                        let shown = Selectable::remembered(record, self.player.0, sim.map());
                        (shown, Some(record.placement), 0.0)
                    }
                };
                let shape = match placement {
                    Some(p) => MarkerShape::Frame { w: p.w, h: p.h },
                    None if shown.kind.def().corner_first() => MarkerShape::Diamond(shown.kind),
                    None => MarkerShape::Ring(shown.kind),
                };
                Some((shown, shape, selection.in_active_group(id), facing))
            })
            .collect()
    }
}

/// The meshes and the material the markers are made of.
#[derive(SystemParam)]
struct MarkerMeshes<'w> {
    assets: ResMut<'w, MarkerAssets>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<ColorMaterial>>,
}

impl MarkerMeshes<'_> {
    fn material(&mut self) -> Handle<ColorMaterial> {
        let materials = &mut self.materials;
        self.assets
            .material
            .get_or_insert_with(|| materials.add(vertex_color_material()))
            .clone()
    }

    fn mesh(&mut self, shape: MarkerShape, relation: Relation, active: bool) -> Handle<Mesh> {
        let meshes = &mut self.meshes;
        self.assets
            .meshes
            .entry((shape, relation, active))
            .or_insert_with(|| meshes.add(marker_mesh(shape, relation, active)))
            .clone()
    }
}

/// Spawns, restyles, places and despawns the markers so that they follow the local player's selection.
fn sync_markers(
    mut commands: Commands,
    shown: Shown,
    mut meshes: MarkerMeshes,
    mut index: ResMut<SelectionMarkers>,
    mut markers: Query<(&mut SelectionMarker, &mut MarkerShape, &mut Mesh2d, &mut Transform)>,
) {
    let wanted = shown.markers();
    let keep: BTreeMap<ObjectId, ()> = wanted.iter().map(|(s, ..)| (s.id, ())).collect();
    index.by_id.retain(|id, entity| {
        let kept = keep.contains_key(id);
        if !kept {
            commands.entity(*entity).despawn();
        }
        kept
    });
    for (object, shape, active, facing) in wanted {
        let marker = SelectionMarker {
            id: object.id,
            relation: object.relation,
            active,
        };
        let z = match shape {
            // Inside the footprint, which the object's visual covers: just in front of the object.
            MarkerShape::Frame { .. } => DrawLayer::GroundObjects.z_at(object.depth) + FRAME_Z,
            MarkerShape::Ring(_) | MarkerShape::Diamond(_) => DrawLayer::UnitDecals.z_at(object.depth),
        };
        let mut transform = Transform::from_translation(view_to_world(object.drawn).extend(z));
        if let MarkerShape::Diamond(_) = shape {
            transform.rotation = facing_to_rotation(facing);
        }
        match index.by_id.get(&object.id).and_then(|&e| markers.get_mut(e).ok()) {
            Some((mut current, mut current_shape, mut mesh, mut placed)) => {
                if *current != marker || *current_shape != shape {
                    *current = marker;
                    *current_shape = shape;
                    mesh.0 = meshes.mesh(shape, object.relation, active);
                }
                placed.set_if_neq(transform);
            }
            None => {
                let entity = commands
                    .spawn((
                        Name::new(format!("Selection marker #{}", object.id.0)),
                        marker,
                        shape,
                        Mesh2d(meshes.mesh(shape, object.relation, active)),
                        MeshMaterial2d(meshes.material()),
                        transform,
                    ))
                    .id();
                index.by_id.insert(object.id, entity);
            }
        }
    }
}

/// A marker's mesh, centered on the object's drawn anchor (Bevy's +y up).
fn marker_mesh(shape: MarkerShape, relation: Relation, active: bool) -> Mesh {
    let color = relation_color(relation);
    let width = if active { ACTIVE_WIDTH_SU } else { INACTIVE_WIDTH_SU };
    let mut mesh = ColorMesh::triangles();
    match shape {
        MarkerShape::Ring(kind) => {
            let half = kind.def().half_extents().unwrap_or(Vec2::splat(12.0));
            // Around the silhouette's corners, so a square one stays inside too.
            let outer = half.length() + RING_GAP_SU + ACTIVE_WIDTH_SU;
            let inner = outer - width;
            let at = |i: usize, r: f32| {
                let a = i as f32 * std::f32::consts::TAU / RING_SEGMENTS as f32;
                Vec2::new(r * a.cos(), r * a.sin()).extend(0.0)
            };
            let step = if active { 1 } else { 2 };
            for i in (0..RING_SEGMENTS).step_by(step) {
                mesh.quad([at(i, inner), at(i, outer), at(i + 1, outer), at(i + 1, inner)], color);
            }
        }
        MarkerShape::Diamond(kind) => {
            // As far outside the diamond's sides as a ring is outside a unit's corners; a corner leads, along +x.
            let corner = kind.def().half_extents().unwrap_or(Vec2::splat(12.0)).x;
            let outer = corner + (RING_GAP_SU + ACTIVE_WIDTH_SU) * std::f32::consts::SQRT_2;
            let inner = outer - width * std::f32::consts::SQRT_2;
            let at = |i: usize, r: f32| {
                let (side, along) = (i / DIAMOND_PIECES, (i % DIAMOND_PIECES) as f32 / DIAMOND_PIECES as f32);
                let corner = |k: usize| Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_2) * r;
                corner(side).lerp(corner(side + 1), along).extend(0.0)
            };
            let step = if active { 1 } else { 2 };
            for i in (0..4 * DIAMOND_PIECES).step_by(step) {
                mesh.quad([at(i, inner), at(i, outer), at(i + 1, outer), at(i + 1, inner)], color);
            }
        }
        MarkerShape::Frame { w, h } => {
            let half = Vec2::new(w as f32, h as f32) * SU_PER_GU / 2.0 - Vec2::splat(FRAME_INSET_SU);
            let inner = half - Vec2::splat(width);
            mesh.rect(Vec2::new(-half.x, inner.y), half, 0.0, color);
            mesh.rect(-half, Vec2::new(half.x, -inner.y), 0.0, color);
            mesh.rect(Vec2::new(-half.x, -inner.y), Vec2::new(-inner.x, inner.y), 0.0, color);
            mesh.rect(Vec2::new(inner.x, -inner.y), Vec2::new(half.x, inner.y), 0.0, color);
        }
    }
    mesh.into_mesh()
}

/// The four edges of the drag box: one unit square, stretched by each edge's transform.
fn spawn_drag_box(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mut square = ColorMesh::triangles();
    square.rect(Vec2::splat(-0.5), Vec2::splat(0.5), 0.0, DRAG_BOX_COLOR);
    let mesh = meshes.add(square.into_mesh());
    let material = materials.add(vertex_color_material());
    for edge in 0..4 {
        commands.spawn((
            Name::new("Drag box edge"),
            DragBoxEdge(edge),
            Mesh2d(mesh.clone()),
            MeshMaterial2d(material.clone()),
            Transform::IDENTITY,
            Visibility::Hidden,
        ));
    }
}

/// `> BoxSelection`: shows the box (`Pointer::drag_box`, view space) while it is dragged, in the overlay layer.
fn draw_drag_box(
    actions: Res<ActionState>,
    mode: Res<ClientMode>,
    states: Res<ControlStates>,
    player: Res<LocalPlayer>,
    mut edges: Query<(&DragBoxEdge, &mut Transform, &mut Visibility)>,
) {
    // A box selects nothing while a target is awaited or a building placed (`super::systems::select_on_map`): none is
    // drawn then.
    let targeting = states.of(player.0).interface.takes_map_clicks();
    let dragged = actions.pointer().drag_box.filter(|_| mode.is_game() && !targeting);
    for (edge, mut transform, mut visibility) in &mut edges {
        let Some(rect) = dragged else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let (center, size) = edge_of(rect, edge.0);
        let z = DrawLayer::Overlays.base_z();
        transform.set_if_neq(Transform::from_translation(view_to_world(center).extend(z)).with_scale(size.extend(1.0)));
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// The center (view space) and size of edge `edge` (top, bottom, left, right) of the box `rect`.
fn edge_of(rect: Rect, edge: u8) -> (Vec2, Vec2) {
    let w = DRAG_BOX_WIDTH_SU;
    let size = rect.size();
    let mid = rect.center();
    match edge {
        0 => (Vec2::new(mid.x, rect.min.y), Vec2::new(size.x + w, w)),
        1 => (Vec2::new(mid.x, rect.max.y), Vec2::new(size.x + w, w)),
        2 => (Vec2::new(rect.min.x, mid.y), Vec2::new(w, size.y + w)),
        _ => (Vec2::new(rect.max.x, mid.y), Vec2::new(w, size.y + w)),
    }
}
