//! The tight-spot check on its own, without a game: the Hand of Heaven's corners on small maps of mountains. Driven in
//! a game: `crates/sim/tests/tracked/tight.rs`.

use super::*;
use crate::defs::{ContactStep, ObjectKind};
use crate::ids::ObjectId;
use crate::map::Map;
use crate::movement::space::{Body, Oriented};
use crate::nav::{NavClass, NavRules};

/// The grid of the ASCII map `rows`, `M` a mountain, for a unit of size class `size`.
fn grid(rows: &[&str], size: u8) -> NavGrid {
    let map = Map::from_ascii(&rows.join("\n")).unwrap();
    NavGrid::build(&map, NavClass::Ground, size, &[], NavRules::default())
}

/// The Hand of Heaven's model, at rest on a forward leg.
fn hand() -> Tracked {
    let movement = ObjectKind::HandOfHeaven.def().unit.as_ref().expect("a unit").movement;
    Tracked::of(&movement, &Mover::default()).expect("a tracked unit")
}

/// Runs `f` on the World of a Hand of Heaven alone on `grid`.
fn alone<R>(grid: &NavGrid, f: impl FnOnce(&World) -> R) -> R {
    let def = ObjectKind::HandOfHeaven.def();
    let oriented = Oriented::of(def, def.half_extents().expect("a unit"), 0.0);
    let body = Body {
        id: ObjectId(1),
        owner: None,
        pos: Vec2::ZERO,
        half: oriented.bound_half(),
        oriented: Some(oriented),
        radius: None,
        velocity: Vec2::ZERO,
        heading: Vec2::ZERO,
        stationary: false,
        progress: None,
        arrived_with: None,
        yields: false,
        gathers: false,
        leads: true,
        leg_began: None,
        moved: 0,
        crushes: false,
        crushable: false,
    };
    let (mut counters, mut lanes) = (MoveCounters::default(), Vec::new());
    let world = World {
        grid: Some(grid),
        layer: None,
        bodies: core::slice::from_ref(&body),
        me: 0,
        contact: ContactStep::Sideways,
        door: None,
        lanes: &mut lanes,
        counters: &mut counters,
        mine: body,
    };
    f(&world)
}

/// An L-bend of a corridor two tiles (128 su) wide, east then south: its square at columns 7 and 8, rows 1 and 2.
const BEND: [&str; 12] = [
    "MMMMMMMMMMMM",
    "M........MMM",
    "M........MMM",
    "MMMMMMM..MMM",
    "MMMMMMM..MMM",
    "MMMMMMM..MMM",
    "MMMMMMM..MMM",
    "MMMMMMM..MMM",
    "MMMMMMM..MMM",
    "MMMMMMM..MMM",
    "MMMMMMM..MMM",
    "MMMMMMMMMMMM",
];

#[test]
fn in_the_open_a_right_angle_fits() {
    let row = ".".repeat(16);
    let rows = [row.as_str(); 16];
    let grid = grid(&rows, 2);
    let (tight, nodes) = alone(&grid, |world| {
        hand().tight(
            world,
            Vec2::new(128.0, 512.0),
            Vec2::new(512.0, 512.0),
            Vec2::new(512.0, 900.0),
        )
    });
    assert_eq!((tight, nodes), (Tight::Fits, 0));
}

#[test]
fn at_a_bend_two_tiles_wide_neither_its_arc_nor_its_spin_fits_and_a_manoeuvre_gets_it_round() {
    let grid = grid(&BEND, 2);
    let (corner, target) = (Vec2::new(512.0, 128.0), Vec2::new(512.0, 640.0));
    let (tight, nodes) = alone(&grid, |world| {
        hand().tight(world, Vec2::new(128.0, 128.0), corner, target)
    });
    println!("{tight:?} in {nodes} poses");
    assert!(matches!(tight, Tight::Manoeuvre(_)), "{tight:?}");
    assert!(nodes <= NODE_BUDGET);
}

/// A corridor two tiles (128 su) wide that bends three times, east, south, east and south: its bends' squares centred
/// on (512, 128), (512, 512) and (896, 512).
const ZIGZAG: [&str; 14] = [
    "MMMMMMMMMMMMMMMMMM",
    "M........MMMMMMMMM",
    "M........MMMMMMMMM",
    "MMMMMMM..MMMMMMMMM",
    "MMMMMMM..MMMMMMMMM",
    "MMMMMMM..MMMMMMMMM",
    "MMMMMMM..MMMMMMMMM",
    "MMMMMMM........MMM",
    "MMMMMMM........MMM",
    "MMMMMMMMMMMMM..MMM",
    "MMMMMMMMMMMMM..MMM",
    "MMMMMMMMMMMMM..MMM",
    "MMMMMMMMMMMMM..MMM",
    "MMMMMMMMMMMMMMMMMM",
];

/// The search's cost is bounded: down a corridor two tiles wide with three right-angled bends, none of which the
/// Hand of Heaven's arc or spin fits, each bend's search finds a manoeuvre within [`NODE_BUDGET`] poses, each from
/// where the manoeuvre before it ends.
#[test]
fn down_a_corridor_with_three_tight_bends_each_search_finds_its_manoeuvre_within_its_budget() {
    let grid = grid(&ZIGZAG, 2);
    let path = [
        Vec2::new(128.0, 128.0),
        Vec2::new(512.0, 128.0),
        Vec2::new(512.0, 512.0),
        Vec2::new(896.0, 512.0),
        Vec2::new(896.0, 768.0),
    ];
    let spots = alone(&grid, |world| hand().tight_spots(world, &path, 1, path[0]));
    println!("{spots:?}");
    assert_eq!(spots.closed, None, "{spots:?}");
    let corners: Vec<usize> = spots.manoeuvres.iter().map(|&(corner, _)| corner).collect();
    assert_eq!(corners, [1, 2, 3], "{spots:?}");
    assert_eq!(spots.searches.len(), 3, "{spots:?}");
    for &(found, nodes) in &spots.searches {
        assert!(found && nodes <= NODE_BUDGET, "{spots:?}");
    }
}

/// Each step of a manoeuvre is clear: from the point a length short of the bend's corner, the Hand of Heaven's
/// Silhouette at each stop, through each spin there, and along each drive to the next stop and on to the corridor
/// beyond, meets no mountain.
#[test]
fn every_stop_spin_and_drive_of_a_manoeuvre_is_clear() {
    let grid = grid(&BEND, 2);
    let (from, corner, target) = (
        Vec2::new(128.0, 128.0),
        Vec2::new(512.0, 128.0),
        Vec2::new(512.0, 640.0),
    );
    alone(&grid, |world| {
        let model = hand();
        let Tight::Manoeuvre(waypoints) = model.tight(world, from, corner, target).0 else {
            panic!("a manoeuvre");
        };
        let mut way = vec![from];
        way.extend(&waypoints);
        way.push(target);
        for leg in way.windows(3) {
            let (into, out) = (leg[1] - leg[0], leg[2] - leg[1]);
            let facing = math::vector_angle(into);
            let turn = math::wrap_angle(math::vector_angle(out) - facing);
            assert!(shape(world, leg[1], facing).clear_on(&grid), "{leg:?}");
            assert!(model.spin_fits(world, leg[1], facing, turn), "{leg:?}");
            assert!(model.line_clear(world, leg[0], leg[1]), "{leg:?}");
        }
        assert!(model.line_clear(world, way[way.len() - 2], target), "{way:?}");
    });
}
