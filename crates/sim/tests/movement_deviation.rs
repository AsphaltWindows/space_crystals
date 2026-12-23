//! A unit that strays from its leg (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4):
//! within the tolerance it plans nothing; farther but within 1 grid unit of its route, with a clear line from its
//! centre, it rejoins its route further ahead, with no path search; beyond 1 grid unit, or with that line cut, it plans
//! a new path at once. The scenes here are the ones the sim's own movement can stage: jostled units in crowds, a unit
//! stepping round a group to a clear lane (`movement/collide/lanes.rs`), and vehicles turning on waypoints along the
//! arcs their own steering drives (`movement::turns`), which keep them on their route. A unit pushed behind the end of
//! a wall can't be staged by a push of the sim's (a teleport plans again by its own rule), nor a vehicle pushed a grid
//! unit off its route (units that meet stop or slide, they don't shove one another that far), so the checks that need
//! one are the lib tests of `paths/checks/tests.rs`.

use sc_sim::defs::MovementModel;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{MOVEMENT_MODELS, MoveStatus, ObjectId, ObjectKind};

use crate::unit_moves::{OPEN, P1, PK, move_to, mover, v};

/// The distance from the unit's position to the line of its current leg (square to it), as the check measures it.
fn deviation(t: &TestSim, id: u32) -> Option<f32> {
    let m = mover(t, id);
    let pos = t.sim().object(ObjectId(id))?.pos;
    let to = *m.path.get(usize::from(m.next))?;
    let line = to - m.leg_start;
    Some(if line.length() < 1e-3 {
        pos.distance(to)
    } else {
        (pos - m.leg_start).perp_dot(line / line.length()).abs()
    })
}

/// Two groups of 8 Peacekeepers cross the open ground head on, in tight blocks, each ordered to the far side: they
/// jostle one another sideways on the way. Until the first arrives, none plans a new path because of its deviation, and
/// some stray farther than the tolerance from their legs (so that the scene tests something).
#[test]
fn units_jostled_in_a_crossing_crowd_keep_walking_their_lines_with_no_deviation_repath() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    let (mut east, mut west) = (Vec::new(), Vec::new());
    for i in 0..8u32 {
        let (col, row) = (i % 2, i / 2);
        t.spawn_unit_at(1, PK, P1, v(100.0 + 30.0 * col as f32, 330.0 + 30.0 * row as f32));
        east.push(ObjectId(i + 1));
        t.spawn_unit_at(1, PK, P1, v(900.0 - 30.0 * col as f32, 340.0 + 30.0 * row as f32));
        west.push(ObjectId(i + 9));
    }
    t.order_at(2, P1, &east, move_to(v(900.0, 380.0)), false);
    t.order_at(2, P1, &west, move_to(v(100.0, 380.0)), false);
    let (mut repaths, mut strayed) = (0, 0.0f32);
    for tick in 0..1200 {
        t.step();
        // The crossing is over and the first unit stands at its goal: from there the arrivals pile up on the goal
        // and push one another farther than 1 grid unit, which the rule counts as straying.
        if (1..=16).any(|id| mover(&t, id).status == MoveStatus::Arrived) {
            assert_eq!(repaths, 0, "tick {tick}: deviation re-paths before the first arrival");
            assert!(strayed > 8.0, "the crowd jostled them off their lines: {strayed:.1} su");
            return;
        }
        repaths += t.sim().move_counters().deviations.repaths();
        for id in 1..=16 {
            strayed = strayed.max(deviation(&t, id).unwrap_or(0.0));
        }
    }
    panic!("none arrived: {repaths} deviation re-paths");
}

/// A group of 16 Peacekeepers in a tight block ordered across the open ground: the units jostled in the block keep
/// walking their lines, with no re-path of the deviation check, and all arrive.
#[test]
fn a_tight_group_move_plans_no_path_for_deviation() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    let ids: Vec<ObjectId> = (1..=16).map(ObjectId).collect();
    for i in 0..16u32 {
        t.spawn_unit_at(
            1,
            PK,
            P1,
            v(100.0 + 26.0 * (i % 4) as f32, 300.0 + 26.0 * (i / 4) as f32),
        );
    }
    t.order_at(2, P1, &ids, move_to(v(900.0, 380.0)), false);
    let mut repaths = 0;
    for tick in 0..1200 {
        t.step();
        repaths += t.sim().move_counters().deviations.repaths();
        if (1..=16).all(|id| mover(&t, id).status == MoveStatus::Arrived) {
            assert_eq!(repaths, 0, "tick {tick}: deviation re-paths");
            return;
        }
    }
    panic!("not all arrived: {repaths} deviation re-paths");
}

/// A Peacekeeper crosses the open ground past a small idle group, two Peacekeepers standing just off its line, 6 and
/// 30 su to one side: the nearest clear lane is 20 su to its other side, near enough to walk round an idle group
/// (`movement/collide/lanes.rs`), and it steps over to it. More than the tolerance off its route and less than a grid
/// unit, it rejoins its route further ahead, with no path search, and is back on its line once past the group.
#[test]
fn a_unit_passing_a_small_idle_group_steps_aside_and_rejoins_its_route_beyond_it_with_no_search() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, PK, P1, v(100.0, 384.0));
    for y in [390.0, 414.0] {
        t.spawn_unit_at(1, PK, P1, v(500.0, y));
    }
    t.order_at(2, P1, &[ObjectId(1)], move_to(v(900.0, 384.0)), false);
    let (mut rejoins, mut repaths, mut searches, mut off, mut back) = (0, 0, 0, 0.0f32, false);
    for tick in 0..3000 {
        let had_path = t
            .sim()
            .object(ObjectId(1))
            .and_then(|o| o.mover.as_ref())
            .is_some_and(|m| !m.path.is_empty());
        t.step();
        let deviations = t.sim().move_counters().deviations;
        rejoins += deviations.rejoins.iter().sum::<u32>();
        repaths += deviations.repaths();
        if had_path {
            searches += t.sim().nav_counters().searches;
        }
        let pos = t.sim().object(ObjectId(1)).expect("the unit").pos;
        off = off.max((pos.y - 384.0).abs());
        // Past the group (its far side at x = 512, and the unit's half, 12 su) and well short of the goal.
        back |= (536.0..800.0).contains(&pos.x) && (pos.y - 384.0).abs() <= 8.0;
        if mover(&t, 1).status == MoveStatus::Arrived {
            assert!(rejoins > 0, "tick {tick}: it rejoined its route");
            assert_eq!(
                (repaths, searches),
                (0, 0),
                "tick {tick}: deviation re-paths and searches"
            );
            assert!(
                off > 8.0 && off < 64.0,
                "it stepped aside, less than a grid unit: {off:.1} su"
            );
            assert!(back, "back on its line past the group");
            return;
        }
    }
    panic!("it never arrived: {rejoins} rejoins, {repaths} deviation re-paths, {off:.1} su off");
}

/// A Peacekeeper crosses the open ground towards a wide block of Peacekeepers walking the other way, 5 abreast and
/// touching, 3 rows deep, its line 8 su to one side of the block's middle. Each of them closes a lane 26 su to either
/// side of it to the unit (their two halves and the margin), so together they close 74 su to either side of the
/// block's middle, and touching, they can't part: the nearest clear lane is 66 su to the unit's other side, within
/// reach of oncoming units (`movement/collide/lanes.rs`), and it steps over to it, rejoining its route further ahead
/// as it goes. Once it is more than 1 grid unit from its planned route, it plans a new path from where it stands.
#[test]
fn a_unit_shifted_more_than_a_grid_unit_aside_by_a_wide_oncoming_group_plans_a_new_path() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, PK, P1, v(100.0, 384.0));
    let lines: Vec<(f32, f32)> = (0..15u32)
        .map(|i| (700.0 + 30.0 * (i / 5) as f32, 344.0 + 24.0 * (i % 5) as f32))
        .collect();
    for &(x, y) in &lines {
        t.spawn_unit_at(1, PK, P1, v(x, y));
    }
    t.order_at(2, P1, &[ObjectId(1)], move_to(v(900.0, 384.0)), false);
    for (id, &(_, y)) in (2..).zip(&lines) {
        t.order_at(2, P1, &[ObjectId(id)], move_to(v(100.0, y)), false);
    }
    let stride = MOVEMENT_MODELS
        .iter()
        .position(|&m| m == MovementModel::Stride)
        .unwrap();
    let (mut rejoined, mut off, mut start) = (false, 0.0f32, None);
    for tick in 0..2000 {
        t.step();
        let deviations = t.sim().move_counters().deviations;
        let pos = t.sim().object(ObjectId(1)).expect("the unit").pos;
        let m = mover(&t, 1);
        assert!(
            m.status != MoveStatus::Arrived,
            "it arrived with no new path, {off:.1} su off at most"
        );
        // A new path starts where the unit stands; a rejoin keeps the path's start.
        let first = m.path.first().copied();
        if start.is_some() && first != start {
            assert!(
                deviations.repaths_far[stride] > 0,
                "tick {tick}: a new path of another cause, {off:.1} su off"
            );
            assert!(off > 64.0, "tick {tick}: a new path at {off:.1} su from its route");
            assert!(rejoined, "it rejoined its route on the way out");
            return;
        }
        rejoined |= m.rejoin.is_some();
        off = off.max((pos.y - 384.0).abs());
        start = first;
    }
    panic!("no new path: {off:.1} su off at most");
}

/// What a vehicle's move came to ([`drives`]): the turns given waypoints along their arc, at corners where it first
/// tried them or later along the leg, onto a leg handed it and onto a leg its steering cut short; its rejoins and
/// deviation re-paths.
#[derive(Debug, Default)]
struct Drive {
    turns: u32,
    onto: u32,
    cut: u32,
    rejoins: u32,
    repaths: u32,
}

/// Steps `t` until unit 1, of the movement model `model`, arrives, at most `ticks` ticks, and sums what its move came
/// to (it moves alone).
fn drives(t: &mut TestSim, model: MovementModel, ticks: u32) -> Drive {
    let at = MOVEMENT_MODELS.iter().position(|&m| m == model).unwrap();
    let mut drive = Drive::default();
    for tick in 0..ticks {
        t.step();
        let moves = t.sim().move_counters();
        let (turns, deviations) = (moves.turn_waypoints, moves.deviations);
        drive.turns += turns.begun[at] + turns.later[at];
        drive.onto += turns.first[at];
        drive.cut += turns.cut[at];
        drive.rejoins += deviations.rejoins[at];
        drive.repaths += deviations.repaths_far[at] + deviations.repaths_line_cut[at];
        if mover(t, 1).status == MoveStatus::Arrived {
            return drive;
        }
        assert!(tick + 1 < ticks, "it arrived within {ticks} ticks: {drive:?}");
    }
    drive
}

/// An Assault Bike on open ground, facing east, ordered to a point 512 su due south: its path's one leg lies square
/// to its facing, and it turns onto it on waypoints along the arc its turning circle gives from where it stands, about
/// 110° round (`movement::turns`), rather than turning off a leg that points away from it. It drives that arc and the
/// leg after it with no rejoin and no new path.
#[test]
fn a_bike_ordered_square_to_its_facing_drives_the_arc_of_its_turn_with_no_rejoin_and_no_new_path() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, ObjectKind::AssaultBike, P1, v(200.0, 160.0));
    t.step();
    let facing = t.sim().object(ObjectId(1)).expect("the Bike").facing;
    assert!(facing.abs() < 1e-3, "it faces east: {facing}");
    t.order_at(2, P1, &[ObjectId(1)], move_to(v(200.0, 672.0)), false);
    let drive = drives(&mut t, MovementModel::FixedTurnRadius, 600);
    assert!(drive.onto >= 1, "{drive:?}");
    assert_eq!((drive.rejoins, drive.repaths), (0, 0), "{drive:?}");
}

/// 20 × 12 tiles, a cliff two tiles deep across the west of rows 4 and 5, up to column 11.
const WALL: &str = "
....................
....................
....................
....................
cccccccccccc........
cccccccccccc........
....................
....................
....................
....................
....................
....................
";

/// A Hand of Heaven north of [`WALL`], ordered to a point south of it: its path runs east along the wall, turns south
/// round its end and west along its far side, two right turns. It comes to the first at speed, braked to its corner
/// choice, and turns it on waypoints along the arc of the speed it keeps (`movement::turns`). The second its staggered
/// check cuts, steering it straight for its goal from where it stands (`paths::checks`): it turns onto that leg on
/// waypoints along its arc as well. No rejoin and no new path.
#[test]
fn a_hand_of_heaven_rounding_a_wall_s_end_at_speed_turns_on_its_arcs_with_no_rejoin_and_no_new_path() {
    let mut t = ScenarioBuilder::new(WALL).start();
    t.spawn_unit_at(1, ObjectKind::HandOfHeaven, P1, v(160.0, 160.0));
    t.order_at(2, P1, &[ObjectId(1)], move_to(v(160.0, 544.0)), false);
    let drive = drives(&mut t, MovementModel::SpeedTurnRadius, 2000);
    assert!(drive.turns >= 1 && drive.turns + drive.cut >= 2, "{drive:?}");
    assert_eq!((drive.rejoins, drive.repaths), (0, 0), "{drive:?}");
}

/// 24 × 12 tiles, a cliff down column 6 from the top to row 6 and one up column 15 from the bottom to row 5.
const S_BEND: &str = "
......c.................
......c.................
......c.................
......c.................
......c.................
......c........c........
......c........c........
...............c........
...............c........
...............c........
...............c........
...............c........
";

/// A Raptor ordered through [`S_BEND`]: its path turns south round the foot of the first cliff and north round the
/// head of the second, an S. It turns both on waypoints along its turning circle, begun where the arc clears the cliff
/// it rounds (`movement::turns`), with no rejoin and no new path.
#[test]
fn a_raptor_driving_an_s_bend_turns_on_its_arcs_with_no_rejoin_and_no_new_path() {
    let mut t = ScenarioBuilder::new(S_BEND).start();
    t.spawn_unit_at(1, ObjectKind::Raptor, P1, v(160.0, 160.0));
    t.order_at(2, P1, &[ObjectId(1)], move_to(v(1376.0, 608.0)), false);
    let drive = drives(&mut t, MovementModel::FixedTurnRadius, 2000);
    assert!(drive.turns >= 2, "{drive:?}");
    assert_eq!((drive.rejoins, drive.repaths), (0, 0), "{drive:?}");
}
