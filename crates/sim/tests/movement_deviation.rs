//! A unit that strays from its leg (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4):
//! within the tolerance it plans nothing; farther but within 1 grid unit of its route, it plans its way back and
//! rejoins its route further ahead, with no new path; beyond 1 grid unit, or with no way back close by, it plans a new
//! path at once. The scenes here are mostly the ones the sim's own movement can stage: jostled units in crowds, a unit
//! stepping round a group to a clear lane (`movement/collide/lanes.rs`), and vehicles turning on waypoints along the
//! arcs their own steering drives (`movement::turns`), which keep them on their route. A push the sim's units don't
//! give (units that meet stop or slide; they don't shove one another far, nor round a building) is a test's shove
//! (`TestSim::shove`; a debug teleport plans again by its own rule): the design's way-back scenes. The checks on a
//! grid alone are the lib tests of `paths/checks/tests.rs`.

use sc_sim::defs::MovementModel;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{MOVEMENT_MODELS, MoveStatus, ObjectId, ObjectKind, OrderKind, SpawnAt, TilePos, Vec2, math};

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
/// jostle one another sideways on the way, and some stray farther than the tolerance from their legs (so that the scene
/// tests something). The blocks part round each other: a unit stepping to a lane clear of the oncoming block
/// (`docs/movement.md > 6.3`) goes more than a grid unit off its planned route, and plans a new path by the rule
/// (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4). Every unit arrives, by tick 269,
/// with 9 deviation re-paths, as measured, pinned with a margin at 12. The two blocks spawn a unit of each in turn: the
/// eastbound units are the odd ids, the westbound the even ones.
#[test]
fn units_jostled_in_a_crossing_crowd_all_arrive_with_few_deviation_repaths() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    let (mut east, mut west) = (Vec::new(), Vec::new());
    for i in 0..8u32 {
        let (col, row) = (i % 2, i / 2);
        t.spawn_unit_at(1, PK, P1, v(100.0 + 30.0 * col as f32, 330.0 + 30.0 * row as f32));
        east.push(ObjectId(2 * i + 1));
        t.spawn_unit_at(1, PK, P1, v(900.0 - 30.0 * col as f32, 340.0 + 30.0 * row as f32));
        west.push(ObjectId(2 * i + 2));
    }
    t.order_at(2, P1, &east, move_to(v(900.0, 380.0)), false);
    t.order_at(2, P1, &west, move_to(v(100.0, 380.0)), false);
    let (mut repaths, mut strayed) = (0, 0.0f32);
    let mut arrived = [false; 16];
    for _ in 0..400 {
        t.step();
        repaths += t.sim().move_counters().deviations.repaths();
        for id in 1..=16 {
            strayed = strayed.max(deviation(&t, id).unwrap_or(0.0));
            arrived[id as usize - 1] |= mover(&t, id).status == MoveStatus::Arrived;
        }
        if arrived.iter().all(|&a| a) {
            assert!(repaths <= 12, "tick {}: {repaths} deviation re-paths", t.sim().tick());
            assert!(strayed > 8.0, "the crowd jostled them off their lines: {strayed:.1} su");
            return;
        }
    }
    panic!("not all arrived by tick 400: {arrived:?}, {repaths} deviation re-paths");
}

/// A group of 16 Peacekeepers in a tight block, 2 su apart, ordered across the open ground: the units jostled in the
/// block keep walking their lines, with no re-path of the deviation check, and all arrive.
#[test]
fn a_tight_group_move_plans_no_path_for_deviation() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    let ids: Vec<ObjectId> = (1..=16).map(ObjectId).collect();
    let apart = sc_sim::defs::LIGHT_INFANTRY_DIAMETER + 2.0;
    for i in 0..16u32 {
        t.spawn_unit_at(
            1,
            PK,
            P1,
            v(100.0 + apart * (i % 4) as f32, 300.0 + apart * (i / 4) as f32),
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

/// A Peacekeeper crosses the open ground past a small idle group, two Peacekeepers standing just off its line, side by
/// side 6 and 33 su to one side: the nearest clear lane is on its other side, near enough to walk round an idle group
/// (`movement/collide/lanes.rs`), and it steps over to it. More than the tolerance off its route and less than a grid
/// unit, it rejoins its route further ahead by the way back it plans, with no new path: no deviation re-path and no
/// search for a path request (its way back's search is not one, `paths::checks::WayBack`), and it is back on its line
/// once past the group.
#[test]
fn a_unit_passing_a_small_idle_group_steps_aside_and_rejoins_its_route_beyond_it_with_no_new_path() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, PK, P1, v(100.0, 384.0));
    for y in [390.0, 417.0] {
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
        // Past the group (its far side at x 513.5, and the unit's radius) and well short of the goal.
        back |= (536.0..800.0).contains(&pos.x) && (pos.y - 384.0).abs() <= 8.0;
        if mover(&t, 1).status == MoveStatus::Arrived {
            assert!(rejoins > 0, "tick {tick}: it rejoined its route");
            assert_eq!(
                (repaths, searches),
                (0, 0),
                "tick {tick}: deviation re-paths and path requests' searches"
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

/// The rejoins, deviation re-paths and path requests' searches of one tick ([`step_counted`]).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
struct Counted {
    rejoins: u32,
    repaths_far: u32,
    repaths_line_cut: u32,
    searches: u32,
}

impl std::ops::AddAssign for Counted {
    fn add_assign(&mut self, other: Self) {
        self.rejoins += other.rejoins;
        self.repaths_far += other.repaths_far;
        self.repaths_line_cut += other.repaths_line_cut;
        self.searches += other.searches;
    }
}

/// Steps `t` one tick and counts what the deviation check and the path requests did in it.
fn step_counted(t: &mut TestSim) -> Counted {
    t.step();
    let deviations = t.sim().move_counters().deviations;
    Counted {
        rejoins: deviations.rejoins.iter().sum(),
        repaths_far: deviations.repaths_far.iter().sum(),
        repaths_line_cut: deviations.repaths_line_cut.iter().sum(),
        searches: t.sim().nav_counters().searches,
    }
}

/// Steps `t` until `done` holds after a tick, at most `ticks` ticks, and returns that tick; panics naming `what`
/// otherwise, with where unit `id` is.
fn step_until(t: &mut TestSim, id: u32, ticks: u32, what: &str, done: impl Fn(&TestSim) -> bool) -> u32 {
    for _ in 0..ticks {
        t.step();
        if done(t) {
            return t.sim().tick();
        }
    }
    panic!("never {what} in {ticks} ticks: unit {id} at {}", t.pos(id));
}

/// A Factory of player 1 (3 × 3 tiles) with its top-left tile at `(x, y)`, its outline grown by `by` on each side
/// (the half extents of a box that must keep clear of it): the rectangle's corners, in su.
fn factory(x: i32, y: i32, by: f32) -> (Vec2, Vec2) {
    let corner = TilePos::new(x, y).corner();
    (corner - Vec2::splat(by), corner + Vec2::splat(3.0 * 64.0 + by))
}

/// Whether the segment from `a` to `b` passes into the rectangle from `low` to `high`, tried every half su along it.
fn crosses(a: Vec2, b: Vec2, (low, high): (Vec2, Vec2)) -> bool {
    let steps = (a.distance(b) * 2.0).ceil().max(1.0) as u32;
    (0..=steps).any(|i| {
        let p = a.lerp(b, i as f32 / steps as f32);
        p.cmpgt(low).all() && p.cmplt(high).all()
    })
}

/// The length of the way from `from` through the waypoints of `way`.
fn length(from: Vec2, way: &[Vec2]) -> f32 {
    std::iter::once(from)
        .chain(way.iter().copied())
        .zip(way)
        .map(|(a, &b)| a.distance(b))
        .sum()
}

/// `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (Small (rejoin), the way-back test): a unit
/// nudged off its route plans a short way back and rejoins it. A Peacekeeper walks east across the open ground from
/// (100, 384) to (900, 384); past x = 400 it is nudged 20 su north, to (402.4, 364) (a test's shove,
/// `TestSim::shove`). In the next tick it rejoins its route at (530.4, 384), 128 su along past (402.4, 384), where it
/// left it, by a way back of one leg, 129.6 su, against the 148 su it expects back (20 su to its route and 128 along
/// it): close by. Its stride carries it on east to its next stride joint, 8.3 su off that leg by tick 79, and it
/// chooses again, (582.6, 384): 2 rejoins, measured. With no new path (no deviation re-path, no search for a path
/// request) it is back within the tolerance of its line past the rejoin point in tick 98, and arrives in tick 177.
#[test]
fn a_unit_nudged_off_its_route_plans_a_short_way_back_and_rejoins_it() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, PK, P1, v(100.0, 384.0));
    t.order_at(2, P1, &[ObjectId(1)], move_to(v(900.0, 384.0)), false);
    step_until(&mut t, 1, 300, "past x = 400", |t| t.pos(1).x > 400.0);
    let nudged = t.pos(1) - Vec2::new(0.0, 20.0);
    t.shove(1, nudged);
    let mut counted = step_counted(&mut t);
    assert_eq!(
        (counted.rejoins, counted.repaths_far + counted.repaths_line_cut),
        (1, 0)
    );
    let m = mover(&t, 1);
    let rejoin = m.rejoin.clone().expect("a rejoin under way");
    let ahead = m.rejoin_ahead().expect("short of its rejoin point");
    let way = length(nudged, &m.path[usize::from(m.next)..=ahead]);
    let expected = nudged.distance(rejoin.left_at) + rejoin.left_at.distance(rejoin.point);
    assert_eq!(
        ahead,
        usize::from(m.next),
        "one leg, straight to the point: {:?}",
        m.path
    );
    assert!(
        (rejoin.point.y - 384.0).abs() < 0.01 && (rejoin.left_at.y - 384.0).abs() < 0.01,
        "{rejoin:?}"
    );
    assert!(
        way <= 1.5 * expected,
        "a short way back: {way:.1} su against {expected:.1}"
    );
    let mut back = None;
    for _ in 0..400 {
        counted += step_counted(&mut t);
        let at = t.pos(1);
        if back.is_none() && at.x > rejoin.point.x && (at.y - 384.0).abs() <= 8.0 {
            back = Some(t.sim().tick());
        }
        if t.status(1) == MoveStatus::Arrived {
            assert!(back.is_some(), "back on its line past the rejoin point");
            assert_eq!(
                (counted.repaths_far + counted.repaths_line_cut, counted.searches),
                (0, 0),
                "no new path: {counted:?}"
            );
            return;
        }
    }
    panic!("it never arrived: {counted:?}");
}

/// The way-back test above on a leg of the Reverse order, which follows the same rules driven backwards
/// (`systems/controls/command_behaviors.md > ReversingToLocation`; `systems/controls/commands.md > Reverse`, forward
/// driving mirrored): a Seeker facing east reversed west across the open ground from (900, 384) to (100, 384); past
/// x = 600 it is nudged 20 su north (a test's shove, `TestSim::shove`). In the next tick it rejoins its route further
/// along it, west, by a way back close by, which it backs along, its turns planned for it backing up
/// (`movement::turns`): it never moves along its facing, plans no new path (no deviation re-path, no search for a path
/// request), is back within the tolerance of its line past the rejoin point and arrives. It left its route at
/// (597.4, 384), and its rejoin point is (469.4, 384): its way back is 129.6 su against the 148 su it expects back; it
/// is back on its line in tick 66 and arrives in tick 120.
#[test]
fn a_vehicle_reversing_nudged_off_its_route_backs_a_short_way_back_and_rejoins_it() {
    let mut t = ScenarioBuilder::new(OPEN).start();
    t.spawn_unit_at(1, ObjectKind::Seeker, P1, v(900.0, 384.0));
    t.order_at(2, P1, &[ObjectId(1)], OrderKind::Reverse(v(100.0, 384.0)), false);
    step_until(&mut t, 1, 400, "past x = 600", |t| t.pos(1).x < 600.0);
    let nudged = t.pos(1) - Vec2::new(0.0, 20.0);
    t.shove(1, nudged);
    let mut counted = step_counted(&mut t);
    assert_eq!(
        (counted.rejoins, counted.repaths_far + counted.repaths_line_cut),
        (1, 0)
    );
    let m = mover(&t, 1);
    assert!(m.reverses, "on its Reverse leg");
    let rejoin = m.rejoin.clone().expect("a rejoin under way");
    let ahead = m.rejoin_ahead().expect("short of its rejoin point");
    let way = length(nudged, &m.path[usize::from(m.next)..=ahead]);
    let expected = nudged.distance(rejoin.left_at) + rejoin.left_at.distance(rejoin.point);
    assert!(
        (rejoin.point.y - 384.0).abs() < 0.01 && (rejoin.left_at.y - 384.0).abs() < 0.01,
        "{rejoin:?}"
    );
    assert!(rejoin.point.x < rejoin.left_at.x, "further along, west: {rejoin:?}");
    assert!(
        way <= 1.5 * expected,
        "a short way back: {way:.1} su against {expected:.1}"
    );
    let mut back = None;
    for _ in 0..800 {
        let (from, faces) = (
            t.pos(1),
            math::facing_vector(t.sim().object(ObjectId(1)).expect("the unit").facing),
        );
        counted += step_counted(&mut t);
        let at = t.pos(1);
        let forwards = (at - from).dot(faces);
        assert!(forwards <= 1e-3, "tick {}: forwards by {forwards} su", t.sim().tick());
        if back.is_none() && at.x < rejoin.point.x && (at.y - 384.0).abs() <= 8.0 {
            back = Some(t.sim().tick());
        }
        if t.status(1) == MoveStatus::Arrived {
            assert!(back.is_some(), "back on its line past the rejoin point");
            assert_eq!(
                (counted.repaths_far + counted.repaths_line_cut, counted.searches),
                (0, 0),
                "no new path: {counted:?}"
            );
            return;
        }
    }
    panic!("it never arrived: {counted:?}");
}

/// `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (Small (rejoin), walkers plan their way back
/// too): a Peacekeeper pushed sideways off its route beside a building's corner walks a planned way back round the
/// corner to its route, and never walks into the corner. A Factory stands on tiles (6, 4) to (8, 6), x from 384 to
/// 576 and y from 256 to 448; the Peacekeeper (unit 2) walks from (150, 500), south-west of it, to (560, 230), just
/// north of it, on a route round its north-west corner by (352, 224). On the leg to that corner, 96 su short of its
/// waypoint, it is pushed 48 su to its right, towards the Factory, to (334.4, 329.4) (a test's shove,
/// `TestSim::shove`). It left its route at (295.6, 301.0), and its rejoin point is (384.6, 224.9), past the corner: the
/// line its box would take there straight crosses the Factory's corner. Its way back rounds the corner by (352, 224),
/// 139.4 su against the 176 su it expects back, every leg clear of the Factory for its box; it walks it, never pressed
/// against the Factory, is back on its route in tick 112 with no new path, and arrives in tick 128.
#[test]
fn a_peacekeeper_pushed_beside_a_building_s_corner_walks_a_planned_way_back_round_it() {
    let mut t = ScenarioBuilder::new(OPEN)
        .spawn(ObjectKind::Factory, Some(P1), SpawnAt::Tile(TilePos::new(6, 4)))
        .start();
    t.spawn_unit_at(1, PK, P1, v(150.0, 500.0));
    t.order_at(2, P1, &[ObjectId(2)], move_to(v(560.0, 230.0)), false);
    step_until(&mut t, 2, 50, "with a path", |t| mover(t, 2).path.len() > 2);
    let path = mover(&t, 2).path;
    let corner = path[1];
    step_until(&mut t, 2, 300, "96 su short of the corner", |t| {
        t.pos(2).distance(corner) <= 96.0
    });
    assert_eq!(
        usize::from(mover(&t, 2).next),
        1,
        "on its leg to the corner: {:?}",
        mover(&t, 2).path
    );
    let leg = (corner - path[0]).normalize();
    let pushed = t.pos(2) + Vec2::new(-leg.y, leg.x) * 48.0;
    t.shove(2, pushed);
    let mut counted = step_counted(&mut t);
    assert_eq!(
        (counted.rejoins, counted.repaths_far + counted.repaths_line_cut),
        (1, 0)
    );
    let m = mover(&t, 2);
    let rejoin = m.rejoin.clone().expect("a rejoin under way");
    let ahead = m.rejoin_ahead().expect("short of its rejoin point");
    let walls = factory(6, 4, 12.0);
    assert!(
        crosses(pushed, rejoin.point, walls),
        "the box's straight line crosses the corner: {pushed} to {rejoin:?}"
    );
    let way = &m.path[usize::from(m.next)..=ahead];
    let expected = pushed.distance(rejoin.left_at) + rejoin.left_at.distance(corner) + corner.distance(rejoin.point);
    assert!(
        length(pushed, way) <= 1.5 * expected,
        "close by: {way:?} against {expected:.1} su"
    );
    assert!(way.len() > 1, "a way back round the corner: {:?}", m.path);
    let mut legs = std::iter::once(pushed)
        .chain(way.iter().copied())
        .zip(way.iter().copied());
    assert!(
        legs.all(|(a, b)| !crosses(a, b, walls)),
        "every leg clear of the Factory: {way:?}"
    );
    step_until(&mut t, 2, 200, "back on its route", |t| {
        let m = mover(t, 2);
        assert!(!m.pressed, "pressed against the Factory at {}", t.pos(2));
        m.rejoin.is_none()
    });
    for _ in 0..400 {
        counted += step_counted(&mut t);
        if t.status(2) == MoveStatus::Arrived {
            assert_eq!(
                counted.repaths_far + counted.repaths_line_cut,
                0,
                "no new path: {counted:?}"
            );
            return;
        }
    }
    panic!("it never arrived: {counted:?}");
}

/// `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (Small (rejoin), the way-back test): a unit
/// shoved by a crowd to the far side of a building finds its way back over the limit and plans a new path from where it
/// stands. A Factory stands on tiles (6, 3) to (8, 5); a Peacekeeper (unit 2) walks south from (480, 30) to (480, 168),
/// short of its north face. On the way it is shoved to (498, 410), south of the Factory (a test's shove,
/// `TestSim::shove`: the sim's units don't shove one another round a building), 18 su off the line of its leg. Its
/// route's end is its rejoin point, 242.7 su off in a straight line, the way it expects back; there is no way round the
/// Factory within 1.5 times that, 364 su: no way back close by. It plans a new path at once, from where it stands,
/// round the Factory's west side by (352, 416) and (352, 160), and arrives in tick 128.
#[test]
fn a_unit_shoved_to_the_far_side_of_a_building_plans_a_new_path_from_where_it_stands() {
    let mut t = ScenarioBuilder::new(OPEN)
        .spawn(ObjectKind::Factory, Some(P1), SpawnAt::Tile(TilePos::new(6, 3)))
        .start();
    let goal = v(480.0, 168.0);
    t.spawn_unit_at(1, PK, P1, v(480.0, 30.0));
    t.order_at(2, P1, &[ObjectId(2)], move_to(goal), false);
    step_until(&mut t, 2, 100, "on its way", |t| t.pos(2).y > 60.0);
    let shoved = v(498.0, 410.0);
    t.shove(2, shoved);
    let mut counted = step_counted(&mut t);
    assert_eq!(
        (counted.rejoins, counted.repaths_far, counted.repaths_line_cut),
        (0, 0, 1),
        "no way back close by: a new path"
    );
    let m = mover(&t, 2);
    assert_eq!(m.path.first(), Some(&shoved), "from where it stands: {:?}", m.path);
    assert!(
        m.path.iter().any(|p| p.x > 576.0 || p.x < 384.0),
        "round the Factory: {:?}",
        m.path
    );
    for _ in 0..400 {
        counted += step_counted(&mut t);
        if t.status(2) == MoveStatus::Arrived {
            assert!(t.pos(2).distance(goal) < 8.0, "at its goal: {}", t.pos(2));
            return;
        }
    }
    panic!("it never arrived: {counted:?}");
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
