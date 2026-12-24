//! The deviation check (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4) and where a
//! unit's leg begins, on a grid alone, without a game. The scenes are `crates/sim/tests/movement_deviation.rs`.

use super::*;
use crate::map::Map;
use crate::mover::{MoveGoal, PathState};
use crate::nav::{NavClass, NavRules};

/// A Peacekeeper's box, 24 × 24 su.
const HALF: Vec2 = Vec2::splat(12.0);

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// Open ground, 12 × 8 tiles (768 × 512 su), with `wall` cliff tiles: column 5 from row 2 down to the map's edge,
/// x from 320 to 384 and y from 128 on, or none.
fn grid(wall: bool) -> NavGrid {
    let mut rows = vec![".".repeat(12); 8];
    if wall {
        for row in &mut rows[2..] {
            *row = ".....c......".to_owned();
        }
    }
    let map = Map::from_ascii(&rows.join("\n")).unwrap();
    NavGrid::build(&map, NavClass::Ground, 1, &[], NavRules::default())
}

/// The deviation check of a unit with a Peacekeeper's box ([`HALF`]) at `pos`, which plans its way back with a search
/// of its own.
fn check(grid: &NavGrid, pos: Vec2, mover: &mut Mover, tick: Tick) -> Deviation {
    let mut search = Search::default();
    let back = WayBack {
        search: &mut search,
        half: HALF,
    };
    deviation_check(grid, pos, mover, tick, back)
}

/// A unit handed the path `path` in tick 1.
fn on(path: &[Vec2]) -> Mover {
    let mut mover = Mover::default();
    let end = *path.last().unwrap();
    mover.go_to(MoveGoal::Point(end), None, 1);
    mover.follow(path.to_vec(), end, 0);
    mover
}

/// The deviation is the distance square to the leg's line: none on the line, past its waypoint or held back behind
/// its start; for a leg of no length, the distance to its waypoint.
#[test]
fn the_deviation_is_the_distance_square_to_the_line_of_the_leg() {
    let (start, waypoint) = (v(0.0, 0.0), v(100.0, 0.0));
    assert_eq!(deviation(start, waypoint, v(50.0, 0.0)), 0.0, "on the leg");
    assert_eq!(
        deviation(start, waypoint, v(150.0, 0.0)),
        0.0,
        "on its line, past the waypoint"
    );
    assert_eq!(
        deviation(start, waypoint, v(-30.0, 0.0)),
        0.0,
        "on its line, held back behind its start"
    );
    assert_eq!(deviation(start, waypoint, v(50.0, 20.0)), 20.0, "20 su square to it");
    assert_eq!(
        deviation(start, waypoint, v(150.0, -20.0)),
        20.0,
        "20 su to the other side, past the waypoint"
    );
    // A 3-4-5 leg of 50 su: (-40, 30) lies square to it at its start, as (-40, 30) · (30, 40) = 0, 50 su from it.
    assert_eq!(deviation(start, v(30.0, 40.0), v(-40.0, 30.0)), 50.0);
    // A leg of no length: 3 su across and 4 along from its waypoint, 5 su.
    assert_eq!(deviation(v(10.0, 10.0), v(10.0, 10.0), v(13.0, 14.0)), 5.0);
}

/// A path handed over begins the unit's leg at its first point. The steering's skip to a farther waypoint that the
/// unit sees begins a leg where the unit stands: from (100, 40) open ground shows (200, 200), the waypoint after the
/// one it heads for.
#[test]
fn a_leg_begins_at_the_start_of_the_path_and_where_the_unit_stood_when_the_steering_skipped_ahead() {
    let path = [v(32.0, 32.0), v(200.0, 32.0), v(200.0, 200.0)];
    let mut mover = on(&path);
    assert_eq!((mover.next, mover.leg_start), (1, path[0]));
    let at = v(100.0, 40.0);
    staggered_check(&grid(false), at, HALF, &mut mover, 0, 2);
    assert_eq!((mover.next, mover.leg_start), (2, at));
    assert_eq!(mover.path_state, PathState::Ready);
}

/// Whether two runs of points are the same, to float rounding.
fn same(a: &[Vec2], b: &[Vec2]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.distance(*b) < 1e-3)
}

/// The leg from (200, 100) to its waypoint (420, 100), on open ground. Each place is tried in tick 2:
///
/// - (300, 108), 8 su off: within the tolerance, nothing;
/// - (250, 120), 20 su off, and (250, 36), 64 su off, 1 grid unit and no more: the unit rejoins at (378, 100),
///   2 grid units (128 su) along the leg past (250, 100), the point of the leg nearest it, and short of the waypoint;
///   that point goes into the path before the waypoint, on a leg from where the unit stands, and the leg it left,
///   from (200, 100), is kept aside;
/// - (250, 30), 70 su off, more than 1 grid unit: a new path at once, not counted against the leg's repath cap.
#[test]
fn a_unit_off_its_leg_rejoins_up_to_one_grid_unit_and_plans_again_beyond() {
    let grid = grid(false);
    let path = [v(200.0, 100.0), v(420.0, 100.0)];
    for (at, off, found) in [
        (v(300.0, 108.0), 8.0, Deviation::Within),
        (v(250.0, 120.0), 20.0, Deviation::Rejoins),
        (v(250.0, 36.0), 64.0, Deviation::Rejoins),
        (v(250.0, 30.0), 70.0, Deviation::Far),
    ] {
        let mut mover = on(&path);
        assert_eq!(deviation(mover.leg_start, path[1], at), off, "{at}");
        assert_eq!(check(&grid, at, &mut mover, 2), found, "{at}");
        match found {
            Deviation::Within => assert_eq!((mover.path.as_slice(), mover.leg_start), (&path[..], path[0]), "{at}"),
            Deviation::Rejoins => {
                assert!(
                    same(&mover.path, &[path[0], v(378.0, 100.0), path[1]]),
                    "{at}: {:?}",
                    mover.path
                );
                assert_eq!(
                    (mover.next, mover.leg_start, mover.path_state),
                    (1, at, PathState::Ready),
                    "{at}"
                );
                let rejoin = mover.rejoin.as_ref().expect("a rejoin under way");
                assert_eq!(
                    (rejoin.point, rejoin.left.as_slice()),
                    (mover.path[1], &path[..1]),
                    "{at}"
                );
            }
            _ => {
                let wanted = PathState::Wanted { since: 2, group: None };
                let cap = on(&path).repaths_left;
                assert_eq!(
                    (mover.path_state, mover.path.len(), mover.repaths_left),
                    (wanted, 0, cap),
                    "{at}"
                );
            }
        }
    }
}

/// The rejoin point is 2 grid units (128 su) along the route past the point of the route nearest the unit. The route
/// runs from where the unit's leg began, (100, 100), to its waypoint (300, 100), and on to (300, 300), its end:
///
/// - from (120, 120), nearest (120, 100) on the current leg: (248, 100), on that leg, before point 1;
/// - from (250, 120), nearest (250, 100): 50 su to the corner, then 78 su down the later leg, (300, 178), before
///   point 2;
/// - from (320, 150), nearest (300, 150) on the later leg, 20 su off it (the current leg's nearest point, the corner,
///   is about 54 su off): (300, 278), before point 2, the unit having left the route on the leg from point 1;
/// - from (320, 250), nearest (300, 250), 50 su from the route's end: the end, with no point beyond it.
#[test]
fn the_rejoin_point_is_two_grid_units_along_the_route_past_its_nearest_point() {
    let route = [v(100.0, 100.0), v(300.0, 100.0), v(300.0, 300.0)];
    for (at, point, beyond, left_from) in [
        (v(120.0, 120.0), v(248.0, 100.0), 1, 0),
        (v(250.0, 120.0), v(300.0, 178.0), 2, 0),
        (v(320.0, 150.0), v(300.0, 278.0), 2, 1),
        (v(320.0, 250.0), v(300.0, 300.0), 3, 1),
    ] {
        let (found, past, from) = rejoin_point(&route, at, gu(2.0));
        assert!(
            same(&[found], &[point]) && (past, from) == (beyond, left_from),
            "{at}: {found} {past} {from}"
        );
    }
}

/// The rejoin point goes into the path in place of the waypoints it passes over. On the path (100, 100), (140, 100),
/// (180, 100), (300, 100), from (110, 120), 20 su off its first leg: nearest (110, 100), then 30 su to (140, 100),
/// 40 su to (180, 100) and 58 su on, (238, 100), before (300, 100), the two waypoints in between passed over and kept
/// aside with the start of the leg it left. A detour round standing units whose end it passes over, (180, 100) for a
/// detour of (140, 100), is done.
#[test]
fn the_rejoin_point_goes_into_the_path_in_place_of_the_waypoints_it_passes_over() {
    let path = [v(100.0, 100.0), v(140.0, 100.0), v(180.0, 100.0), v(300.0, 100.0)];
    let at = v(110.0, 120.0);
    let mut mover = on(&path);
    mover.detour_end = 2;
    assert_eq!(check(&grid(false), at, &mut mover, 2), Deviation::Rejoins);
    assert!(
        same(&mover.path, &[path[0], v(238.0, 100.0), path[3]]),
        "{:?}",
        mover.path
    );
    assert_eq!((mover.next, mover.leg_start, mover.detour_end), (1, at, 0));
    assert_eq!(
        mover.rejoin.as_ref().map(|rejoin| rejoin.left.as_slice()),
        Some(&path[..3])
    );
}

/// On a rejoin leg the unit is measured from its planned route, not from that leg alone: pushed step by step square to
/// its route, 7 su a step, each under the tolerance, it chooses its rejoin point again whenever it is more than the
/// tolerance off its rejoin leg, and plans a new path once it is more than 1 grid unit from its planned route. The
/// route runs from (100, 300) to (700, 300); after push k the unit stands at (220, 300 + 7k), tried in tick 2 + k:
///
/// - push 1, 7 su off its leg: nothing;
/// - push 2, 14 su off: it rejoins at (348, 300), 128 su along past (220, 300), on a leg from where it stands;
/// - pushes 3, 5, 7 and 9: off the leg it is on by 7 × 128 / √(128² + d²), d its distance from the route when it
///   chose (14, 28, 42 and 56 su): under 7 su, nothing;
/// - pushes 4, 6 and 8, twice that off the leg: it chooses again, (348, 300) again, the nearest point of its route the
///   same, and keeps the start of the leg it left, (100, 300);
/// - push 10: 70 su from its route, more than 1 grid unit, though about 6 su off its rejoin leg: a new path.
///
/// Measured from the leg it is on alone, it would rejoin again and again, never more than 14 su off.
#[test]
fn a_unit_pushed_aside_step_by_step_plans_again_once_more_than_one_grid_unit_from_its_planned_route() {
    use Deviation::{Far, Rejoins, Within};
    let grid = grid(false);
    let path = [v(100.0, 300.0), v(700.0, 300.0)];
    let mut mover = on(&path);
    let found = [
        Within, Rejoins, Within, Rejoins, Within, Rejoins, Within, Rejoins, Within, Far,
    ];
    for (k, found) in (1..).zip(found) {
        let at = v(220.0, 300.0 + 7.0 * k as f32);
        assert_eq!(check(&grid, at, &mut mover, 2 + k), found, "push {k}");
        if found == Rejoins {
            assert!(
                same(&mover.path, &[path[0], v(348.0, 300.0), path[1]]),
                "push {k}: {:?}",
                mover.path
            );
            let left = mover.rejoin.as_ref().map(|rejoin| rejoin.left.as_slice());
            assert_eq!((left, mover.leg_start), (Some(&path[..1]), at), "push {k}");
        }
    }
    assert_eq!(mover.path_state, PathState::Wanted { since: 12, group: None });
}

/// Where the unit left its route is noted when it is first found off it, the point of its planned route nearest it,
/// and kept by a rejoin chosen again. The route runs from (100, 300) to (700, 300). At (220, 314), 14 su off, the unit
/// left it at (220, 300) and rejoins at (348, 300). On its rejoin leg, pushed to (280, 330), some 22 su off that leg
/// and 30 su off its route, it chooses again, (408, 300), 128 su along past (280, 300), and still left its route at
/// (220, 300).
#[test]
fn where_the_unit_left_its_route_is_kept_by_a_rejoin_chosen_again() {
    let grid = grid(false);
    let mut mover = on(&[v(100.0, 300.0), v(700.0, 300.0)]);
    let rejoin = |mover: &Mover| mover.rejoin.as_ref().map(|rejoin| [rejoin.point, rejoin.left_at]);
    assert_eq!(check(&grid, v(220.0, 314.0), &mut mover, 2), Deviation::Rejoins);
    assert!(
        same(&rejoin(&mover).unwrap(), &[v(348.0, 300.0), v(220.0, 300.0)]),
        "{:?}",
        mover.rejoin
    );
    assert_eq!(check(&grid, v(280.0, 330.0), &mut mover, 3), Deviation::Rejoins);
    assert!(
        same(&rejoin(&mover).unwrap(), &[v(408.0, 300.0), v(220.0, 300.0)]),
        "{:?}",
        mover.rejoin
    );
}

/// The route's own way from where the unit left it to its rejoin point runs along its legs, round its corners: on the
/// route (100, 100), (300, 100), (300, 300), from (250, 100) to (300, 178), 50 su to the corner and 78 su down. From a
/// point on a leg the route doesn't hold (one a rejoin chosen again leaves behind), the straight line to the route
/// stands for that leg: on the route (300, 100), (300, 300), from (250, 100), 50 su from it, the same 128 su.
#[test]
fn the_route_s_own_way_runs_along_its_legs_from_where_the_unit_left_it() {
    let route = [v(100.0, 100.0), v(300.0, 100.0), v(300.0, 300.0)];
    let to = v(300.0, 178.0);
    assert!((along_route(&route, v(250.0, 100.0), 2, to) - 128.0).abs() < 1e-3);
    assert!((along_route(&route[1..], v(250.0, 100.0), 1, to) - 128.0).abs() < 1e-3);
}

/// A way back is close by unless it is more than 1.5 times the way the unit expects back and at least 1 grid unit
/// longer: up to the longer of the two (`Movement::way_back_ratio`, `Movement::way_back_slack_gu`). On open ground the
/// way from (100, 200) to (300, 200) is the straight one, 200 su: close by for an expected way of 134 su
/// (1.5 × 134 = 201), not for one of 132 (198, and 132 + 64 = 196). The way to (200, 200), 100 su, is close by for an
/// expected way of 40 su, 1 grid unit more being 104, and not for one of 30 (45 and 94), though its tile path lies
/// within the search's cap: the way itself is held to the limit.
#[test]
fn a_way_back_is_close_by_up_to_one_and_a_half_times_the_way_expected_or_a_grid_unit_more() {
    let grid = grid(false);
    let mut search = Search::default();
    let mut close = |to: f32, expected: f32| {
        let back = WayBack {
            search: &mut search,
            half: HALF,
        };
        let way = back.plan(&grid, v(100.0, 200.0), v(to, 200.0), expected, &[]);
        way.map(|way| same(&way, &[v(to, 200.0)]))
    };
    assert_eq!(close(300.0, 134.0), Some(true));
    assert_eq!(close(300.0, 132.0), None);
    assert_eq!(close(200.0, 40.0), Some(true));
    assert_eq!(close(200.0, 30.0), None);
}

/// A rejoin lasts until the unit reaches its point or plans a new path. On the leg from (200, 100) to (420, 100), from
/// (250, 120), the unit rejoins at (378, 100); once it is past that point, heading for (420, 100) on a leg from there
/// (as `movement::follow` hands it on), the rejoin is over. A new path ends another.
#[test]
fn a_rejoin_lasts_until_the_unit_reaches_its_point_or_plans_a_new_path() {
    let grid = grid(false);
    let path = [v(200.0, 100.0), v(420.0, 100.0)];
    let mut reached = on(&path);
    let mut replanned = on(&path);
    for mover in [&mut reached, &mut replanned] {
        assert_eq!(check(&grid, v(250.0, 120.0), mover, 2), Deviation::Rejoins);
    }
    (reached.next, reached.leg_start) = (2, v(378.0, 100.0));
    assert_eq!(check(&grid, v(380.0, 100.0), &mut reached, 3), Deviation::Within);
    replanned.follow(path.to_vec(), path[1], 0);
    assert_eq!((reached.rejoin, replanned.rejoin), (None, None));
}

/// A rejoin lasts until the unit passes its point, wherever the point lies in its path: the waypoints of a turn from
/// the way it faces onto the rejoin leg, which go before the point (`movement::turns`), don't end it. On the leg from
/// (200, 100) to (420, 100), from (250, 120), the unit rejoins at (378, 100), and a turn onto the rejoin leg puts
/// waypoints at (280, 116) and (310, 110) before the point. Heading for each, on its arc, the unit is still rejoining,
/// and its staggered check skips to the point and no farther. Past the point, the rejoin is over.
#[test]
fn a_turn_onto_a_rejoin_leg_leaves_the_rejoin_on_until_the_unit_passes_its_point() {
    let grid = grid(false);
    let path = [v(200.0, 100.0), v(420.0, 100.0)];
    let mut mover = on(&path);
    assert_eq!(check(&grid, v(250.0, 120.0), &mut mover, 2), Deviation::Rejoins);
    let point = v(378.0, 100.0);
    assert!(same(&mover.path, &[path[0], point, path[1]]), "{:?}", mover.path);
    // The turn's waypoints, as `movement::turns::first` puts them in before the point.
    let turn = [v(280.0, 116.0), v(310.0, 110.0)];
    mover.path.splice(1..1, turn);
    (mover.turn_end, mover.turn_onto) = (3, true);
    let legs = [(1, v(250.0, 120.0), v(265.0, 118.0)), (2, turn[0], v(295.0, 113.0))];
    for (tick, (next, leg_start, at)) in (3..).zip(legs) {
        (mover.next, mover.leg_start) = (next, leg_start);
        assert_eq!(check(&grid, at, &mut mover, tick), Deviation::Within, "{at}");
        assert!(
            mover.rejoin.is_some(),
            "heading for waypoint {next}, of the turn, it still rejoins"
        );
    }
    let version = mover.nav_version;
    staggered_check(&grid, v(295.0, 113.0), Vec2::splat(16.0), &mut mover, version, 5);
    assert_eq!(mover.next, 3, "its staggered check skips to the point, no farther");
    (mover.next, mover.leg_start) = (4, point);
    assert_eq!(check(&grid, v(380.0, 100.0), &mut mover, 6), Deviation::Within);
    assert_eq!(mover.rejoin, None, "past its point, the rejoin is over");
}

/// A rejoin point passed over, the unit still off its route (a wheeled unit's waypoint inside its turning circle), is
/// not chosen again on that leg. The route runs from (200, 100) to (420, 100), then to (420, 400). From (250, 120) the
/// unit rejoins at (378, 100); it passes over that point at (300, 130), 30 su off its route, and heads for (420, 100)
/// on a leg from there. At (330, 150), 27 su off that leg and 50 su off its route, it chooses no other point; 70 su
/// off its route, it plans a new path. Back within 8 su of its route, at (400, 104), it has rejoined: pushed off its
/// leg again, at (400, 115), it rejoins once more. Reaching (420, 100) ends the leg, and the rejoin with it.
#[test]
fn a_rejoin_point_passed_over_off_the_route_is_not_chosen_again_on_that_leg() {
    let grid = grid(false);
    let path = [v(200.0, 100.0), v(420.0, 100.0), v(420.0, 400.0)];
    let mut mover = on(&path);
    assert_eq!(check(&grid, v(250.0, 120.0), &mut mover, 2), Deviation::Rejoins);
    let rejoined = [v(200.0, 100.0), v(378.0, 100.0), v(420.0, 100.0), v(420.0, 400.0)];
    assert!(same(&mover.path, &rejoined), "{:?}", mover.path);
    (mover.next, mover.leg_start) = (2, v(300.0, 130.0));
    for (at, tick) in [(v(300.0, 130.0), 3), (v(330.0, 150.0), 4)] {
        assert_eq!(check(&grid, at, &mut mover, tick), Deviation::Within, "{at}");
        assert!(same(&mover.path, &rejoined) && mover.next == 2, "{:?}", mover.path);
        assert!(mover.rejoin.is_some(), "{at}");
    }
    let mut far = mover.clone();
    assert_eq!(check(&grid, v(330.0, 170.0), &mut far, 5), Deviation::Far);
    assert_eq!(
        (far.path_state, far.rejoin),
        (PathState::Wanted { since: 5, group: None }, None)
    );
    let mut on_leg = mover.clone();
    (on_leg.next, on_leg.leg_start) = (3, v(420.0, 100.0));
    assert_eq!(check(&grid, v(425.0, 200.0), &mut on_leg, 5), Deviation::Within);
    assert_eq!(on_leg.rejoin, None);
    assert_eq!(check(&grid, v(400.0, 104.0), &mut mover, 5), Deviation::Within);
    assert_eq!(mover.rejoin, None);
    assert_eq!(check(&grid, v(400.0, 115.0), &mut mover, 6), Deviation::Rejoins);
    assert!(
        mover
            .rejoin
            .is_some_and(|rejoin| rejoin.point.x == 420.0 && rejoin.point.y > 200.0)
    );
}

/// Terrain across the line from the unit's centre to its rejoin point is walked round: the unit plans its way back
/// (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4). The route runs from (250, 100) to
/// (400, 100) above the wall's top end (y = 128), then down its right side to (400, 400). From (300, 140), beside the
/// wall's left face and 40 su off its leg, nearest (300, 100): 100 su to the corner and 28 su down, (400, 128). The
/// line there is at y = 140 − 12 × 20 / 100 = 137.6 at the wall's left face (x = 320), inside it. The way back rounds
/// the wall's top end, above y = 128, its box clear of the wall on every leg, and the route goes on from the point.
#[test]
fn terrain_across_the_line_to_the_rejoin_point_is_walked_round_on_a_planned_way_back() {
    let grid = grid(true);
    let path = [v(250.0, 100.0), v(400.0, 100.0), v(400.0, 400.0)];
    let (at, point) = (v(300.0, 140.0), v(400.0, 128.0));
    assert!(!nav::los(&grid, Vec2::ZERO, at, point));
    let mut mover = on(&path);
    assert_eq!(check(&grid, at, &mut mover, 2), Deviation::Rejoins);
    let ahead = mover.rejoin_ahead().unwrap();
    assert!(same(&mover.path[ahead..], &[point, path[2]]), "{:?}", mover.path);
    let way = &mover.path[1..=ahead];
    assert!(
        way.iter().any(|p| p.y < 128.0),
        "round the wall's top end: {:?}",
        mover.path
    );
    let mut legs = std::iter::once(at).chain(way.iter().copied()).zip(way.iter().copied());
    assert!(legs.all(|(a, b)| nav::los(&grid, HALF, a, b)), "{:?}", mover.path);
}

/// A way back to the route's end ends the path there. On the leg from (200, 100) to (420, 100), its end, which passes
/// above the wall's top end (y = 128), from (300, 120), 20 su off: nearest (300, 100), 120 su from the end, so the end
/// is the rejoin point. The box's line to it is at y = 120 − 20 × 8 / 120 ≈ 118.7 at x = 308, inside the wall inflated
/// by the box's half (12 su) to y = 116, though the centre's stays above y = 120, clear of it: the way back rounds the
/// corner, its box clear on every leg from where the unit stands, and ends at the route's end, the path's last point.
#[test]
fn a_way_back_to_the_route_s_end_rounds_a_corner_the_box_grazes_and_ends_the_path_there() {
    let grid = grid(true);
    let path = [v(200.0, 100.0), v(420.0, 100.0)];
    let at = v(300.0, 120.0);
    assert!(!nav::los(&grid, HALF, at, path[1]) && nav::los(&grid, Vec2::ZERO, at, path[1]));
    let mut mover = on(&path);
    assert_eq!(check(&grid, at, &mut mover, 2), Deviation::Rejoins);
    let ahead = mover.rejoin_ahead().unwrap();
    assert!(
        ahead > 1 && ahead + 1 == mover.path.len(),
        "round the corner: {:?}",
        mover.path
    );
    assert!(same(&mover.path[ahead..], &path[1..]), "{:?}", mover.path);
    assert_eq!((mover.next, mover.leg_start), (1, at));
    let way = &mover.path[1..=ahead];
    let mut legs = std::iter::once(at).chain(way.iter().copied()).zip(way.iter().copied());
    assert!(legs.all(|(a, b)| nav::los(&grid, HALF, a, b)), "{:?}", mover.path);
}

/// A path the deviation check asked for keeps the stuck clock as it stands when the path is handed over
/// (`best_remaining`, `last_progress`); any other new path measures progress afresh, `best_remaining` back to its
/// maximum, while `last_progress` runs on. The unit stands 70 su off its leg from (200, 100) to (420, 100), beyond 1
/// grid unit.
#[test]
fn a_deviation_repath_keeps_the_stuck_clock_and_another_new_path_measures_afresh() {
    let path = [v(200.0, 100.0), v(420.0, 100.0)];
    let at = v(250.0, 30.0);
    for deviated in [true, false] {
        let mut mover = on(&path);
        (mover.best_remaining, mover.last_progress) = (150.0, 5);
        if deviated {
            assert_eq!(check(&grid(false), at, &mut mover, 9), Deviation::Far);
        } else {
            mover.repath(9);
        }
        mover.follow(vec![at, path[1]], path[1], 0);
        let best = if deviated { 150.0 } else { f32::MAX };
        assert_eq!(
            (mover.best_remaining, mover.last_progress, mover.keeps_clock),
            (best, 5, false),
            "{deviated}"
        );
    }
}

/// Within the tolerance nothing happens, even with the line to the waypoint cut: the stuck clock's re-route covers
/// that unit (`staggered_check`, rule 3). The leg from (200, 110) to (420, 110) runs 6 su clear of the wall inflated
/// to y = 116; from (300, 118), 8 su off it, the line to the waypoint is at y = 118 − 8 × 8 / 120 ≈ 117.5 at x = 308,
/// inside the inflated wall.
#[test]
fn within_the_tolerance_a_unit_plans_nothing_even_behind_the_end_of_a_wall() {
    let grid = grid(true);
    let path = [v(200.0, 110.0), v(420.0, 110.0)];
    let mut mover = on(&path);
    let at = v(300.0, 118.0);
    assert!(!nav::los(&grid, HALF, at, path[1]));
    assert_eq!(check(&grid, at, &mut mover, 2), Deviation::Within);
    assert_eq!(mover.path_state, PathState::Ready);
}

/// The steering doesn't skip past a rejoin point: the unit heads back to its planned route there, and keeps that route
/// until it reaches it. Rejoining at (378, 100) on the leg from (200, 100) to (420, 100), from (250, 120), where it
/// sees the leg's end, it still heads for the rejoin point after its staggered check.
#[test]
fn the_steering_heads_for_a_rejoin_point_without_skipping_it() {
    let grid = grid(false);
    let path = [v(200.0, 100.0), v(420.0, 100.0)];
    let at = v(250.0, 120.0);
    let mut mover = on(&path);
    assert_eq!(check(&grid, at, &mut mover, 2), Deviation::Rejoins);
    assert!(nav::los(&grid, HALF, at, path[1]));
    staggered_check(&grid, at, HALF, &mut mover, 0, 2);
    assert_eq!((mover.next, mover.rejoin.is_some()), (1, true));
}

/// A unit plans its way back by its box ([`WayBack`]), a walker as a vehicle does, not on the line from its centre.
/// Above the wall's top end (y = 128), on the leg from (200, 100) to (420, 100), from (260, 140), 40 su off: nearest
/// (260, 100), so the rejoin point is (388, 100). The centre's line to it passes above the wall's corner, (320, 128);
/// the box's line grazes the corner. The way back rounds the corner, its box clear of the wall on every leg from where
/// the unit stands, the point its last waypoint and the route going on beyond it as planned.
#[test]
fn a_unit_off_its_route_plans_its_way_back_round_a_corner_by_its_box() {
    let grid = grid(true);
    let path = [v(200.0, 100.0), v(420.0, 100.0), v(420.0, 400.0)];
    let (at, point) = (v(260.0, 140.0), v(388.0, 100.0));
    assert!(nav::los(&grid, Vec2::ZERO, at, point) && !nav::los(&grid, HALF, at, point));
    let mut mover = on(&path);
    assert_eq!(check(&grid, at, &mut mover, 2), Deviation::Rejoins);
    let ahead = mover.rejoin_ahead().unwrap();
    assert!(ahead > 1, "a way back round the corner: {:?}", mover.path);
    assert!(
        same(&mover.path[ahead..], &[point, path[1], path[2]]),
        "{:?}",
        mover.path
    );
    assert_eq!((mover.next, mover.leg_start), (1, at));
    let way = &mover.path[1..=ahead];
    let mut legs = std::iter::once(at).chain(way.iter().copied()).zip(way.iter().copied());
    assert!(legs.all(|(a, b)| nav::los(&grid, HALF, a, b)), "{:?}", mover.path);
}

/// With no way back close by, a unit plans a new path at once. Its route from (200, 300) to (450, 300), planned
/// without the wall, crosses it; from (280, 330), 30 su off, it left its route at (280, 300), and the rejoin
/// point is (408, 300), past the wall. The way it expects back is 30 + 128 = 158 su, so its way back may be
/// 1.5 × 158 = 237 su long (more than 158 + 64), about 3.7 grid units; the way round the wall's top end is some 7.6,
/// its tile path 9 orthogonal steps, past the search's cap.
#[test]
fn a_unit_with_no_way_back_close_by_plans_a_new_path() {
    let grid = grid(true);
    let path = [v(200.0, 300.0), v(450.0, 300.0)];
    let at = v(280.0, 330.0);
    let round = nav::find_path(&grid, &mut Search::default(), HALF, at, v(408.0, 300.0), &[]).unwrap();
    assert!(!round.retargeted && round.waypoints.iter().any(|p| p.y < 128.0));
    let mut mover = on(&path);
    assert_eq!(check(&grid, at, &mut mover, 2), Deviation::LineCut);
    assert_eq!(
        (mover.path_state, mover.path.len()),
        (PathState::Wanted { since: 2, group: None }, 0)
    );
}

/// A route that holds a point twice in a row (where a leg left earlier ends at the waypoint the path goes on from):
/// what a rejoin keeps aside of it, the part the unit left, holds each point once (`Mover::rejoin_at`).
#[test]
fn a_rejoin_keeps_each_point_it_left_once() {
    let mut mover = on(&[v(100.0, 100.0), v(300.0, 100.0), v(300.0, 300.0)]);
    let route = [
        v(100.0, 100.0),
        v(200.0, 100.0),
        v(200.0, 100.0),
        v(300.0, 100.0),
        v(300.0, 300.0),
    ];
    mover.rejoin_at(v(220.0, 120.0), &route, 1, &[v(260.0, 100.0)], 3, v(220.0, 100.0));
    let rejoin = mover.rejoin.as_ref().expect("a rejoin");
    assert_eq!(rejoin.left, [v(200.0, 100.0)]);
    assert_eq!(
        &mover.path[usize::from(mover.next)..],
        [v(260.0, 100.0), v(300.0, 100.0), v(300.0, 300.0)]
    );
}
