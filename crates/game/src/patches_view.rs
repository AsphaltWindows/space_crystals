//! The patches on the ground in the client (`sc_sim::patches`; `factions/syndicate/units/shadebringer.md > Sludge
//! (toggle)`). Display only: the sim keeps the patches (`Sim::patches`), whatever the client shows.
//!
//! - **The trail** is a band of discs, one a patch, each as wide as the trail was as it was laid
//!   (`sc_sim::patches::Patch::radius`): an opaque olive brown with a darker rim, every rim drawn first and every body
//!   over them, so that the band has one outline round the whole trail and none of the discs' edges inside it. In the
//!   ground decals layer (`DrawLayer::GroundDecals`), over the terrain and under every object, so that the units in it
//!   stand on it. Each disc at its centre's height (`crate::coords::drawn_at_height`), as a unit's feet are drawn. The
//!   layer's z is the mesh's transform's, as the Shroud's clouds have theirs: alpha blending draws the blended meshes
//!   in the order of their transforms' z, so the effects' (the HP bars, the buffs' marks) come over the trail.
//! - **Who sees it** (`systems/mechanics/energy_and_effects.md > Ground fields`): a patch shows to the local player over
//!   the tiles Visible to them and nowhere else (`crate::fog::Sight::shows_field`, the rule of Shroud's clouds too);
//!   a field that blocks sight, over the tiles under it they would see but for it too
//!   (`crate::fog::Sight::shows_patch`). Each disc is clipped to those of its tiles ([`Disc::tiles`]), whether its
//!   centre's tile shows or not. It is no object: nothing remembers it on an Explored tile.
//! - **Its end**: over the last `LookTuning::sludge_fade_ticks` of its life a patch shrinks, to [`SHRUNK`] of its
//!   radius as it goes, by the sim's ticks plus the render alpha, so that a QA screenshot of a tick shows it alike.
//! - **Smoke's patches** are drawn in a second mesh ([`SmokeMesh`]): a pale grey-white haze over a disc of the patch's
//!   radius, as opaque as `LookTuning::smoke_alpha` (light, so that the units in it show to their owner), over every
//!   ground unit and under the air units and the effects (`SMOKE_Z`), and unlike the Shroud's pale violet
//!   (`factions/syndicate/units/shadebringer.md > Cover (toggle)`). Shown per tile by its kind's rule
//!   ([`smoke_discs`]), whole to its end. The sim's rule that smoke blocks sight is the fog's, not this layer's.
//!   Placeholder (the art pass: the haze's colour and look).
//!
//! One vertex-coloured mesh, rebuilt every frame while a patch shows and hidden while none does: no entity per patch
//! (`docs/architecture/client-architecture-visuals.md > Client architecture > Visuals`). Placeholders (the design being
//! silent on the look): the colours, the rim, the shrinking; its length is a tunable (`crate::tuning::look`), the
//! colours stay here.

#[cfg(test)]
mod tests;

use std::f32::consts::TAU;

use bevy::prelude::*;
use sc_sim::defs::PatchKind;
use sc_sim::{SU_PER_GU, Sim, Tick, TilePos};

use crate::coords::{DrawLayer, drawn_at_height, view_to_world};
use crate::fog::LocalSight;
#[cfg(doc)]
use crate::fog::Sight;
use crate::shapes::ColorMesh;
use crate::sim_driver::RenderAlpha;
use crate::tuning::ClientTuning;
use crate::{ClientMode, ClientSystems};

/// The sludge's body and its rim (placeholders): an olive brown, and a darker one round the band.
const SLUDGE: Color = Color::srgb(0.36, 0.32, 0.12);
const SLUDGE_RIM: Color = Color::srgb(0.20, 0.17, 0.06);
/// The smoke's colour, a pale grey-white (placeholder, the art pass), as opaque as `alpha` out of 255
/// (`LookTuning::smoke_alpha`).
pub fn smoke_color(alpha: u8) -> Color {
    Color::srgba(0.90, 0.91, 0.92, f32::from(alpha) / 255.0)
}

/// The smoke mesh's z: over the ground units' z band (their depth offsets stay under 66), under the air units' and
/// the effects' (`DrawLayer`).
pub const SMOKE_Z: f32 = -1.0;
/// How wide the rim is, su: the body's discs are this much smaller than the patches.
const RIM: f32 = 3.0;
/// The share of its radius a patch shrinks to by its end (module docs).
pub const SHRUNK: f32 = 0.4;
/// The segments of a disc.
const SEGMENTS: usize = 20;

pub struct PatchesViewPlugin;

impl Plugin for PatchesViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ClientTuning>();
        app.add_systems(Startup, (spawn_patches_mesh, spawn_smoke_mesh))
            .add_systems(
                Update,
                (update_patches_mesh, update_smoke_mesh).in_set(ClientSystems::Present),
            );
    }
}

/// The trail's mesh entity.
#[derive(Component)]
pub struct PatchesMesh;

/// The smoke's mesh entity.
#[derive(Component)]
pub struct SmokeMesh;

/// One patch's disc as drawn: centred on `center` (Bevy world space), `radius` su, over `tiles`.
#[derive(Clone, Debug, PartialEq)]
pub struct Disc {
    pub center: Vec2,
    pub radius: f32,
    /// The tiles it is drawn over, those of its own that show it (module docs); `None` for every one of them, the
    /// whole disc.
    pub tiles: Option<Vec<TilePos>>,
    /// Where its ground point is drawn, from where the flat ground's would be (`crate::coords::drawn_at_height`): its
    /// tiles' squares move with it.
    pub lift: Vec2,
}

impl Disc {
    /// Its shapes as drawn `inset` su inside its radius, in Bevy world space: the whole disc, or its parts over its
    /// tiles, each clipped to its tile's square.
    pub fn shapes(&self, inset: f32) -> Vec<Vec<Vec2>> {
        let radius = (self.radius - inset).max(0.0);
        let points: Vec<Vec2> = (0..SEGMENTS)
            .map(|i| self.center + radius * Vec2::from_angle(i as f32 * TAU / SEGMENTS as f32))
            .collect();
        let Some(tiles) = &self.tiles else {
            return vec![points];
        };
        (tiles.iter())
            .map(|&tile| {
                let (a, b) = tile_square(tile);
                let (a, b) = (view_to_world(a) + self.lift, view_to_world(b) + self.lift);
                clip(&points, a.min(b), a.max(b))
            })
            .filter(|shape| shape.len() >= 3)
            .collect()
    }
}

/// The ground square of `tile`, its two opposite corners, space units.
fn tile_square(tile: TilePos) -> (Vec2, Vec2) {
    let corner = Vec2::new(tile.x as f32, tile.y as f32) * SU_PER_GU;
    (corner, corner + Vec2::splat(SU_PER_GU))
}

/// The convex polygon `points` clipped to the box from `min` to `max` (Sutherland–Hodgman, edge by edge).
fn clip(points: &[Vec2], min: Vec2, max: Vec2) -> Vec<Vec2> {
    let mut shape = points.to_vec();
    // Each of the box's edges: an axis, a bound, and whether a point inside is at most it.
    for (axis, bound, below) in [(0, min.x, false), (0, max.x, true), (1, min.y, false), (1, max.y, true)] {
        let inside = |p: Vec2| if below { p[axis] <= bound } else { p[axis] >= bound };
        let mut out = Vec::with_capacity(shape.len() + 4);
        for (i, &p) in shape.iter().enumerate() {
            let q = shape[(i + 1) % shape.len()];
            if inside(p) {
                out.push(p);
            }
            if inside(p) != inside(q) {
                let t = (bound - p[axis]) / (q[axis] - p[axis]);
                out.push(p + (q - p) * t);
            }
        }
        shape = out;
        if shape.is_empty() {
            break;
        }
    }
    shape
}

/// The tiles of the map of `width` × `height` tiles under the disc round the ground point `centre`, `radius` su: those
/// whose square it overlaps.
fn tiles_under(centre: Vec2, radius: f32, (width, height): (u32, u32)) -> impl Iterator<Item = TilePos> {
    let (low, high) = (
        TilePos::containing(centre - Vec2::splat(radius)),
        TilePos::containing(centre + Vec2::splat(radius)),
    );
    let (x0, y0) = (low.x.max(0), low.y.max(0));
    let (x1, y1) = (high.x.min(width as i32 - 1), high.y.min(height as i32 - 1));
    (y0..=y1)
        .flat_map(move |y| (x0..=x1).map(move |x| TilePos::new(x, y)))
        .filter(move |&tile| {
            let (a, b) = tile_square(tile);
            centre.clamp(a, b).distance_squared(centre) < radius * radius
        })
}

/// How much of its radius a patch that lasts `until` shows `alpha` of the way through the sim's latest tick, `tick`
/// (module docs): all of it until its last `fade` ticks, then less, down to [`SHRUNK`] at its last tick's end. As drawn
/// now, the latest tick's end is alpha 1, and its last tick on the ground is the one before `until`
/// (`sc_sim::patches::Patch::until`).
pub fn shown_share(tick: Tick, alpha: f32, until: Tick, fade: Tick) -> f32 {
    let left = (until as f32 - tick as f32 - alpha).max(0.0);
    match fade {
        0 => 1.0,
        _ => SHRUNK + (1.0 - SHRUNK) * (left / fade as f32).min(1.0),
    }
}

/// The sludge's discs to draw (module docs): one for each sludge patch with a part on a tile that `shows` (the local
/// player's [`Sight::shows_field`]), over those of its tiles, at its centre's height, shrunk over its last `fade`
/// ticks, `alpha` of the way through the tick; in the patches' order.
pub fn sludge_discs(sim: &Sim, shows: impl Fn(TilePos) -> bool, alpha: f32, fade: Tick) -> Vec<Disc> {
    kind_discs(sim, PatchKind::Sludge, shows, alpha, fade)
}

/// The smoke's discs to draw (module docs): as [`sludge_discs`], for the smoke patches, none of them shrinking.
pub fn smoke_discs(sim: &Sim, shows: impl Fn(TilePos) -> bool) -> Vec<Disc> {
    kind_discs(sim, PatchKind::Smoke, shows, 0.0, 0)
}

fn kind_discs(sim: &Sim, kind: PatchKind, shows: impl Fn(TilePos) -> bool, alpha: f32, fade: Tick) -> Vec<Disc> {
    let patches = sim.patches();
    if patches.count(kind) == 0 {
        return Vec::new();
    }
    let size = (sim.map().width(), sim.map().height());
    (patches.iter())
        .filter(|patch| patch.kind == kind)
        .filter_map(|patch| {
            let radius = patch.radius * shown_share(sim.tick(), alpha, patch.until, fade);
            let (mut shown, mut every) = (Vec::new(), true);
            for tile in tiles_under(patch.centre, radius, size) {
                match shows(tile) {
                    true => shown.push(tile),
                    false => every = false,
                }
            }
            if shown.is_empty() {
                return None;
            }
            let height = sim.map().height_at(patch.centre);
            let center = view_to_world(drawn_at_height(patch.centre, height));
            Some(Disc {
                center,
                radius,
                tiles: (!every).then_some(shown),
                lift: center - view_to_world(patch.centre),
            })
        })
        .collect()
}

/// Draws `disc`'s shapes `inset` su inside its radius ([`Disc::shapes`]), at `z`.
fn disc_shape(mesh: &mut ColorMesh, disc: &Disc, inset: f32, z: f32, color: Color) {
    for shape in disc.shapes(inset) {
        mesh.polygon(&shape, z, color);
    }
}

fn spawn_patches_mesh(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // A mesh without vertices makes the renderer warn: a zero-area stand-in until the first patch.
    let mut placeholder = ColorMesh::triangles();
    placeholder.rect(Vec2::ZERO, Vec2::ZERO, 0.0, Color::NONE);
    commands.spawn((
        Name::new("Ground patches"),
        PatchesMesh,
        Mesh2d(meshes.add(placeholder.into_mesh())),
        // White (`ColorMaterial::default`): the vertex colours are the trail's.
        MeshMaterial2d(materials.add(ColorMaterial::default())),
        // Its layer's z (module docs): blended before the effects' mesh, whose transform is at 0.
        Transform::from_xyz(0.0, 0.0, DrawLayer::GroundDecals.base_z()),
        Visibility::Hidden,
    ));
}

fn spawn_smoke_mesh(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mut placeholder = ColorMesh::triangles();
    placeholder.rect(Vec2::ZERO, Vec2::ZERO, 0.0, Color::NONE);
    commands.spawn((
        Name::new("Smoke"),
        SmokeMesh,
        Mesh2d(meshes.add(placeholder.into_mesh())),
        MeshMaterial2d(materials.add(ColorMaterial::default())),
        Transform::from_xyz(0.0, 0.0, SMOKE_Z),
        Visibility::Hidden,
    ));
}

/// Rebuilds the smoke's mesh in a game (module docs); hidden while no smoke the local player sees is on the ground.
fn update_smoke_mesh(
    sight: LocalSight,
    mode: Res<ClientMode>,
    tuning: Res<ClientTuning>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut entity: Query<(&Mesh2d, &mut Visibility), With<SmokeMesh>>,
) {
    let Ok((mesh2d, mut visibility)) = entity.single_mut() else {
        return;
    };
    let discs = match mode.is_game() {
        true => {
            let seen = sight.get();
            smoke_discs(sight.sim(), |tile| seen.shows_patch(PatchKind::Smoke, tile))
        }
        false => Vec::new(),
    };
    if discs.is_empty() {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    let mut mesh = ColorMesh::triangles();
    for disc in &discs {
        disc_shape(&mut mesh, disc, 0.0, 0.0, smoke_color(tuning.look.smoke_alpha));
    }
    if let Err(error) = meshes.insert(&mesh2d.0, mesh.into_mesh()) {
        error!("smoke rebuild failed: {error}");
    }
    visibility.set_if_neq(Visibility::Inherited);
}

/// Rebuilds the trail's mesh in a game (module docs); hidden while no patch the local player sees is on the ground.
fn update_patches_mesh(
    sight: LocalSight,
    mode: Res<ClientMode>,
    alpha: Res<RenderAlpha>,
    tuning: Res<ClientTuning>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut entity: Query<(&Mesh2d, &mut Visibility), With<PatchesMesh>>,
) {
    let Ok((mesh2d, mut visibility)) = entity.single_mut() else {
        return;
    };
    let discs = match mode.is_game() {
        true => {
            let seen = sight.get();
            sludge_discs(
                sight.sim(),
                |tile| seen.shows_patch(PatchKind::Sludge, tile),
                alpha.0,
                tuning.look.sludge_fade_ticks,
            )
        }
        false => Vec::new(),
    };
    if discs.is_empty() {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    // The layer's z is the transform's (`spawn_patches_mesh`).
    let z = 0.0;
    let mut mesh = ColorMesh::triangles();
    for disc in &discs {
        disc_shape(&mut mesh, disc, 0.0, z, SLUDGE_RIM);
    }
    for disc in &discs {
        disc_shape(&mut mesh, disc, RIM, z, SLUDGE);
    }
    if let Err(error) = meshes.insert(&mesh2d.0, mesh.into_mesh()) {
        error!("ground patches rebuild failed: {error}");
    }
    visibility.set_if_neq(Visibility::Inherited);
}
