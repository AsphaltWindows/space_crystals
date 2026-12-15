//! The blight patches on the ground in the client (`sc_sim::blight`; `systems/mechanics/blight.md > The patch`), laid
//! by the Hand of Heaven's Blight missiles (`factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`).
//! Display only: the sim keeps the patches (`Sim::blights`), whatever the client shows.
//!
//! - **A patch** is drawn cell by cell (`sc_sim::blight::CELL`, 8 su squares aligned to the world): each cell that
//!   still holds Blight (`sc_sim::blight::Patch::cells`), so that the ground a unit has picked up shows cleaned, a
//!   track through it. A sickly yellow-green with a darker rim, every rim drawn first and every body over them, so that
//!   the cells of a patch show as one field with one outline round it, and round each cleaned track. Placeholder (not
//!   in the design: the patch's look). Overlapping patches draw over each other, each whole.
//! - In the ground decals layer (`DrawLayer::GroundDecals`), over the terrain and under every object, a little over
//!   the sludge's trails (`crate::patches_view`): the units on it stand on it. Each cell at its centre's height
//!   (`crate::coords::drawn_at_height`), as a unit's feet are drawn.
//! - **Who sees it** (`systems/mechanics/blight.md > The patch`; `systems/mechanics/energy_and_effects.md > Ground
//!   fields`): the local player, over the tiles Visible to them (`crate::fog::Sight::shows_field`), each cell by the
//!   tile it lies in (a tile holds 8 × 8 whole cells). It is no object: nothing remembers it on an Explored tile.
//! - **Its end**: the sim drops a patch at its expiry (`sc_sim::blight::Patch::expires`), and the client with it.
//!
//! One vertex-coloured mesh, rebuilt every frame while a cell shows and hidden while none does: no entity per patch
//! (`docs/architecture/client-architecture-visuals.md > Client architecture > Visuals`).

#[cfg(test)]
pub(crate) mod tests;

use bevy::prelude::*;
use sc_sim::blight::CELL;
use sc_sim::{Sim, TilePos};

use crate::coords::{DrawLayer, drawn_at_height, view_to_world};
use crate::fog::LocalSight;
#[cfg(doc)]
use crate::fog::Sight;
use crate::shapes::ColorMesh;
use crate::{ClientMode, ClientSystems};

/// A cell's body and the rim round a patch (placeholders, module docs): a sickly yellow-green, and a dark one.
pub const BLIGHT: Color = Color::srgb(0.55, 0.62, 0.16);
const BLIGHT_RIM: Color = Color::srgb(0.22, 0.27, 0.05);
/// How far the rim reaches out of a patch's edge cells, su.
const RIM: f32 = 1.5;
/// The mesh's z over the ground decals layer's base: over the sludge's trails, still under every object.
const OVER_SLUDGE: f32 = 1.0;

pub struct BlightViewPlugin;

impl Plugin for BlightViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_blight_mesh)
            .add_systems(Update, update_blight_mesh.in_set(ClientSystems::Present));
    }
}

/// The blight's mesh entity.
#[derive(Component)]
pub struct BlightMesh;

/// The cells of blight to draw (module docs): the centre, in Bevy world space and at its height, of each cell of a
/// live patch that still holds Blight and lies on a tile that `shows` (the local player's [`Sight::shows_field`]); in
/// the patches' order, each patch's row by row.
pub fn blight_cells(sim: &Sim, shows: impl Fn(TilePos) -> bool) -> Vec<Vec2> {
    let map = sim.map();
    (sim.blights().patches.iter())
        .flat_map(|patch| patch.cells())
        .filter(|&centre| shows(TilePos::containing(centre)))
        .map(|centre| view_to_world(drawn_at_height(centre, map.height_at(centre))))
        .collect()
}

/// The square of the cell centred on `centre` (Bevy world space), grown by `grow` su on each side.
fn cell_square(mesh: &mut ColorMesh, centre: Vec2, grow: f32, color: Color) {
    let half = Vec2::splat(CELL / 2.0 + grow);
    mesh.rect(centre - half, centre + half, 0.0, color);
}

fn spawn_blight_mesh(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // A mesh without vertices makes the renderer warn: a zero-area stand-in until the first patch.
    let mut placeholder = ColorMesh::triangles();
    placeholder.rect(Vec2::ZERO, Vec2::ZERO, 0.0, Color::NONE);
    commands.spawn((
        Name::new("Blight"),
        BlightMesh,
        Mesh2d(meshes.add(placeholder.into_mesh())),
        // White (`ColorMaterial::default`): the vertex colours are the blight's.
        MeshMaterial2d(materials.add(ColorMaterial::default())),
        Transform::from_xyz(0.0, 0.0, DrawLayer::GroundDecals.base_z() + OVER_SLUDGE),
        Visibility::Hidden,
    ));
}

/// Rebuilds the blight's mesh in a game (module docs); hidden while no cell the local player sees is on the ground.
fn update_blight_mesh(
    sight: LocalSight,
    mode: Res<ClientMode>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut entity: Query<(&Mesh2d, &mut Visibility), With<BlightMesh>>,
) {
    let Ok((mesh2d, mut visibility)) = entity.single_mut() else {
        return;
    };
    let cells = match mode.is_game() && !sight.sim().blights().is_empty() {
        true => {
            let seen = sight.get();
            blight_cells(sight.sim(), |tile| seen.shows_field(tile))
        }
        false => Vec::new(),
    };
    if cells.is_empty() {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    let mut mesh = ColorMesh::triangles();
    for &centre in &cells {
        cell_square(&mut mesh, centre, RIM, BLIGHT_RIM);
    }
    for &centre in &cells {
        cell_square(&mut mesh, centre, 0.0, BLIGHT);
    }
    if let Err(error) = meshes.insert(&mesh2d.0, mesh.into_mesh()) {
        error!("blight rebuild failed: {error}");
    }
    visibility.set_if_neq(Visibility::Inherited);
}
