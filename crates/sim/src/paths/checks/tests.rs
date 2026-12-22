//! The deviation check (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4) and where a
//! unit's leg begins, on a grid alone, without a game. The scenes are `crates/sim/tests/movement_deviation.rs`.

use super::*;
use crate::map::Map;
use crate::mover::MoveGoal;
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

/// The leg from (200, 100) to its waypoint (420, 100) passes above the wall's top end: the wall, inflated by the box's
/// half (12 su), reaches up to y = 116 from x = 308 to 396, 16 su from the leg. Each place is tried in tick 2:
///
/// - (300, 108), 8 su off: within the tolerance, nothing;
/// - (250, 120), 20 su off: its line to (420, 100) is at y = 120 − 20 × 58 / 170 ≈ 113.2 where it reaches x = 308,
///   and rises on from there, clear of the wall: it rejoins, with no new path;
/// - (250, 36), 64 su off, 1 grid unit and no more, its line clear: it rejoins;
/// - (250, 30), 70 su off, more than 1 grid unit, its line clear: a new path at once;
/// - (300, 120), 20 su off, a little behind the wall's end: its line is at y = 120 − 20 × 8 / 120 ≈ 118.7 at x = 308,
///   inside the inflated wall: a new path at once.
///
/// A new path doesn't count against the leg's repath cap.
#[test]
fn a_unit_off_its_leg_rejoins_up_to_one_grid_unit_with_a_clear_line_and_plans_again_beyond() {
    let grid = grid(true);
    let path = [v(200.0, 100.0), v(420.0, 100.0)];
    for (at, off, plans) in [
        (v(300.0, 108.0), 8.0, false),
        (v(250.0, 120.0), 20.0, false),
        (v(250.0, 36.0), 64.0, false),
        (v(250.0, 30.0), 70.0, true),
        (v(300.0, 120.0), 20.0, true),
    ] {
        let mut mover = on(&path);
        assert_eq!(deviation(mover.leg_start, path[1], at), off, "{at}");
        assert_eq!(deviation_check(&grid, at, HALF, &mut mover, 2), plans, "{at}");
        if plans {
            let wanted = PathState::Wanted { since: 2, group: None };
            let cap = on(&path).repaths_left;
            assert_eq!(
                (mover.path_state, mover.path.len(), mover.repaths_left),
                (wanted, 0, cap),
                "{at}"
            );
        } else {
            assert_eq!((mover.path_state, mover.next), (PathState::Ready, 1), "{at}");
            assert_eq!(mover.path, path, "{at}");
        }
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
    assert!(!deviation_check(&grid, at, HALF, &mut mover, 2));
    assert_eq!(mover.path_state, PathState::Ready);
}
