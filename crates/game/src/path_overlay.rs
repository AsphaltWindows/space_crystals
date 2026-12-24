//! The unit path overlay, a development view toggled with [`InputAction::TogglePaths`] (or shown from the start with
//! `--show-paths`): each unit's remaining path as a thin line from where the unit is drawn through its remaining
//! waypoints (`docs/movement.md > 6`), lifted by the terrain's height along the way, in the unit's colour; and a
//! frame around each unit in the colour of its move's status ([`status_color`], `docs/movement.md > 8`), its
//! Silhouette's outline as the sim shapes it (`sc_sim::Shape::silhouette`) a margin out ([`frame`]). Only for
//! the units the local player sees (`crate::fog::Sight::sees`): the fog of war hides the others' paths too.

use bevy::prelude::*;
use sc_sim::{Map, MoveStatus, Mover, Shape, Tick};

use crate::ClientSystems;
use crate::coords::{DrawLayer, drawn_position, lerp_facing, view_to_world};
use crate::fog::LocalSight;
use crate::input::{ActionState, InputAction};
use crate::object_render::player_color;
use crate::shapes::{ColorMesh, lighten, vertex_color_material};
use crate::sim_driver::{RenderAlpha, SimRes};

/// Whether the overlay is shown.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct PathOverlay {
    pub visible: bool,
}

/// The overlay's entity: one mesh for every path.
#[derive(Component)]
pub struct PathOverlayMesh;

pub struct PathOverlayPlugin {
    /// Shown from the start.
    pub visible: bool,
}

impl Plugin for PathOverlayPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PathOverlay { visible: self.visible })
            .add_systems(Startup, spawn_overlay)
            .add_systems(Update, toggle_paths.in_set(ClientSystems::Actions))
            .add_systems(Update, draw_paths.in_set(ClientSystems::Present));
    }
}

/// A path is cut into pieces this long (space units) so that it follows the terrain's height.
const PIECE: f32 = 16.0;
/// The line's width in space units.
const WIDTH: f32 = 2.0;
/// The status frame stands this far outside the unit's silhouette, space units.
const FRAME_MARGIN: f32 = 4.0;
/// How many sides the status frame round a round Silhouette has.
const ROUND_SIDES: usize = 24;

/// Placeholder colours of the status frames (a development view).
const MOVING: Color = Color::srgb(0.25, 0.9, 0.3);
const HELD_UP: Color = Color::srgb(1.0, 0.75, 0.1);
const FAILED: Color = Color::srgb(1.0, 0.15, 0.15);
const ARRIVED: Color = Color::srgb(0.3, 0.6, 1.0);

/// The colour of a unit's status frame: green while it moves, amber while it is held up (no progress for a while:
/// about to be stuck, or stuck and recovering, `Mover::is_held_up`), red after its move failed, blue after it
/// arrived. None for a unit that had no move, or was stopped.
pub fn status_color(mover: &Mover, tick: Tick) -> Option<Color> {
    match mover.status {
        MoveStatus::Moving if mover.is_held_up(tick) => Some(HELD_UP),
        MoveStatus::Moving => Some(MOVING),
        MoveStatus::Failed | MoveStatus::TargetLost => Some(FAILED),
        MoveStatus::Arrived => Some(ARRIVED),
        MoveStatus::Idle => None,
    }
}

fn spawn_overlay(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // A mesh without vertices makes the renderer warn: a zero-area stand-in until the first path.
    let mut placeholder = ColorMesh::triangles();
    placeholder.rect(Vec2::ZERO, Vec2::ZERO, 0.0, Color::NONE);
    commands.spawn((
        Name::new("Path overlay"),
        PathOverlayMesh,
        Mesh2d(meshes.add(placeholder.into_mesh())),
        MeshMaterial2d(materials.add(vertex_color_material())),
        Transform::from_xyz(0.0, 0.0, mesh_z()),
        Visibility::Hidden,
    ));
}

/// The z of the mesh's entity, which the renderer sorts by (the vertices' z is relative to it).
pub(crate) fn mesh_z() -> f32 {
    DrawLayer::Overlays.base_z()
}

fn toggle_paths(actions: Res<ActionState>, mut overlay: ResMut<PathOverlay>) {
    if actions.just_pressed(InputAction::TogglePaths) {
        overlay.visible = !overlay.visible;
    }
}

/// Rebuilds the mesh every frame while the overlay is shown, since units move between ticks; hidden while no unit
/// has a path or a status to show.
fn draw_paths(
    overlay: Res<PathOverlay>,
    sim: Res<SimRes>,
    alpha: Res<RenderAlpha>,
    sight: LocalSight,
    mut meshes: ResMut<Assets<Mesh>>,
    mut entity: Query<(&Mesh2d, &mut Visibility), With<PathOverlayMesh>>,
) {
    let Ok((mesh2d, mut visibility)) = entity.single_mut() else {
        return;
    };
    let mut mesh = ColorMesh::triangles();
    if overlay.visible {
        let map = sim.map();
        let z = 0.0;
        let sight = sight.get();
        for object in sim.objects().filter(|o| sight.sees(o)) {
            let Some(mover) = &object.mover else {
                continue;
            };
            let color = lighten(player_color(object.owner).to_srgba(), 0.4).into();
            let mut from = object.prev_pos.lerp(object.pos, alpha.0);
            let at = from;
            for &to in mover.remaining_path() {
                segment_on_terrain(&mut mesh, map, from, to, z, color);
                from = to;
            }
            if let Some(status) = status_color(mover, sim.tick()).filter(|_| object.def().silhouette().is_some()) {
                // The unit is drawn at its centre's height: so is its frame, its Silhouette where it is drawn.
                let centre = view_to_world(drawn_position(map, at));
                let facing = lerp_facing(object.prev_facing, object.facing, alpha.0);
                let corners = frame(&Shape::silhouette(object.kind, at, facing), FRAME_MARGIN);
                let corner = |i: usize| centre + view_to_world(corners[i % corners.len()] - at);
                for i in 0..corners.len() {
                    mesh.segment(corner(i), corner(i + 1), WIDTH, z, status);
                }
            }
        }
    }
    if mesh.vertex_count() == 0 {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    if let Err(error) = meshes.insert(&mesh2d.0, mesh.into_mesh()) {
        error!("path overlay rebuild failed: {error}");
    }
    visibility.set_if_neq(Visibility::Inherited);
}

/// The status frame round `shape` (the sim's frame, space units), `margin` out of it: the corners of its outline, a
/// rectangle's, a trapezoid's or a near-ellipse's as it lies, each pushed out along the outward normals of its two
/// edges so that every edge of the frame stands `margin` out of the shape's (by `margin / cos` of half the angle
/// between the two normals); a circle's, the [`ROUND_SIDES`] corners of a polygon on the circle `margin` out of it.
fn frame(shape: &Shape, margin: f32) -> Vec<Vec2> {
    let centre = shape.centre();
    if let Some(radius) = shape.round() {
        let step = std::f32::consts::TAU / ROUND_SIDES as f32;
        let at = |k: usize| Vec2::from_angle(k as f32 * step) * (radius + margin);
        return (0..ROUND_SIDES).map(|k| centre + at(k)).collect();
    }
    let corners: Vec<Vec2> = shape.corners().collect();
    let n = corners.len();
    // The outward unit normal of the edge from corner `i` to the next: away from the centre, which is inside.
    let normal = |i: usize| {
        let (a, b) = (corners[i], corners[(i + 1) % n]);
        let side = (b - a).perp().normalize();
        if side.dot(a - centre) < 0.0 { -side } else { side }
    };
    (0..n)
        .map(|i| {
            let (before, after) = (normal((i + n - 1) % n), normal(i));
            corners[i] + (before + after) * (margin / (1.0 + before.dot(after)))
        })
        .collect()
}

/// The ground segment from `a` to `b` as drawn on the terrain.
fn segment_on_terrain(mesh: &mut ColorMesh, map: &Map, a: Vec2, b: Vec2, z: f32, color: Color) {
    let pieces = ((b - a).length() / PIECE).ceil().clamp(1.0, 4096.0) as u32;
    let at = |i: u32| view_to_world(drawn_position(map, a.lerp(b, i as f32 / pieces as f32)));
    for i in 0..pieces {
        mesh.segment(at(i), at(i + 1), WIDTH, z, color);
    }
}

#[cfg(test)]
mod tests {
    const HALF_STUCK_TICKS: sc_sim::Tick = sc_sim::tuning::movement::BUILTIN.half_stuck_ticks();
    use sc_sim::{MoveGoal, ObjectKind, Vec2 as SimVec2};

    use super::*;

    /// The status frame round an Assault Bike facing north ([`frame`]) is its trapezoid 4 su out: four corners, its
    /// nose's 4 su ahead of its 24 su nose, 36 + 4 north of its centre, where its slanted sides (`15 − x / 12` from its
    /// line, pushed out by `4 √145 / 12` across it) are `15 − 40 / 12 + √145 / 3 = 15.68` su either side; its rear's
    /// 40 su south of its centre, `15 + 40 / 12 + √145 / 3 = 22.35` either side.
    #[test]
    fn a_bike_s_frame_is_its_trapezoid_its_nose_along_its_facing() {
        let at = Vec2::new(500.0, 500.0);
        let north = -std::f32::consts::FRAC_PI_2;
        let corners = frame(&Shape::silhouette(ObjectKind::AssaultBike, at, north), FRAME_MARGIN);
        let side = 145.0_f32.sqrt() / 3.0;
        let (nose, rear) = (15.0 - 40.0 / 12.0 + side, 15.0 + 40.0 / 12.0 + side);
        let expected = [(-rear, 40.0), (-nose, -40.0), (nose, -40.0), (rear, 40.0)].map(|(x, y)| at + Vec2::new(x, y));
        assert_eq!(corners.len(), 4, "{corners:?}");
        for (corner, expected) in corners.iter().zip(expected) {
            assert!(corner.distance(expected) < 1e-3, "{corners:?}");
        }
    }

    /// The Lancer's frame ([`frame`]) is its near-ellipse 4 su out, its 84 su length along its facing (south here) and
    /// its 60 su width across: 24 corners, each pushed out by `4 / cos` of half the angle between its two edges'
    /// normals, `4 √(1 + tan²)`. At its front and rear vertices those edges lean back by
    /// `atan((42 − 42 cos 15°) / (30 sin 15°))`, at its sides by `atan((30 − 30 cos 15°) / (42 sin 15°))`: so the
    /// frame reaches 42 + 4.07 along its facing either way and 30 + 4.02 across.
    #[test]
    fn the_lancer_s_frame_is_its_near_ellipse_its_length_along_its_facing() {
        let at = Vec2::new(500.0, 500.0);
        let south = std::f32::consts::FRAC_PI_2;
        let corners = frame(&Shape::silhouette(ObjectKind::Lancer, at, south), FRAME_MARGIN);
        assert_eq!(corners.len(), 24);
        let (cos, sin) = (15_f32.to_radians().cos(), 15_f32.to_radians().sin());
        let pushed = |tan: f32| FRAME_MARGIN * (1.0 + tan * tan).sqrt();
        let along = 42.0 + pushed((42.0 - 42.0 * cos) / (30.0 * sin));
        let across = 30.0 + pushed((30.0 - 30.0 * cos) / (42.0 * sin));
        let reach = |dir: Vec2| (corners.iter()).fold(f32::MIN, |most, &c| most.max((c - at).dot(dir)));
        for (dir, expected) in [
            (Vec2::Y, along),
            (-Vec2::Y, along),
            (Vec2::X, across),
            (-Vec2::X, across),
        ] {
            assert!((reach(dir) - expected).abs() < 1e-3, "{dir}: {} {expected}", reach(dir));
        }
    }

    #[test]
    fn each_status_has_its_colour() {
        let mut mover = Mover::default();
        assert_eq!(status_color(&mover, 5), None, "idle");
        mover.go_to(MoveGoal::Point(SimVec2::ONE), None, 5);
        mover.follow(vec![SimVec2::ZERO, SimVec2::ONE], SimVec2::ONE, 0);
        assert_eq!(status_color(&mover, 6), Some(MOVING));
        assert_eq!(status_color(&mover, 5 + HALF_STUCK_TICKS), Some(HELD_UP));
        mover.finish(MoveStatus::Failed);
        assert_eq!(status_color(&mover, 40), Some(FAILED));
        mover.finish(MoveStatus::Arrived);
        assert_eq!(status_color(&mover, 40), Some(ARRIVED));
        mover.stop();
        assert_eq!(status_color(&mover, 40), None);
    }
}

#[cfg(test)]
mod mesh_z_tests {
    #[test]
    fn the_mesh_sorts_over_the_air_band() {
        assert!(super::mesh_z() > crate::coords::air_top_z());
    }
}
