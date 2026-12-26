//! Tight spots (`systems/units.md > SpeedTurnRadiusMovement`, Tracked pathfinding approach;
//! `movement/tracked/tight.rs`): each corner checked with the Hand of Heaven's Silhouette before it drives its path,
//! a manoeuvre where neither its arc nor its spin fits, a corner closed to it where none exists.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{MoveStatus, ObjectKind, SpawnAt, Vec2};

use super::{HAND, P1, done, gap_to_walls, mountains, move_to};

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

/// What a drive of unit 1 came to ([`drive`]).
#[derive(Debug, Default)]
struct Drive {
    /// Its turns cut short by the walls: each pushed clear or stopped at contact.
    blocked: u32,
    /// The manoeuvre searches of its tight-spot checks, and those that found one.
    searched: u32,
    found: u32,
    /// The most poses one search tried.
    nodes: u32,
    /// Its least gap to a wall.
    nearest: f32,
    /// The nearest it came to `near`, the point given to [`drive`].
    closest: f32,
    /// Whether it ever had a stop of a manoeuvre in its speed plan.
    stops: bool,
    ticks: u32,
}

/// Steps `t` until unit 1 has no move under way, at most `ticks` ticks, and sums what its drive came to.
fn drive(t: &mut TestSim, map: &str, near: Vec2, ticks: u32) -> Drive {
    let solid = mountains(map);
    let mut drive = Drive {
        nearest: f32::INFINITY,
        closest: f32::INFINITY,
        ..Drive::default()
    };
    while !done(t, 1) {
        t.step();
        let moves = t.sim().move_counters();
        drive.blocked += moves.blocked_turns;
        drive.searched += moves.tight_spots.searched;
        drive.found += moves.tight_spots.found;
        drive.nodes = drive.nodes.max(moves.tight_spots.most_nodes);
        drive.nearest = drive.nearest.min(gap_to_walls(t, 1, &solid));
        drive.closest = drive.closest.min(t.pos(1).distance(near));
        drive.stops |= t.mover(1).plan.contains(&sc_sim::Mover::STOP);
        drive.ticks += 1;
        assert!(
            drive.ticks < ticks,
            "{drive:?}\n{:?}\n{}",
            t.mover(1).path,
            t.ascii(Some(t.pos(1)))
        );
    }
    drive
}

/// A Hand of Heaven (128 × 68 su, its half diagonal 72 su) at an L-bend of a corridor two tiles (128 su) wide: at the
/// bend its path turns where neither the arc of its corner choice nor its spin fits. Its plan takes it round on a
/// manoeuvre of stops and spins and drives forwards that touches nothing, and it arrives with no turn cut short.
#[test]
fn round_a_bend_too_narrow_to_spin_in_a_manoeuvre_takes_it_with_no_blocked_turn() {
    let map = BEND.join("\n");
    let mut t = ScenarioBuilder::new(&map)
        .spawn(HAND, Some(P1), SpawnAt::Point(Vec2::new(160.0, 128.0)))
        .start();
    let goal = Vec2::new(512.0, 576.0);
    move_to(&mut t, 1, &[1], goal);
    let drive = drive(&mut t, &map, goal, 2000);
    println!("{drive:?}\n{:?}", t.mover(1).path);
    assert_eq!((t.status(1), t.pos(1)), (MoveStatus::Arrived, goal));
    assert!(drive.found >= 1, "{drive:?}");
    assert_eq!(drive.blocked, 0, "{drive:?}");
    assert!(drive.nearest > 0.0, "{drive:?}");
}

const RIG: ObjectKind = ObjectKind::ArtilleryRig;

/// A room (columns 1 to 6) with a corridor two tiles wide out of its east side (rows 4 and 5) that bends south at its
/// square on columns 13 and 14 into a hall (columns 10 to 18, rows 12 to 25); the room also goes on south, down to a
/// passage four tiles wide (rows 26 to 29) into the hall from below: the longer way round.
fn fork(long_way: bool) -> String {
    let mut rows = vec!["M".repeat(22)];
    rows.extend(["M......MMMMMMMMMMMMMMM"; 3].map(String::from));
    rows.extend(["M..............MMMMMMM"; 2].map(String::from));
    rows.extend(["M......MMMMMM..MMMMMMM"; 6].map(String::from));
    rows.extend(["M......MMM.........MMM"; 14].map(String::from));
    let below = if long_way {
        "M..................MMM"
    } else {
        "MMMMMMMMMMMMMMMMMMMMMM"
    };
    rows.extend([below; 4].map(String::from));
    rows.push("M".repeat(22));
    rows.join("\n")
}

/// The bend's square: columns 13 and 14, rows 4 and 5.
const BEND_SQUARE: Vec2 = Vec2::new(896.0, 320.0);

/// An Artillery Rig (184 × 120 su) sent from the room into the hall: its shortest route turns at the bend of the
/// corridor two tiles wide, where neither its arc nor its spin fits and no manoeuvre gets it round (its half diagonal
/// is 110 su, and turning a body 120 su wide round a right angle of two such corridors leaves room for one 122 su long
/// at most). That corner is closed to it, and the route searched again: it drives the longer way round, down the room
/// and along the passage below, and never enters the corridor.
#[test]
fn a_bend_no_manoeuvre_gets_round_is_closed_and_it_takes_the_longer_way_round() {
    let map = fork(true);
    let mut t = ScenarioBuilder::new(&map)
        .spawn(RIG, Some(P1), SpawnAt::Point(Vec2::new(192.0, 320.0)))
        .start();
    let goal = Vec2::new(896.0, 1088.0);
    move_to(&mut t, 1, &[1], goal);
    let drive = drive(&mut t, &map, BEND_SQUARE, 3000);
    println!("the longer way round: {drive:?}");
    assert_eq!((t.status(1), t.pos(1)), (MoveStatus::Arrived, goal));
    // Its centre never nearer the bend's square than it is from the room or the hall.
    assert!(drive.closest > 500.0, "it never entered the corridor: {drive:?}");
}

/// The same with no way round: the hall is reached by the corridor alone. With its bend closed no route is left, and
/// the Rig stops short of it, its path ending a Silhouette's length short of the closed corner, measured back along
/// it, in the corridor it can't turn round in (the player backs it out with Reverse). Told to go into the bend
/// itself, its front up to the bend's far side, it drives in: that place is where it was told to go.
#[test]
fn with_the_closed_bend_its_only_way_it_stops_short_and_told_to_go_into_the_bend_it_drives_in() {
    let map = fork(false);
    let start = Vec2::new(192.0, 320.0);
    let mut t = ScenarioBuilder::new(&map)
        .spawn(RIG, Some(P1), SpawnAt::Point(start))
        .start();
    move_to(&mut t, 1, &[1], Vec2::new(896.0, 1088.0));
    let short_of = drive(&mut t, &map, BEND_SQUARE, 2000);
    let (at, front) = (t.pos(1), t.pos(1).x + 92.0);
    println!("stopped at {at}: {short_of:?}");
    assert_eq!((t.status(1), at.y), (MoveStatus::Arrived, 320.0));
    // Its front short of the bend's square (columns 13 and 14), in the corridor's last tile before it.
    assert!((768.0..=832.0).contains(&front), "it stopped short of the bend: {at}");
    assert_eq!(short_of.blocked, 0, "{short_of:?}");

    // Its front 4 su short of the bend's far side (x = 960).
    let into = Vec2::new(864.0, 320.0);
    let mut t = ScenarioBuilder::new(&map)
        .spawn(RIG, Some(P1), SpawnAt::Point(start))
        .start();
    move_to(&mut t, 1, &[1], into);
    let drove_in = drive(&mut t, &map, BEND_SQUARE, 2000);
    assert_eq!((t.status(1), t.pos(1)), (MoveStatus::Arrived, into));
    assert_eq!(drove_in.blocked, 0, "{drove_in:?}");
}

/// A corner with room for an arc is driven as the corner choice has it: at the bend of a corridor three tiles wide
/// the Hand of Heaven's arc fits, so no manoeuvre is searched for, its speed plan has no stop, and it takes the bend
/// on its arc, with no turn cut short
/// (`corners::it_takes_a_right_angled_bend_of_a_corridor_without_touching_the_walls`).
#[test]
fn a_corner_with_room_for_an_arc_is_driven_as_the_corner_choice_has_it() {
    let map = [
        "MMMMMMMMMMMMMM",
        "MMMMMMMMMM...M",
        "MMMMMMMMMM...M",
        "MMMMMMMMMM...M",
        "MMMMMMMMMM...M",
        "MMMMMMMMMM...M",
        "MMMMMMMMMM...M",
        "MMMMMMMMMM...M",
        "MMMMMMMMMM...M",
        "M............M",
        "M............M",
        "M............M",
        "MMMMMMMMMMMMMM",
    ]
    .join("\n");
    let mut t = ScenarioBuilder::new(&map)
        .spawn(HAND, Some(P1), SpawnAt::Point(Vec2::new(160.0, 672.0)))
        .start();
    let goal = Vec2::new(736.0, 160.0);
    move_to(&mut t, 1, &[1], goal);
    let drive = drive(&mut t, &map, goal, 1000);
    println!("{drive:?}");
    assert_eq!((t.status(1), t.pos(1)), (MoveStatus::Arrived, goal));
    assert_eq!((drive.searched, drive.stops, drive.blocked), (0, false, 0), "{drive:?}");
    assert!(drive.nearest > 0.0, "{drive:?}");
}
