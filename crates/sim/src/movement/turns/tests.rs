//! Waypoints through a vehicle's turns on their own, without a game: where a wheeled and a tracked unit begin a turn,
//! the arc each drives, the waypoints along it and an arc that a blocked tile cuts. The units driving the arcs are
//! `movement/follow/tests.rs`'s; the scenes, `crates/sim/tests/movement_deviation.rs`.

use core::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

use super::*;
use crate::defs::{ContactStep, MovementModel, ObjectKind};
use crate::ids::ObjectId;
use crate::map::Map;
use crate::movement::space::Body;
use crate::movement::tracked::Tracked;
use crate::movement::wheeled::Wheeled;
use crate::movement::{MoveCounters, TurnWaypoints};
use crate::mover::MoveGoal;
use crate::nav::{NavClass, NavGrid, NavRules};

/// `Movement::turn_sagitta_su`.
const SAGITTA: f32 = crate::tuning::movement::BUILTIN.turn_sagitta_su;
/// The corner of every path here, and the length of its legs.
const CORNER: Vec2 = Vec2::new(672.0, 288.0);
const LEG: f32 = 640.0;

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// The Assault Bike's movement numbers with a MinimumTurnRadius of `radius` su, and its model.
fn bike_of(radius: f32) -> (MovementAttrs, Wheeled) {
    let mut movement = ObjectKind::AssaultBike.def().unit.as_ref().expect("a unit").movement;
    let MovementAttrs::FixedTurnRadius {
        minimum_turn_radius, ..
    } = &mut movement
    else {
        panic!("the Assault Bike drives by its FixedTurnRadiusMovement");
    };
    *minimum_turn_radius = radius;
    let wheeled = Wheeled::of(&movement, &Mover::default()).expect("a FixedTurnRadiusMovement unit");
    (movement, wheeled)
}

/// A unit handed `path` in tick 1, heading for its waypoint 1 on a leg from `path[0]`.
fn on(path: &[Vec2]) -> Mover {
    let end = *path.last().expect("a path");
    let mut mover = Mover::default();
    mover.go_to(MoveGoal::Point(end), None, 1);
    mover.follow(path.to_vec(), end, 0);
    mover
}

/// The path east to [`CORNER`] and on along the unit vector `out`.
fn corner_path(out: Vec2) -> [Vec2; 3] {
    [CORNER - v(LEG, 0.0), CORNER, CORNER + out * LEG]
}

/// Runs `f` on the World of a unit alone at `pos`, facing `facing`, its box 32 × 32 su, on `grid` (none: no tile
/// blocks it), and returns what it returned and the counters of the tick.
fn alone<R>(grid: Option<&NavGrid>, pos: Vec2, facing: f32, f: impl FnOnce(&mut World) -> R) -> (R, MoveCounters) {
    let bodies = [Body {
        id: ObjectId(1),
        owner: None,
        pos,
        half: Vec2::splat(16.0),
        oriented: None,
        radius: None,
        velocity: Vec2::ZERO,
        heading: Vec2::from_angle(facing),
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
    }];
    let (mut counters, mut lanes) = (MoveCounters::default(), Vec::new());
    let mut world = World {
        grid,
        layer: None,
        bodies: &bodies,
        me: 0,
        contact: ContactStep::Sideways,
        door: None,
        lanes: &mut lanes,
        counters: &mut counters,
        mine: bodies[0],
    };
    let out = f(&mut world);
    (out, counters)
}

/// The most an arc of radius `radius` turns between two waypoints: the turn whose chord's sagitta,
/// `radius × (1 − cos(turn ÷ 2))`, is [`SAGITTA`].
fn most_between(radius: f32) -> f32 {
    2.0 * libm::acosf(1.0 - SAGITTA / radius)
}

/// Asserts that `turn`, the waypoints of a turn clockwise on screen round `centre` from its point north of it, lie on
/// its circle of `radius`, as few as keep the turn between two within [`most_between`], at even turns from the start
/// round to `angle`.
fn assert_on_circle(turn: &[Vec2], centre: Vec2, radius: f32, angle: f32) {
    let parts = (angle / most_between(radius)).ceil() as usize;
    assert_eq!(turn.len(), parts, "{turn:?}");
    for (k, waypoint) in turn.iter().enumerate() {
        let phi = angle * (k + 1) as f32 / parts as f32;
        let expected = centre + v(math::sin(phi), -math::cos(phi)) * radius;
        assert!(
            waypoint.distance(expected) < 0.05,
            "waypoint {k}: {waypoint} at {phi} rad round from the start, {expected}"
        );
    }
}

/// A Bike whose MinimumTurnRadius is 160 su comes east to a right turn. It begins the turn once within the tangent's
/// length of the corner, 160 × tan 45° = 160 su, where its turning circle meets both legs: the corner's waypoint gives
/// way to 5 on a quarter of that circle, as the sagitta of 2 su allows a turn of at most 2 × acos(1 − 2 ÷ 160) ≈ 18.1°
/// between two (90° ÷ 18.1° ≈ 4.96, so 5 of 18° each). The first leg begins where it stands, 160 su before the
/// corner; the last waypoint lies 160 su past the corner on the leg south, where it heads along it.
#[test]
fn a_bike_s_right_angle_is_a_quarter_of_its_turning_circle_from_its_turn_in_before_the_corner() {
    const R: f32 = 160.0;
    let (movement, wheeled) = bike_of(R);
    let turn_in = wheeled.turn_in(FRAC_PI_2);
    assert!((turn_in - R).abs() < 1e-3, "{turn_in}");
    let model = Model::Wheeled(wheeled);
    let path = corner_path(Vec2::Y);
    let mut mover = on(&path);
    let step = movement.max_speed();
    assert!(!is_due(Some(&model), CORNER - v(turn_in + 0.5, 0.0), &mover, step));
    let at = CORNER - v(turn_in - 0.01, 0.0);
    assert!(is_due(Some(&model), at, &mover, step));
    let (began, counters) = alone(None, at, 0.0, |world| {
        begin(at, 0.0, &mut mover, Some(&model), &movement, world, ONCE)
    });
    assert_eq!(began, Tried::Given);
    assert_eq!((FRAC_PI_2 / most_between(R)).ceil(), 5.0);
    assert_eq!(mover.path.len(), 7, "{:?}", mover.path);
    assert_eq!((mover.path[0], mover.path[6]), (path[0], path[2]));
    assert_eq!((mover.next, mover.turn_end, mover.leg_start), (1, 6, at));
    let turn = &mover.path[1..6];
    assert_on_circle(turn, at + v(0.0, R), R, FRAC_PI_2);
    assert!(turn[4].distance(CORNER + v(0.0, R)) < 0.05, "{}", turn[4]);
    // 18° apart: chords of 2 × 160 × sin 9°.
    for pair in turn.windows(2) {
        assert!((pair[0].distance(pair[1]) - 2.0 * R * math::sin(FRAC_PI_2 / 10.0)).abs() < 0.05);
    }
    let fixed = MovementModel::FixedTurnRadius as usize;
    assert_eq!(
        (
            counters.turn_waypoints.begun[fixed],
            counters.turn_waypoints.blocked[fixed]
        ),
        (1, 0)
    );
    // It begins no other turn on the way: the turn's waypoints are its own.
    assert!(!is_due(Some(&model), mover.path[1], &mover, step));
    assert_eq!(mover.planned_left(), 2, "the turn counts as the corner it replaced");
}

/// A Bike whose MinimumTurnRadius is 160 su comes east to a turn of 135° clockwise on screen, its next waypoint 640 su
/// on. It begins the turn a quarter turn's tangent before the corner, 160 su (its half angle capped at 45°), and turns
/// until it heads for that waypoint: where the tangent from it touches the circle, acos(160 ÷ d) round from the line
/// from the circle's centre to it, `d` long, about 158° round from the start. Its waypoints lie on its circle as
/// above, the last at that point.
#[test]
fn a_turn_of_135_degrees_begins_a_quarter_turn_s_tangent_before_the_corner_and_ends_heading_for_the_next_waypoint() {
    const R: f32 = 160.0;
    let (movement, wheeled) = bike_of(R);
    let turn_in = wheeled.turn_in(3.0 * FRAC_PI_4);
    assert!((turn_in - R).abs() < 1e-3, "{turn_in}");
    let model = Model::Wheeled(wheeled);
    let path = corner_path(Vec2::from_angle(3.0 * FRAC_PI_4));
    let mut mover = on(&path);
    let at = CORNER - v(turn_in - 0.01, 0.0);
    assert!(is_due(Some(&model), at, &mover, movement.max_speed()));
    let (began, _) = alone(None, at, 0.0, |world| {
        begin(at, 0.0, &mut mover, Some(&model), &movement, world, ONCE)
    });
    assert_eq!(began, Tried::Given);
    let centre = at + v(0.0, R);
    let to = path[2] - centre;
    let touch = math::atan2(to.y, to.x) - libm::acosf(R / to.length());
    let angle = (touch + FRAC_PI_2).rem_euclid(TAU);
    assert!((2.7..2.8).contains(&angle), "{angle}");
    let turn = &mover.path[1..mover.path.len() - 1];
    assert_on_circle(turn, centre, R, angle);
    let last = *turn.last().expect("waypoints");
    assert!(last.distance(centre + Vec2::from_angle(touch) * R) < 0.05, "{last}");
    assert_eq!(usize::from(mover.turn_end), mover.path.len() - 1);
}

/// A Hand of Heaven that braked for a right turn to its corner choice from full speed (`Tracked::ahead`,
/// `Tracked::corner_speed`) passes the turn within a step of it, and turns on the arc of that speed, which it keeps,
/// that speed over the tread law's rate at it, about 90 su: its waypoints lie on that arc as a wheeled unit's on its
/// circle, 5 for its turn, each at most 2 × acos(1 − 2 ÷ 90) ≈ 24.2° round from the last.
#[test]
fn a_tracked_unit_s_right_angle_is_the_arc_of_its_corner_speed() {
    let movement = ObjectKind::HandOfHeaven.def().unit.as_ref().expect("a unit").movement;
    let tracked = Tracked::of(&movement, &Mover::default()).expect("a SpeedTurnRadiusMovement unit");
    let model = Model::Tracked(tracked);
    let path = corner_path(Vec2::Y);
    let full = movement.max_speed();
    let at = CORNER - v(1.0, 0.0);
    let turn = math::vector_angle(path[2] - at);
    let (speed, _) = alone(None, at, 0.0, |world| {
        tracked.corner_speed(world, at, 0.0, Vec2::X, turn, full)
    });
    let mut mover = on(&path);
    mover.momentum = v(speed, 0.0);
    assert!(is_due(Some(&model), at, &mover, full));
    let (began, counters) = alone(None, at, 0.0, |world| {
        begin(at, 0.0, &mut mover, Some(&model), &movement, world, ONCE)
    });
    let radius = speed / tracked.rate(speed);
    assert_eq!(began, Tried::Given);
    assert!((88.0..92.0).contains(&radius), "{radius}");
    let centre = at + v(0.0, radius);
    let to = path[2] - centre;
    let angle = (math::atan2(to.y, to.x) - libm::acosf(radius / to.length()) + FRAC_PI_2).rem_euclid(TAU);
    let turn = &mover.path[1..mover.path.len() - 1];
    assert_on_circle(turn, centre, radius, angle);
    assert_eq!(turn.len(), 5);
    let tracked_model = MovementModel::SpeedTurnRadius as usize;
    assert_eq!(counters.turn_waypoints.begun[tracked_model], 1);
}

/// From rest a tracked unit spins at a corner (`Tracked::corner_speed`): no arc, so no waypoints, and the corner
/// stays as it is.
#[test]
fn a_tracked_unit_that_spins_at_a_corner_is_given_no_waypoints() {
    let movement = ObjectKind::HandOfHeaven.def().unit.as_ref().expect("a unit").movement;
    let tracked = Tracked::of(&movement, &Mover::default()).expect("a SpeedTurnRadiusMovement unit");
    let path = corner_path(Vec2::Y);
    let mut mover = on(&path);
    let at = CORNER - v(1.0, 0.0);
    let (began, counters) = alone(None, at, 0.0, |world| {
        begin(
            at,
            0.0,
            &mut mover,
            Some(&Model::Tracked(tracked)),
            &movement,
            world,
            ONCE,
        )
    });
    assert_eq!(began, Tried::Without, "a stop and spin has no arc");
    assert_eq!(mover.path, path);
    assert_eq!(counters.turn_waypoints, Default::default());
}

/// A Bike whose MinimumTurnRadius is 160 su tries a turn of 45° clockwise on screen at [`CORNER`] from 8 su before
/// it, a try later along the leg, and the path turns 45° again 64 su on, then runs 640 su south. That second corner
/// lies inside the circle it turns on from there, 160 su south of where it stands: no arc reaches it, and its steering
/// would pass it (`movement::follow`). Its turn heads for the waypoint after it, until it heads for it: where the
/// tangent from it touches the circle, acos(160 ÷ d) round from the line from the circle's centre to it, `d` long,
/// about 102° round from the start. The waypoints along that arc stand in for both corners, and the turn ends at that
/// waypoint.
#[test]
fn a_wheeled_turn_heads_past_a_corner_inside_its_turning_circle_and_its_arc_stands_in_for_both_corners() {
    const R: f32 = 160.0;
    let (movement, wheeled) = bike_of(R);
    let model = Model::Wheeled(wheeled);
    let second = CORNER + Vec2::from_angle(FRAC_PI_4) * 64.0;
    let path = [CORNER - v(LEG, 0.0), CORNER, second, second + v(0.0, LEG)];
    let mut mover = on(&path);
    let at = CORNER - v(8.0, 0.0);
    assert!(wheeled.inside(0.0, second - at, 0.0));
    assert_eq!(Arc::toward(at, Vec2::X, R, second), None);
    let (began, counters) = alone(None, at, 0.0, |world| {
        begin(at, 0.0, &mut mover, Some(&model), &movement, world, ONCE)
    });
    assert_eq!(began, Tried::Given, "{:?}", mover.path);
    let centre = at + v(0.0, R);
    let to = path[3] - centre;
    let touch = math::atan2(to.y, to.x) - libm::acosf(R / to.length());
    let angle = (touch + FRAC_PI_2).rem_euclid(TAU);
    assert!((1.7..1.8).contains(&angle), "{angle}");
    assert_eq!((mover.path[0], *mover.path.last().expect("a path")), (path[0], path[3]));
    let turn = &mover.path[1..mover.path.len() - 1];
    assert_on_circle(turn, centre, R, angle);
    assert_eq!((mover.next, usize::from(mover.turn_end)), (1, mover.path.len() - 1));
    assert_eq!(
        counters.turn_waypoints.begun[MovementModel::FixedTurnRadius as usize],
        1
    );
}

/// A Bike whose MinimumTurnRadius is 160 su, coming east along y 288, tries its right turn at [`CORNER`] onto a leg
/// 400 su south on `grid`, 16 × 12 tiles of 64 su, as `due` says in each tick a step on, from 160 su before the corner
/// up to it, until it is given its waypoints or tries the last time. Returns each try, where it was made, when and
/// what became of it, and the counters of all the tries.
fn tries(grid: &NavGrid, mover: &mut Mover) -> (Vec<(Vec2, Due, Tried)>, TurnWaypoints) {
    const R: f32 = 160.0;
    let (movement, wheeled) = bike_of(R);
    let model = Model::Wheeled(wheeled);
    let step = movement.max_speed();
    let (mut tried, mut counts) = (Vec::new(), TurnWaypoints::default());
    for k in 0..40 {
        let at = CORNER - v(R - 0.01 - step * k as f32, 0.0);
        let due = due(Some(&model), at, mover, step).expect("a try at each step up to the corner");
        let (outcome, counters) = alone(Some(grid), at, 0.0, |world| {
            begin(at, 0.0, mover, Some(&model), &movement, world, due)
        });
        let more = counters.turn_waypoints;
        for (all, of) in [
            (&mut counts.begun, more.begun),
            (&mut counts.later, more.later),
            (&mut counts.blocked, more.blocked),
            (&mut counts.first, more.first),
        ] {
            all.iter_mut().zip(of).for_each(|(all, of)| *all += of);
        }
        tried.push((at, due, outcome));
        if outcome == Tried::Given || due.last {
            return (tried, counts);
        }
    }
    panic!("the Bike tried its turn 40 times without reaching the corner: {tried:?}");
}

/// 16 × 12 tiles of 64 su, open but for the cliff tiles at `cliffs` (column, row).
fn grid_with(cliffs: &[(usize, usize)]) -> NavGrid {
    let mut rows: Vec<Vec<u8>> = vec![vec![b'.'; 16]; 12];
    for &(column, row) in cliffs {
        rows[row][column] = b'c';
    }
    let rows: Vec<String> = rows
        .into_iter()
        .map(|row| String::from_utf8(row).expect("ascii"))
        .collect();
    let map = Map::from_ascii(&rows.join("\n")).unwrap();
    NavGrid::build(&map, NavClass::Ground, 1, &[], NavRules::default())
}

/// The clockwise turn on screen, from north, of the direction from `centre` to `point`, in 0 to 2π.
fn round_from_north(centre: Vec2, point: Vec2) -> f32 {
    let to = point - centre;
    math::atan2(to.x, -to.y).rem_euclid(TAU)
}

/// A cliff tile inside the Bike's right turn at [`CORNER`] (x 576 to 640, y 320 to 384), clear of both legs. Its
/// quarter circle from 160 su before the corner crosses the tile; begun `d` before the corner, the circle round the
/// point 160 su south of it misses the tile's north-east corner (640, 320) only where (d − 32)² + 128² < 160², so
/// within 128 su of the corner. It tries again a step on in each tick and begins the turn at the first point whose arc
/// and the line from its end to the next waypoint clear the tile, short of the corner: the arc swings wide of the tile.
/// Counted as begun later.
#[test]
fn a_bike_whose_arc_a_tile_blocks_begins_its_turn_later_along_the_leg_where_the_arc_clears_it() {
    const R: f32 = 160.0;
    let grid = grid_with(&[(9, 5)]);
    let path = [CORNER - v(LEG, 0.0), CORNER, CORNER + v(0.0, 400.0)];
    let mut mover = on(&path);
    let (tried, counts) = tries(&grid, &mut mover);
    let step = bike_of(R).0.max_speed();
    assert_eq!(
        tried[0].1,
        Due {
            first: true,
            last: false
        }
    );
    assert_eq!(tried[0].2, Tried::Blocked, "{tried:?}");
    let &(at, due, outcome) = tried.last().expect("a try");
    assert_eq!(
        (outcome, due.first, due.last),
        (Tried::Given, false, false),
        "{tried:?}"
    );
    let before = CORNER.x - at.x;
    assert!(before < 128.0 && before > step, "begun {before} su before the corner");
    let fixed = MovementModel::FixedTurnRadius as usize;
    assert_eq!(
        (counts.begun[fixed], counts.later[fixed], counts.blocked[fixed]),
        (0, 1, 0)
    );
    let added = mover.path.len() - path.len();
    assert_eq!(
        (mover.next, usize::from(mover.turn_end), mover.leg_start),
        (1, 2 + added, at)
    );
    assert_eq!(mover.path[2 + added], path[2]);
    let turn = &mover.path[1..2 + added];
    let centre = at + v(0.0, R);
    let last = *turn.last().expect("waypoints");
    let angle = round_from_north(centre, last);
    assert_on_circle(turn, centre, R, angle);
    // It ends where it heads for the next waypoint: the radius there is square to the line on to it.
    let radial = (last - centre).normalize();
    assert!(((path[2] - centre).dot(radial) - R).abs() < 0.05, "{last}");
    assert!(last.x > CORNER.x, "it swings wide of the leg south: {last}");
}

/// The same corner where the leg south runs down a corridor one tile wide, cliffs in columns 9 and 11 from row 5 down:
/// an arc begun `d` before the corner swings 160 − d east of the leg south, into the corridor's far wall 32 su east of
/// it where its box, half 16 su wide, reaches it, so for d up to 144 su; one begun earlier crosses the tile inside
/// (previous test). No waypoints: the corner stays as it is, counted once as blocked, on its try within a step of the
/// corner.
#[test]
fn a_bike_with_no_clear_arc_up_to_its_corner_keeps_the_corner_and_counts_the_turn_blocked_once() {
    let mut cliffs = Vec::new();
    for row in 5..12 {
        cliffs.extend([(9, row), (11, row)]);
    }
    let grid = grid_with(&cliffs);
    let path = [CORNER - v(LEG, 0.0), CORNER, CORNER + v(0.0, 400.0)];
    let mut mover = on(&path);
    let (tried, counts) = tries(&grid, &mut mover);
    assert!(
        tried.iter().all(|&(_, _, outcome)| outcome == Tried::Blocked),
        "{tried:?}"
    );
    assert!(tried.last().is_some_and(|&(_, due, _)| due.last));
    let fixed = MovementModel::FixedTurnRadius as usize;
    assert_eq!(
        (counts.begun[fixed], counts.later[fixed], counts.blocked[fixed]),
        (0, 0, 1)
    );
    assert_eq!(mover.path, path);
    assert_eq!((mover.next, mover.turn_end), (1, 0));
}

/// A Bike whose MinimumTurnRadius is 160 su, standing facing east, handed a leg 640 su straight south: it turns onto
/// it from where it stands, on its circle round the point 160 su south of it, until it heads for the waypoint, where
/// the tangent from it touches the circle: 180° − acos(160 ÷ 480) round, the waypoint 480 su from the circle's centre,
/// about 109.5°. A waypoint inside its circle gets none: the forward loop takes it there.
#[test]
fn a_bike_handed_a_leg_square_to_its_facing_turns_onto_it_from_where_it_stands() {
    const R: f32 = 160.0;
    let (movement, wheeled) = bike_of(R);
    let model = Model::Wheeled(wheeled);
    let at = v(320.0, 160.0);
    let path = [at, at + v(0.0, LEG)];
    let mut mover = on(&path);
    let (outcome, counters) = alone(None, at, 0.0, |world| {
        first(at, 0.0, &mut mover, Some(&model), &movement, world, true)
    });
    assert_eq!(outcome, Tried::Given);
    let added = mover.path.len() - path.len();
    assert_eq!(
        (mover.next, usize::from(mover.turn_end), mover.leg_start),
        (1, 1 + added, at)
    );
    assert_eq!(mover.path[1 + added], path[1]);
    let angle = core::f32::consts::PI - libm::acosf(R / (LEG - R));
    assert!((angle - 1.9106).abs() < 1e-3, "{angle}");
    assert_on_circle(&mover.path[1..1 + added], at + v(0.0, R), R, angle);
    let fixed = MovementModel::FixedTurnRadius as usize;
    assert_eq!(counters.turn_waypoints.first[fixed], 1);
    assert_eq!(
        mover.planned_left(),
        1,
        "the turn onto a leg counts as no waypoint of its plan"
    );
    // Inside its circle: 116.6 su from the point 160 su south of it.
    let inside = [at, at + v(100.0, 100.0)];
    let mut looping = on(&inside);
    let (outcome, _) = alone(None, at, 0.0, |world| {
        first(at, 0.0, &mut looping, Some(&model), &movement, world, true)
    });
    assert_eq!(outcome, Tried::Without);
    assert_eq!((looping.path.as_slice(), looping.turn_end), (inside.as_slice(), 0));
}

/// A Bike as above, standing facing east halfway along the first leg of a path east to [`CORNER`] and on south, whose
/// staggered check cut its leg to the path's last waypoint (`paths::checks::staggered_check`): the leg begins where it
/// stands, past the corner it skipped, and its turn onto that leg is counted apart from one onto a leg handed it
/// ([`handed`]): a new path from where it stands, or a rejoin leg (`Mover::rejoin_at`) until the unit has passed the
/// waypoints of a turn onto it.
#[test]
fn a_turn_onto_a_leg_the_steering_cut_short_is_counted_apart_from_one_onto_a_leg_handed_it() {
    let (movement, wheeled) = bike_of(160.0);
    let model = Model::Wheeled(wheeled);
    let path = corner_path(v(0.0, 1.0));
    let at = CORNER - v(LEG / 2.0, 0.0);
    let mut cut = on(&path);
    (cut.next, cut.leg_start) = (2, at);
    let mut fresh = on(&[at, path[2]]);
    // Pushed 20 su off its first leg, it rejoins 128 su along it.
    let mut rejoining = on(&path);
    rejoining.rejoin_at(at + v(0.0, 20.0), &path, 0, &[at + v(128.0, 0.0)], 1, at);
    assert!(!handed(&cut, false) && handed(&fresh, false));
    assert!(handed(&rejoining, false) && !handed(&rejoining, true));
    let fixed = MovementModel::FixedTurnRadius as usize;
    for (mover, onto, cut_short) in [(&mut fresh, 1, 0), (&mut cut, 0, 1)] {
        let is_handed = handed(mover, false);
        let (outcome, counters) = alone(None, at, 0.0, |world| {
            first(at, 0.0, mover, Some(&model), &movement, world, is_handed)
        });
        assert_eq!(outcome, Tried::Given);
        let turns = counters.turn_waypoints;
        assert_eq!((turns.first[fixed], turns.cut[fixed]), (onto, cut_short));
    }
}

const ONCE: Due = Due {
    first: true,
    last: true,
};

/// Whether the unit tries its turn at the corner it heads for in this tick ([`due`]).
fn is_due(model: Option<&Model>, pos: Vec2, mover: &Mover, step: f32) -> bool {
    due(model, pos, mover, step).is_some()
}
