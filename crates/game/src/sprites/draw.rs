//! A unit drawn by its sprites: its visual ([`SpritedVisual`]) carries no mesh of its own but a child per part and
//! one per part's shadow ([`SpritePart`]), each a quad of its current cell, never turned. The visual itself is placed
//! and turned as a placeholder's is (`crate::object_render`), so that what it carries besides its shape (tags, ticks,
//! markers) stays as it was; its parts undo its turn ([`place_sprite_parts`]).

use std::collections::{BTreeMap, HashMap};
use std::f32::consts::TAU;
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology};
use bevy::prelude::*;
use sc_sim::{Object, ObjectId, ObjectKind, TICKS_PER_SECOND, Tick};

use super::format::{
    Clock, Layer, PartFile, SpriteFile, frame_at, nearest_row, phase_of, pick, stride_frame, turret_offset,
};
use super::material::{SpriteMaterial, standing_tag};
use super::{KindSprites, Opacity, Sprites};
use crate::coords::{DrawLayer, lerp_facing, world_to_view};
use crate::map_render::{MapRenderAssets, MapView};
use crate::object_render::{ObjectVisual, ObjectVisuals, TurretTrack};
use crate::sim_driver::{RenderAlpha, SimRes};

/// How far above its hull a turret is drawn, z.
const TURRET_Z: f32 = 0.0002;

/// The sprites' meshes and materials, shared: a quad per kind, part and cell, a colour material per kind, part and
/// owner's colour, a shadow material per kind, part and opacity.
#[derive(Resource, Default)]
pub struct SpriteAssets {
    meshes: BTreeMap<(ObjectKind, usize, u32, u32), Handle<Mesh>>,
    colours: BTreeMap<(ObjectKind, usize, [u32; 3]), Handle<SpriteMaterial>>,
    shadows: BTreeMap<(ObjectKind, usize, u32), Handle<SpriteMaterial>>,
}

impl SpriteAssets {
    fn mesh(
        &mut self,
        meshes: &mut Assets<Mesh>,
        kind: ObjectKind,
        sprites: &KindSprites,
        part: usize,
        (row, column): (u32, u32),
    ) -> Handle<Mesh> {
        self.meshes
            .entry((kind, part, row, column))
            .or_insert_with(|| meshes.add(cell_mesh(&sprites.file.parts[part], sprites.su_per_px, row, column)))
            .clone()
    }
}

/// What spawning a visual's parts needs ([`SpriteDraw::spawn_parts`]).
#[derive(SystemParam)]
pub struct SpriteDraw<'w> {
    sprites: Res<'w, Sprites>,
    assets: ResMut<'w, SpriteAssets>,
    materials: ResMut<'w, Assets<SpriteMaterial>>,
    map: Option<Res<'w, MapRenderAssets>>,
}

/// On the visual of a unit drawn by its sprites: its kind, its turret's facing and its stride between ticks, and each
/// part's cell this frame, in `sprite.json`'s order.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct SpritedVisual {
    pub kind: ObjectKind,
    pub track: Option<TurretTrack>,
    pub stride: StrideTrack,
    pub cells: Vec<Cell>,
}

/// Where a unit is in its stride cycle in the last two ticks its visual saw (`sc_sim::Mover::stride`, a share of the
/// cycle; 0 for a unit that walks by no stride), for its walk's frame between them.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct StrideTrack {
    /// The tick of `to`.
    tick: Tick,
    /// The stride in the tick before `tick`.
    from: f32,
    to: f32,
}

impl StrideTrack {
    /// A unit at `stride` in tick `tick`.
    pub fn new(tick: Tick, stride: f32) -> Self {
        Self {
            tick,
            from: stride,
            to: stride,
        }
    }

    /// The unit is at `stride` in tick `tick`: the track goes on from where it was in the tick before, or starts
    /// there if the visual didn't see the tick before (the sim ran several ticks in a frame, or a replay jumped).
    pub fn observe(&mut self, tick: Tick, stride: f32) {
        if tick == self.tick {
            return;
        }
        self.from = if tick == self.tick + 1 { self.to } else { stride };
        self.to = stride;
        self.tick = tick;
    }

    /// The stride `alpha` of the way from the tick before to this one (`crate::sim_driver::RenderAlpha`), as the
    /// unit's position is drawn: always onwards, round through the cycle's end at 1, never back through the cycle.
    pub fn at(&self, alpha: f32) -> f32 {
        let onwards = (self.to - self.from).rem_euclid(1.0);
        (self.from + onwards * alpha).rem_euclid(1.0)
    }
}

/// A part's cell and its anchor's offset from the unit's, native px (x right, y down), and the drawing layer its
/// animation draws it in, if any.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Cell {
    pub row: u32,
    pub column: u32,
    pub offset: Vec2,
    pub layer: Option<Layer>,
}

/// A part of a sprite-drawn visual, or its shadow: part `part` of `sprite.json`'s, showing cell `cell` (row, column).
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct SpritePart {
    pub object: ObjectId,
    pub part: usize,
    pub role: SpriteRole,
    pub cell: (u32, u32),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SpriteRole {
    /// The part itself, in its owner's colour.
    Part,
    /// Its ground shadow, in the shadows' layer ([`DrawLayer::Shadows`]).
    Shadow,
}

impl SpriteDraw<'_> {
    /// The sprites of `kind`, if it has some.
    pub fn of(&self, kind: ObjectKind) -> Option<&KindSprites> {
        self.sprites.of(kind)
    }

    /// Spawns the parts of `object`'s visual `root`, drawn as `kind` with its owner's surfaces in `team`, and their
    /// shadows `shadow_alpha` opaque, at the sim's `tick`; returns the visual's [`SpritedVisual`].
    #[expect(clippy::too_many_arguments, reason = "what a visual's parts are made of")]
    pub fn spawn_parts(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        root: Entity,
        kind: ObjectKind,
        object: &Object,
        team: Color,
        shadow_alpha: f32,
        tick: Tick,
    ) -> SpritedVisual {
        let Self {
            sprites,
            assets,
            materials,
            map,
        } = self;
        let tiles = map.as_ref().map(|map| map.ground_tiles.clone());
        let stride = StrideTrack::new(tick, stride_of(object));
        let Some(sprites) = sprites.of(kind) else {
            return SpritedVisual {
                kind,
                track: None,
                stride,
                cells: Vec::new(),
            };
        };
        let aim = sc_sim::combat::turret_facing(object);
        let track = aim
            .filter(|_| sprites.has_turret())
            .map(|aim| TurretTrack::new(tick, aim));
        let now = seconds(tick, 1.0);
        let cells = cells(sprites, object, aim.unwrap_or(object.facing), now, 1.0, stride.at(1.0));
        let key = team.to_srgba().to_u8_array_no_alpha().map(u32::from);
        for (index, (part, cell)) in sprites.file.parts.iter().zip(&cells).enumerate() {
            let at = (cell.row, cell.column);
            let mesh = assets.mesh(meshes, kind, sprites, index, at);
            let sheets = &sprites.sheets[index];
            let colour = assets
                .colours
                .entry((kind, index, key))
                .or_insert_with(|| {
                    let colour =
                        SpriteMaterial::colour(sheets.sheet.clone(), sheets.mask.clone(), team, sprites.file.team_grey);
                    materials.add(match (&sheets.ground, sprites.file.terrain_grey) {
                        (Some(ground), Some(grey)) => {
                            colour.with_ground(ground.clone(), tiles.clone(), grey, sprites.su_per_px)
                        }
                        _ => colour,
                    })
                })
                .clone();
            let shadow = assets
                .shadows
                .entry((kind, index, shadow_alpha.to_bits()))
                .or_insert_with(|| {
                    materials.add(SpriteMaterial::shadow(
                        sheets.sheet.clone(),
                        sheets.mask.clone(),
                        shadow_alpha,
                    ))
                })
                .clone();
            for (role, material) in [(SpriteRole::Part, colour), (SpriteRole::Shadow, shadow)] {
                let mut spawned = commands.spawn((
                    Name::new(format!("Sprite {} {:?}", part.name, role)),
                    SpritePart {
                        object: object.id,
                        part: index,
                        role,
                        cell: at,
                    },
                    Mesh2d(mesh.clone()),
                    MeshMaterial2d(material),
                    Transform::default(),
                    Visibility::Inherited,
                    ChildOf(root),
                ));
                // Its height on screen, for the ground under its `Terrain` surfaces (`place_sprite_parts`).
                if role == SpriteRole::Part && sheets.ground.is_some() {
                    spawned.insert(standing_tag(0.0));
                }
            }
        }
        SpritedVisual {
            kind,
            track,
            stride,
            cells,
        }
    }
}

/// The sim's time at `tick` plus `alpha` of the next, s: the animations' clock, which a pause holds and a fast replay
/// speeds.
fn seconds(tick: Tick, alpha: f32) -> f32 {
    ((f64::from(tick) + f64::from(alpha)) / f64::from(TICKS_PER_SECOND)) as f32
}

/// Where `object` is in its stride cycle this tick (`sc_sim::Mover::stride`): 0 for a unit that walks by no stride.
fn stride_of(object: &Object) -> f32 {
    object.mover.as_ref().map_or(0.0, |mover| mover.stride)
}

/// Each part's cell for `object` this frame, its turret aiming at `aim` and its stride at `stride`: the row of the
/// facing nearest its heading (a turret's by [`turret_row`]); the column of its animation (`move` while the unit
/// moves, where the part has one, a walk on the stride's clock also while its stride is under way, whose rhythm runs
/// on through a blocked step; else `idle`), at `seconds` or, on the stride's clock, at `stride`; and a turret's
/// anchor on its hull's pivot.
fn cells(sprites: &KindSprites, object: &Object, aim: f32, seconds: f32, alpha: f32, stride: f32) -> Vec<Cell> {
    let heading = lerp_facing(object.prev_facing, object.facing, alpha);
    let moving = object.pos != object.prev_pos;
    let striding = stride_of(object) != 0.0;
    let phase = phase_of(object.id.0);
    let mut cells: Vec<Cell> = Vec::new();
    for part in &sprites.file.parts {
        let animation = part
            .animation("move")
            .filter(|walk| moving || (striding && walk.clock == Clock::Stride))
            .or_else(|| part.animation("idle"));
        let column = animation.map_or(0, |a| match a.clock {
            Clock::Time => frame_at(a, seconds, phase),
            Clock::Stride => stride_frame(a, stride),
        });
        let facings = part.facings.unwrap_or(1);
        let layer = animation.and_then(|a| a.layer);
        let cell = if part.name == "turret" {
            let hull = sprites
                .part("hull")
                .and_then(|h| cells.get(h).map(|c| (&sprites.file.parts[h], c)));
            let offset = hull.map_or(Vec2::ZERO, |(h, c)| Vec2::from(turret_offset(h, c.row, c.column)));
            let drawn = hull
                .filter(|_| limited_arc(object.kind))
                .map(|(h, c)| (heading, c.row as f32 * TAU / h.facings.unwrap_or(1).max(1) as f32));
            Cell {
                row: turret_row(aim, facings, drawn),
                column,
                offset,
                layer,
            }
        } else {
            Cell {
                row: nearest_row(heading, facings),
                column,
                offset: Vec2::ZERO,
                layer,
            }
        };
        cells.push(cell);
    }
    cells
}

/// Whether a `kind` unit's turret has a limited arc about its hull: its TurnAngle short of a full turn by more than
/// `Combat::facing_tolerance`, as the sim counts a full turn.
fn limited_arc(kind: ObjectKind) -> bool {
    let tolerance = sc_sim::rules().tuning.combat.facing_tolerance;
    kind.def()
        .unit
        .as_ref()
        .and_then(|unit| unit.turret)
        .is_some_and(|turret| turret.turn_angle + tolerance < TAU)
}

/// The row a turret aiming at `aim` draws among its `facings`. One with a limited arc, on a hull at `heading` drawn
/// at the facing `drawn` (`hull`: both radians), draws that facing plus its angle to the hull rounded to a facing,
/// so that it keeps its true angle to the drawn hull within half a facing; one that turns all the way round (`hull`
/// none) draws the facing nearest its aim (`artifacts/director/art/contract.md > Parts, facings and orientations`).
fn turret_row(aim: f32, facings: u32, hull: Option<(f32, f32)>) -> u32 {
    let Some((heading, drawn)) = hull else {
        return nearest_row(aim, facings);
    };
    let step = TAU / facings.max(1) as f32;
    let turn = (sc_sim::math::wrap_angle(aim - heading) / step).round();
    nearest_row(drawn + turn * step, facings)
}

/// Where a shot the unit `id` fires in `tick` leaves its sprites `file` drawn at `cells`, native px from the unit's
/// anchor (x right, y down): one of the muzzles of the part that has them ([`PartFile::muzzles`], [`pick`]), at that
/// part's cell, as drawn at its height ([`PartFile::lifted_point`]); none for sprites without muzzles
/// (`artifacts/director/art/contract.md > The model's names`).
pub fn muzzle_offset(file: &SpriteFile, cells: &[Cell], id: ObjectId, tick: Tick) -> Option<Vec2> {
    let (part, cell) = file
        .parts
        .iter()
        .zip(cells)
        .find(|(part, _)| !part.muzzles().is_empty())?;
    let muzzles = part.muzzles();
    let name = muzzles[pick(id.0, tick, muzzles.len())];
    Some(cell.offset + Vec2::from(part.lifted_point(name, cell.row, cell.column)?))
}

/// The units drawn by their sprites, for the shots that leave their muzzles ([`Muzzles::of`]).
#[derive(SystemParam)]
pub struct Muzzles<'w, 's> {
    sprites: Option<Res<'w, Sprites>>,
    visuals: Option<Res<'w, ObjectVisuals>>,
    sprited: Query<'w, 's, &'static SpritedVisual>,
}

impl Muzzles<'_, '_> {
    /// Where a shot `shooter` fires in `tick` leaves it, su in view axes from its drawn ground point: its sprites'
    /// muzzle at the cells its visual shows ([`muzzle_offset`]); none for a unit not drawn by sprites with muzzles.
    pub fn of(&self, shooter: ObjectId, tick: Tick) -> Option<Vec2> {
        let visual = self.sprited.get(*self.visuals.as_ref()?.by_id.get(&shooter)?).ok()?;
        let sprites = self.sprites.as_ref()?.of(visual.kind)?;
        Some(muzzle_offset(&sprites.file, &visual.cells, shooter, tick)? * sprites.su_per_px)
    }
}

/// A quad of `part`'s cell at `row` and `column`, a native pixel `su` su wide, its anchor at the origin.
fn cell_mesh(part: &PartFile, su: f32, row: u32, column: u32) -> Mesh {
    let [w, h] = part.cell.map(|c| c as f32);
    let [ax, ay] = part.anchor.map(|a| a as f32);
    let (left, right, top, bottom) = (-ax * su, (w - ax) * su, ay * su, -(h - ay) * su);
    let (sheet_w, sheet_h) = (w * part.columns as f32, h * part.rows as f32);
    let (u0, u1) = (column as f32 * w / sheet_w, (column + 1) as f32 * w / sheet_w);
    let (v0, v1) = (row as f32 * h / sheet_h, (row + 1) as f32 * h / sheet_h);
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![
                [right, top, 0.0],
                [left, top, 0.0],
                [left, bottom, 0.0],
                [right, bottom, 0.0],
            ],
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[u1, v0], [u0, v0], [u0, v1], [u1, v1]])
        .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]))
}

/// The parts [`place_sprite_parts`] places, each with its tag when it has a ground layer.
type PlacedParts<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut SpritePart,
        &'static ChildOf,
        &'static mut Transform,
        &'static mut Mesh2d,
        Option<&'static mut MeshTag>,
    ),
    Without<SpritedVisual>,
>;

/// A raised part as drawn this frame, whose pixels a click may pick (`crate::selection::pick::Selectables::at`).
#[derive(Clone, Debug)]
pub struct RaisedReach {
    pub id: ObjectId,
    pub part: usize,
    /// Its unit's ground y, which ranks it among the raised parts ([`DrawLayer::RaisedParts`]).
    pub depth: f32,
    /// Where its cell's top-left corner is drawn (view space), and a native pixel's side there, su.
    pub corner: Vec2,
    pub pixel: f32,
    /// Its cell's top-left corner and size on its sheet, px.
    pub origin: UVec2,
    pub size: UVec2,
    pub opacity: Arc<Opacity>,
}

impl RaisedReach {
    /// Whether the part shows an opaque pixel at the view point `view`.
    pub fn holds(&self, view: Vec2) -> bool {
        let at = ((view - self.corner) / self.pixel).floor();
        let inside = at.x >= 0.0 && at.y >= 0.0 && at.x < self.size.x as f32 && at.y < self.size.y as f32;
        inside
            && self
                .opacity
                .opaque(self.origin.x + at.x as u32, self.origin.y + at.y as u32)
    }

    /// The order the raised parts are drawn in, back to front: by their units' ground y, then id, then part.
    pub fn draw_order(&self, other: &Self) -> std::cmp::Ordering {
        (self.depth.total_cmp(&other.depth))
            .then(self.id.cmp(&other.id))
            .then(self.part.cmp(&other.part))
    }
}

/// The raised parts drawn this frame ([`place_sprite_parts`]).
#[derive(Resource, Default, Clone, Debug)]
pub struct RaisedReaches(pub Vec<RaisedReach>);

/// The z of each part drawn in a drawing layer this frame, by unit and part: its rank in its layer
/// ([`DrawLayer::ranked_z`]), back to front by its unit's ground y, a tie by the unit's id, then by part, so that two
/// parts at an equal ground y keep their order whatever the camera and their turrets do.
fn ranked(mut layered: Vec<(Layer, f32, ObjectId, usize)>) -> HashMap<(ObjectId, usize), f32> {
    layered.sort_by(|a, b| {
        (a.0.cmp(&b.0))
            .then(a.1.total_cmp(&b.1))
            .then((a.2, a.3).cmp(&(b.2, b.3)))
    });
    let mut out = HashMap::with_capacity(layered.len());
    let mut rank = 0;
    for (i, &(layer, _, id, part)) in layered.iter().enumerate() {
        rank = if i > 0 && layered[i - 1].0 == layer {
            rank + 1
        } else {
            0
        };
        let band = match layer {
            Layer::Ground => DrawLayer::GroundParts,
            Layer::Raised => DrawLayer::RaisedParts,
        };
        out.insert((id, part), band.ranked_z(rank));
    }
    out
}

/// Every frame, after the visuals are placed: each sprite-drawn visual's cells, and its parts on them, unturned, a
/// turret just above its hull, a part in a drawing layer at its rank there ([`ranked`]), a shadow in the shadows'
/// layer; a part with a ground layer tagged with the height its visual is drawn at ([`standing`]); and the raised
/// parts' reaches, for the clicks ([`RaisedReaches`]).
#[expect(clippy::too_many_arguments, reason = "a system's parameters")]
pub fn place_sprite_parts(
    sim: Res<SimRes>,
    alpha: Res<RenderAlpha>,
    sprites: Res<Sprites>,
    mut assets: ResMut<SpriteAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut visuals: Query<(&ObjectVisual, &mut SpritedVisual, &Transform)>,
    mut parts: PlacedParts,
    mut reaches: ResMut<RaisedReaches>,
) {
    let now = seconds(sim.tick(), alpha.0);
    let mut layered = Vec::new();
    let mut raised = Vec::new();
    for (visual, mut sprited, root) in &mut visuals {
        let (Some(object), Some(kind_sprites)) = (sim.object(visual.0), sprites.of(sprited.kind)) else {
            continue;
        };
        let aim = match (&mut sprited.track, sc_sim::combat::turret_facing(object)) {
            (Some(track), Some(facing)) => {
                track.observe(sim.tick(), facing);
                track.at(alpha.0)
            }
            _ => lerp_facing(object.prev_facing, object.facing, alpha.0),
        };
        let mut stride = sprited.stride;
        stride.observe(sim.tick(), stride_of(object));
        if sprited.stride != stride {
            sprited.stride = stride;
        }
        let cells = cells(kind_sprites, object, aim, now, alpha.0, stride.at(alpha.0));
        let depth = object.prev_pos.lerp(object.pos, alpha.0).y;
        for (index, cell) in cells.iter().enumerate() {
            let Some(layer) = cell.layer else { continue };
            layered.push((layer, depth, object.id, index));
            let (part, sheets) = (&kind_sprites.file.parts[index], &kind_sprites.sheets[index]);
            if let (Layer::Raised, Some(opacity)) = (layer, &sheets.opacity) {
                let pixel = kind_sprites.su_per_px * root.scale.x.max(1e-3);
                let anchor = world_to_view(root.translation.truncate()) + cell.offset * kind_sprites.su_per_px;
                raised.push(RaisedReach {
                    id: object.id,
                    part: index,
                    depth,
                    corner: anchor - Vec2::from(part.anchor.map(|a| a as f32)) * pixel,
                    pixel,
                    origin: UVec2::new(cell.column * part.cell[0], cell.row * part.cell[1]),
                    size: UVec2::from(part.cell),
                    opacity: opacity.clone(),
                });
            }
        }
        if sprited.cells != cells {
            sprited.cells = cells;
        }
    }
    let ranked = ranked(layered);
    raised.sort_by(RaisedReach::draw_order);
    reaches.0 = raised;
    for (mut part, parent, mut transform, mut mesh, tag) in &mut parts {
        let Ok((visual, sprited, root)) = visuals.get(parent.parent()) else {
            continue;
        };
        if let (Some(mut tag), Some(object)) = (tag, sim.object(visual.0)) {
            let at = standing_tag(standing(root, object.prev_pos.lerp(object.pos, alpha.0)));
            if *tag != at {
                *tag = at;
            }
        }
        let (Some(kind_sprites), Some(cell)) = (sprites.of(sprited.kind), sprited.cells.get(part.part)) else {
            continue;
        };
        let at = (cell.row, cell.column);
        if part.cell != at {
            mesh.0 = assets.mesh(&mut meshes, sprited.kind, kind_sprites, part.part, at);
            part.cell = at;
        }
        transform.set_if_neq(part_transform(
            root,
            cell.offset * kind_sprites.su_per_px,
            part.part,
            part.role,
            ranked.get(&(part.object, part.part)).copied(),
        ));
    }
}

/// Marks every material with a ground layer changed when the map's tile colours are rebuilt in place
/// ([`MapView::builds`]), so that they bind the new ones.
pub fn refresh_ground_tiles(
    view: Option<Res<MapView>>,
    mut seen: Local<u32>,
    mut materials: ResMut<Assets<SpriteMaterial>>,
) {
    let Some(view) = view.filter(|view| view.builds != *seen) else {
        return;
    };
    *seen = view.builds;
    let grounded: Vec<_> = (materials.iter())
        .filter(|(_, material)| material.ground.is_some())
        .map(|(id, _)| id)
        .collect();
    for id in grounded {
        materials.get_mut(id);
    }
}

/// How far up the screen a visual whose transform is `root`, anchored at the ground position `ground`, is drawn by
/// the height it stands at, su: its drawn y less its ground y (`crate::coords::drawn_at_height`).
fn standing(root: &Transform, ground: Vec2) -> f32 {
    ground.y - world_to_view(root.translation.truncate()).y
}

/// A part's transform under its visual's `root` transform, which is unturned (`place_object_visuals`): its anchor
/// `offset` su from the visual's (right, down, in screen axes as `sprite.json` gives it); at the visual's depth, a
/// turret just above (each part a step above the one before), or at the z `ranked` in its drawing layer; a shadow at
/// its layer's.
fn part_transform(root: &Transform, offset: Vec2, part: usize, role: SpriteRole, ranked: Option<f32>) -> Transform {
    let scale = root.scale.x.max(1e-3);
    let z = match (role, ranked) {
        (SpriteRole::Part, None) => TURRET_Z * part as f32,
        (SpriteRole::Part, Some(z)) => z - root.translation.z,
        (SpriteRole::Shadow, _) => DrawLayer::Shadows.base_z() - root.translation.z,
    };
    Transform::from_translation(Vec3::new(offset.x, -offset.y, z) / scale)
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::*;

    /// A part with a ground layer is tagged with how far up the screen its visual is drawn by its height.
    #[test]
    fn a_part_s_standing_is_its_visual_s_lift() {
        let ground = Vec2::new(130.0, 260.0);
        for height in [0.0, 2.0, 3.5] {
            let root = Transform::from_translation(crate::coords::ground_translation(
                DrawLayer::GroundObjects,
                ground,
                height,
            ));
            assert!(
                (standing(&root, ground) - crate::coords::lift(height)).abs() < 1e-3,
                "{height}"
            );
        }
    }

    /// Parts in a drawing layer rank back to front by their units' ground y, a tie by id, then by part: also at the
    /// southern edge of the largest map, where a step of ground y per id would be lost to `f32`; each layer apart. A
    /// ranked part stands at its rank's z, whatever its visual's.
    #[test]
    fn layered_parts_rank_by_ground_y_then_id() {
        let south = sc_sim::map::MAX_MAP_SIDE as f32 * sc_sim::SU_PER_GU;
        let z = ranked(vec![
            (Layer::Raised, south, ObjectId(9), 1),
            (Layer::Raised, south, ObjectId(4), 2),
            (Layer::Raised, south, ObjectId(4), 1),
            (Layer::Raised, south - 0.01, ObjectId(7), 1),
            (Layer::Ground, south, ObjectId(4), 0),
        ]);
        let at = |id, part| z[&(ObjectId(id), part)];
        assert!(at(7, 1) < at(4, 1) && at(4, 1) < at(4, 2) && at(4, 2) < at(9, 1));
        assert_eq!(at(7, 1), DrawLayer::RaisedParts.ranked_z(0));
        assert_eq!(at(4, 0), DrawLayer::GroundParts.ranked_z(0));
        let root = Transform::from_xyz(10.0, -20.0, DrawLayer::GroundUnits.z_at(south)).with_scale(Vec3::splat(0.5));
        let part = root * part_transform(&root, Vec2::ZERO, 1, SpriteRole::Part, Some(at(9, 1)));
        assert!((part.translation.z - at(9, 1)).abs() < 1e-4);
    }

    /// A part under a shrunk visual stands at its offset in screen axes, a shadow at its layer's depth.
    #[test]
    fn a_part_stands_at_its_offset() {
        let root = Transform::from_xyz(100.0, -50.0, 20.0).with_scale(Vec3::splat(0.5));
        let at = |local: Transform| root * local;
        let part = at(part_transform(&root, Vec2::new(4.0, 2.0), 1, SpriteRole::Part, None));
        assert!(
            part.translation
                .abs_diff_eq(Vec3::new(104.0, -52.0, 20.0 + TURRET_Z), 1e-4),
            "{part:?}"
        );
        let shadow = at(part_transform(&root, Vec2::ZERO, 0, SpriteRole::Shadow, None));
        assert!((shadow.translation.z - DrawLayer::Shadows.base_z()).abs() < 1e-4);
    }

    /// Of 32 facings, a limited turret at ±15° to a hull whose heading rounds worst (half a facing off, either way)
    /// draws within one row of the hull's, where the facing nearest its aim strays two rows; a turret that turns all
    /// the way round draws the facing nearest its aim.
    #[test]
    fn a_limited_turret_keeps_its_angle_to_the_drawn_hull() {
        let n = 32;
        let step = TAU / n as f32;
        let apart = |a: u32, b: u32| ((a + n - b) % n).min((b + n - a) % n);
        let mut strays = 0;
        for k in [0, 7, 16, 31] {
            for nudge in [-1e-3, 1e-3] {
                let heading = (k as f32 + 0.5) * step + nudge;
                let hull = nearest_row(heading, n);
                for turn in [15f32, -15.0] {
                    let aim = heading + turn.to_radians();
                    let row = turret_row(aim, n, Some((heading, hull as f32 * step)));
                    assert!(apart(row, hull) <= 1, "facing {k}, {nudge}, {turn}°: {row} on {hull}");
                    assert_eq!(turret_row(aim, n, None), nearest_row(aim, n));
                    strays = strays.max(apart(nearest_row(aim, n), hull));
                }
            }
        }
        assert_eq!(strays, 2, "the facing nearest the aim strays");
    }

    /// On the fixture Raptor (4 facings), a hull heading 40° with its turret aiming at 80°: a Raptor's limited turret
    /// draws the hull's row, a Warden's full turn's the facing nearest its aim.
    #[test]
    fn a_turret_s_row_follows_its_arc() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sprites/raptor");
        let (_, sprites) = super::super::load_kind(&folder, &mut Assets::<Image>::default()).unwrap();
        let rows = |kind| {
            let mut object = Object::new(ObjectId(1), kind, None, Vec2::ZERO);
            object.facing = 40f32.to_radians();
            object.prev_facing = object.facing;
            let cells = cells(&sprites, &object, 80f32.to_radians(), 0.0, 1.0, 0.0);
            (cells[0].row, cells[1].row)
        };
        assert!(limited_arc(ObjectKind::Raptor) && !limited_arc(ObjectKind::Warden));
        assert_eq!(rows(ObjectKind::Raptor), (0, 0));
        assert_eq!(rows(ObjectKind::Warden), (0, 1));
    }

    /// On the fixture Raptor with a second muzzle, facing west: a shot leaves the muzzle its unit and tick pick, at
    /// the turret's cell, the turret's anchor on the hull's pivot plus the muzzle's `(dx, dy − h)`; both muzzles
    /// take shots, and sprites without muzzles give none.
    #[test]
    fn a_shot_leaves_the_muzzle_its_unit_and_tick_pick() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sprites/raptor");
        let (_, mut sprites) = super::super::load_kind(&folder, &mut Assets::<Image>::default()).unwrap();
        let points = &mut sprites.file.parts[1].points;
        let shifted = |row: &Vec<[f32; 3]>| row.iter().map(|&[dx, dy, h]| [dx + 6.0, dy, h + 2.0]).collect();
        let second = points["muzzle"].iter().map(shifted).collect();
        points.insert("muzzle.001".into(), second);
        let mut object = Object::new(ObjectId(5), ObjectKind::Raptor, None, Vec2::ZERO);
        (object.facing, object.prev_facing) = (PI, PI);
        let cells = cells(&sprites, &object, PI, 0.0, 1.0, 0.0);
        let (turret, cell) = (&sprites.file.parts[1], cells[1]);
        assert_eq!(cell.row, 2);
        let mut chosen = [0; 2];
        for tick in 0..64 {
            let i = pick(object.id.0, tick, 2);
            let name = ["muzzle", "muzzle.001"][i];
            let point = Vec2::from(turret.lifted_point(name, cell.row, cell.column).unwrap());
            assert_eq!(
                muzzle_offset(&sprites.file, &cells, object.id, tick),
                Some(cell.offset + point)
            );
            chosen[i] += 1;
        }
        assert!(chosen.iter().all(|&n| n > 16), "{chosen:?}");
        assert_eq!(
            muzzle_offset(&sprites.file, &cells, object.id, 3),
            muzzle_offset(&sprites.file, &cells, object.id, 3)
        );
        for part in &mut sprites.file.parts {
            part.points.retain(|name, _| !name.starts_with("muzzle"));
        }
        assert_eq!(muzzle_offset(&sprites.file, &cells, object.id, 3), None);
    }

    /// A stride between ticks runs on from the tick before, round through the cycle's end, never back through the
    /// cycle; after a tick its visual didn't see, it starts where the unit is.
    #[test]
    fn a_stride_runs_on_between_ticks() {
        let close = |a: f32, b: f32| (a - b).abs() < 1e-5;
        let mut track = StrideTrack::new(10, 0.25);
        assert!(close(track.at(0.5), 0.25), "a unit just seen stays where it is");
        track.observe(11, 0.5);
        assert!(close(track.at(0.0), 0.25) && close(track.at(0.5), 0.375) && close(track.at(1.0), 0.5));
        track.observe(12, 0.875);
        track.observe(13, 0.125);
        assert!(close(track.at(0.5), 0.0), "through the cycle's end: {}", track.at(0.5));
        assert!(close(track.at(0.75), 0.0625), "{}", track.at(0.75));
        track.observe(13, 0.9);
        assert!(close(track.at(1.0), 0.125), "a tick is seen once");
        track.observe(20, 0.5);
        assert!(close(track.at(0.0), 0.5), "after a jump, from where the unit is");
    }
}
