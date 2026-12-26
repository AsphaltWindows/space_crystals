//! The Robo Portal's machines fly corner first (`factions/colonists/units/drone.md > Silhouette`), and the selection
//! goes by their diamonds: a click in a corner of the box around a Drone's diamond misses it, one on its leading
//! corner picks it, and its selection marker is a diamond around its own, which turns with it.

use bevy::mesh::VertexAttributeValues;
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{Command, Faction, OrderKind, PlayerCommand, Target};
use space_crystals::coords::facing_to_rotation;
use space_crystals::object_render::ObjectVisuals;
use space_crystals::selection::markers::SelectionMarkers;
use space_crystals::sim_driver::PendingCommands;

use super::*;

const P1: PlayerId = PlayerId(1);
/// Player 1's Drone, facing east where it is spawned, mid-screen; the map is flat, so it is drawn there.
const DRONE: u32 = 1;
const DRONE_AT: Vec2 = Vec2::new(1600.0, 900.0);
/// Half a 36 su square's diagonal: how far each corner of the Drone's diamond is from its centre.
const CORNER: f32 = sc_sim::Footprint::diamond_half(36.0);

/// A flat 64 × 48 map with player 1's [`DRONE`] and an Egress Node each for player 1 and player 2, both Colonists.
fn drone_game() -> App {
    let tile = |x, y| SpawnAt::Tile(TilePos::new(x, y));
    let scenario = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Colonists)
        .spawn(ObjectKind::Drone, Some(P1), SpawnAt::Point(DRONE_AT))
        .spawn(ObjectKind::EgressNode, Some(P1), tile(12, 9))
        .spawn(ObjectKind::EgressNode, Some(PlayerId(2)), tile(56, 40))
        .build();
    game_of(scenario, true)
}

/// A click 17 su east and 17 south of the Drone's centre is inside its 36 su square's box and the box around its
/// diamond, but 6 su off the diamond (`|x| + |y| = 34` against its 25.46), beyond the 4 su of slop: it selects
/// nothing. One 23 su east, on its leading corner and outside the square's box, selects it.
#[test]
fn a_click_in_a_corner_of_the_box_around_a_drone_s_diamond_misses_it() {
    let mut app = drone_game();
    click(&mut app, DRONE_AT + Vec2::new(17.0, 17.0), &[]);
    assert_eq!(selected(&app), Vec::<u32>::new(), "off the diamond");
    pause(&mut app);
    click(&mut app, DRONE_AT + Vec2::new(23.0, 0.0), &[]);
    assert_eq!(selected(&app), vec![DRONE], "on its leading corner");
}

/// The corners' `|x| + |y|` of the mesh of the Drone's selection marker, rounded to 0.01 su, sorted, and its
/// rotation.
fn marker(app: &App) -> (Vec<i32>, Quat) {
    let entity = app.world().resource::<SelectionMarkers>().by_id[&ObjectId(DRONE)];
    let handle = &app.world().get::<Mesh2d>(entity).expect("a mesh").0;
    let mesh = app.world().resource::<Assets<Mesh>>().get(handle).unwrap();
    let Some(VertexAttributeValues::Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        panic!("a 2D mesh has positions");
    };
    let mut out: Vec<i32> = (positions.iter())
        .map(|p| ((p[0].abs() + p[1].abs()) * 100.0).round() as i32)
        .collect();
    out.sort_unstable();
    out.dedup();
    (out, app.world().get::<Transform>(entity).unwrap().rotation)
}

/// Selected, the Drone is marked by a diamond around its own, as far outside its sides as a ring is outside a
/// unit's corners (4 su, then the 3 su band of the ActiveGroup): its inner edge `4 √2` su beyond the Drone's
/// corners, its outer edge `7 √2`, its corners along the Drone's axes. Sent north-east, the marker turns with the
/// Drone's body, to −45°.
#[test]
fn a_selected_drone_s_marker_is_a_diamond_that_turns_with_it() {
    let mut app = drone_game();
    click(&mut app, DRONE_AT, &[]);
    assert_eq!(selected(&app), vec![DRONE]);
    app.update();
    let (edges, rotation) = marker(&app);
    let at = |r: f32| (r * 100.0).round() as i32;
    let (inner, outer) = (at(CORNER + 4.0 * 2.0_f32.sqrt()), at(CORNER + 7.0 * 2.0_f32.sqrt()));
    assert!(
        edges.iter().all(|&e| (e - inner).abs() <= 1 || (e - outer).abs() <= 1),
        "{edges:?}: {inner}, {outer}"
    );
    assert!(edges.iter().any(|&e| (e - inner).abs() <= 1) && edges.iter().any(|&e| (e - outer).abs() <= 1));
    assert!(rotation.angle_between(Quat::IDENTITY) < 1e-4, "facing east: {rotation}");
    let go = PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![ObjectId(DRONE)],
            kind: OrderKind::Move(Target::Point(DRONE_AT + Vec2::new(300.0, -300.0))),
            queue: false,
        },
    };
    app.world_mut().resource_mut::<PendingCommands>().0.push(go);
    updates(&mut app, 8);
    let (_, rotation) = marker(&app);
    let north_east = facing_to_rotation(-std::f32::consts::FRAC_PI_4);
    // Within 0.01 rad of it, the steering's last correction.
    assert!(
        rotation.angle_between(north_east) < 0.01,
        "turned to the north-east: {rotation}"
    );
    let visual = app.world().resource::<ObjectVisuals>().by_id[&ObjectId(DRONE)];
    let body = app.world().get::<Transform>(visual).unwrap().rotation;
    assert!(
        rotation.angle_between(body) < 1e-4,
        "as its body: {rotation} and {body}"
    );
}
