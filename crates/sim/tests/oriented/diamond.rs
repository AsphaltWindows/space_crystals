//! The Robo Portal's machines fly corner first (`factions/colonists/units/drone.md > Silhouette`,
//! `factions/colonists/units/observer.md > Placeholder stats`, `factions/colonists/units/transporter.md > Placeholder
//! stats`): a square Silhouette turned 45° to the facing, a diamond whose corner leads. The Drone's, 36 su a side,
//! is 50.9 su along and across going straight and lies along the axes going north-east; it goes through a one-tile
//! gap between two buildings. The Observer's is the Drone's, the Transporter's 48 su a side, 67.9 along; each keeps
//! the square's area, so its FullArmor. The Drone meets a wall with its diamond, not the box around it: the sim's unit
//! tests (`movement/space/tests.rs`).

use sc_sim::combat::full_armor;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{MoveStatus, ObjectId, ObjectKind, OrderKind, Shape, SpawnAt, Target, TilePos, Vec2};

use super::P1;

const DRONE: ObjectId = ObjectId(1);
/// Half a 36 su square's diagonal, `18 √2`: how far each corner of the Drone's diamond is from its centre.
const DRONE_CORNER: f32 = sc_sim::Footprint::diamond_half(36.0);

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

/// Unit 1 sent to `goal`, stepped until it arrives (at most `ticks` ticks), every step checked by `each`.
fn run_to(t: &mut TestSim, goal: Vec2, ticks: u32, mut each: impl FnMut(&TestSim)) {
    let at = t.sim().tick() + 1;
    t.order_at(at, P1, &[DRONE], OrderKind::Move(Target::Point(goal)), false);
    t.step();
    while t.status(1) != MoveStatus::Arrived {
        t.step();
        each(t);
        assert!(
            t.sim().tick() < at + ticks,
            "arrives in {ticks} ticks: {:?}\n{}",
            t.mover(1),
            t.ascii(None)
        );
    }
    assert_eq!(t.pos(1), goal);
}

/// The corners of `shape` less its centre, rounded to 0.01 su and sorted.
fn corners(shape: &Shape) -> Vec<(i32, i32)> {
    let mut corners: Vec<(i32, i32)> = (shape.corners())
        .map(|c| c - shape.centre())
        .map(|c| ((c.x * 100.0).round() as i32, (c.y * 100.0).round() as i32))
        .collect();
    corners.sort_unstable();
    corners
}

/// A diamond's corners, `r` from its centre along the axes, as [`corners`] gives them.
fn diamond(r: f32) -> Vec<(i32, i32)> {
    let r = (r * 100.0).round() as i32;
    let mut corners = vec![(r, 0), (0, r), (-r, 0), (0, -r)];
    corners.sort_unstable();
    corners
}

/// A Drone going east leads with a corner: its corners are 25.46 su east, west, north and south of its centre, its
/// shape 50.9 su along and across. Sent north-east, it turns with the facing: its sides lie along the axes, the
/// 36 su square, and its box is 36 su both ways.
#[test]
fn a_drone_leads_with_a_corner_and_turns_with_its_facing() {
    let mut t = ScenarioBuilder::new(&flat(24, 24))
        .spawn(ObjectKind::Drone, Some(P1), SpawnAt::Point(Vec2::new(200.0, 1200.0)))
        .start();
    run_to(&mut t, Vec2::new(700.0, 1200.0), 200, |_| ());
    let drone = t.sim().object(DRONE).unwrap();
    assert_eq!(drone.facing, 0.0, "facing east");
    let east = Shape::of(drone);
    assert_eq!(corners(&east), diamond(DRONE_CORNER), "a corner leading east");
    assert!(east.covers(drone.pos + Vec2::new(DRONE_CORNER - 0.01, 0.0)));
    assert!(
        (east.bound_half() * 2.0 - Vec2::splat(50.91)).abs().max_element() < 0.01,
        "{:?}",
        east.bound_half()
    );
    run_to(&mut t, Vec2::new(1100.0, 800.0), 300, |_| ());
    let drone = t.sim().object(DRONE).unwrap();
    // Within 0.01 rad of it, the steering's last correction: its corners within 0.26 su of the square's.
    assert!(
        (drone.facing + core::f32::consts::FRAC_PI_4).abs() < 0.01,
        "facing north-east: {}",
        drone.facing
    );
    let north_east = Shape::of(drone);
    let mut square = vec![(1800, 1800), (1800, -1800), (-1800, 1800), (-1800, -1800)];
    square.sort_unstable();
    let off = |a: &[(i32, i32)], b: &[(i32, i32)]| {
        (a.iter().zip(b))
            .map(|(p, q)| (p.0 - q.0).abs().max((p.1 - q.1).abs()))
            .max()
    };
    assert!(
        off(&corners(&north_east), &square) <= Some(26),
        "its sides along the axes: {:?}",
        corners(&north_east)
    );
    assert!((north_east.bound_half() - Vec2::splat(18.0)).abs().max_element() < 0.26);
}

/// `systems/units.md > UnitCollision > Ground Collision`: a Drone goes through a gap one tile wide between two
/// Grease Pits, wall on either side of them, its diamond 50.9 su across in the 64 su gap, touching nothing.
#[test]
fn a_drone_goes_through_a_one_tile_gap_between_two_buildings() {
    // Tile column 12, rows 6 and 7, between a Grease Pit on tiles (10, 6) to (11, 7) and one on (13, 6) to (14, 7).
    let map = (0..16)
        .map(|y| {
            (0..24).map(move |x| {
                if (6..8).contains(&y) && !(10..15).contains(&x) {
                    'M'
                } else {
                    '.'
                }
            })
        })
        .map(|row| row.collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    let mut t = ScenarioBuilder::new(&map)
        .spawn(ObjectKind::Drone, Some(P1), SpawnAt::Point(Vec2::new(800.0, 150.0)))
        .spawn(ObjectKind::GreasePit, Some(P1), SpawnAt::Tile(TilePos::new(10, 6)))
        .spawn(ObjectKind::GreasePit, Some(P1), SpawnAt::Tile(TilePos::new(13, 6)))
        .start();
    let (mut passed, mut touched) = (false, 0);
    run_to(&mut t, Vec2::new(800.0, 900.0), 400, |t| {
        let p = t.pos(1);
        passed |= (768.0..=832.0).contains(&p.x) && (384.0..=512.0).contains(&p.y);
        touched += u32::from(t.mover(1).pressed);
    });
    assert!(passed, "through the gap");
    assert_eq!(touched, 0, "touching nothing");
}

/// The Observer's shape is the Drone's diamond and the Transporter's a 48 su square's, its corners 33.94 su from its
/// centre, 67.9 su along going straight. Each keeps its square's area, 1296 and 2304 su², so its FullArmor (its
/// shape's own area a little more, its corners rounded up to a 256th of a space unit, `Footprint::diamond_half`).
#[test]
fn the_observer_and_the_transporter_are_diamonds_with_their_squares_area() {
    let at = Vec2::new(500.0, 500.0);
    let observer = Shape::silhouette(ObjectKind::Observer, at, 0.0);
    assert_eq!(corners(&observer), diamond(DRONE_CORNER));
    let transporter = Shape::silhouette(ObjectKind::Transporter, at, 0.0);
    assert_eq!(corners(&transporter), diamond(24.0 * 2.0_f32.sqrt()));
    assert!((transporter.bound_half().x * 2.0 - 67.88).abs() < 0.01);
    for (kind, side) in [
        (ObjectKind::Drone, 36.0),
        (ObjectKind::Observer, 36.0),
        (ObjectKind::Transporter, 48.0),
    ] {
        let def = kind.def();
        assert_eq!(def.area(), side * side, "{kind:?}");
        let shape = Shape::silhouette(kind, at, 0.3);
        assert!((shape.area() - side * side).abs() < 0.2, "{kind:?}: {}", shape.area());
        assert_eq!(full_armor(1.0, def.area()), full_armor(1.0, side * side), "{kind:?}");
    }
}
