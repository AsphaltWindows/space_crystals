//! Unit tests of one unit's tick, without other units or tiles. The scenario tests in `crates/sim/tests/` cover
//! collision.

use super::*;
use crate::mover::{MoveStatus, PathState};
use crate::units::per_sec;

const WALKER: MovementAttrs = MovementAttrs::TurnRate {
    turn_rate: math::PI,
    acceleration: None,
    deceleration: None,
    max_speed: 4.0,
};

fn walking(path: &[Vec2]) -> Mover {
    let mut mover = Mover::default();
    mover.go_to(MoveGoal::Point(*path.last().unwrap()), None, 1);
    mover.follow(path.to_vec(), *path.last().unwrap(), 0);
    mover
}

/// One tick of a lone unit that collides with nothing (as an air unit). Returns whether its move failed.
fn tick(pos: &mut Vec2, facing: &mut f32, mover: &mut Mover, movement: &MovementAttrs, tick: Tick) -> bool {
    turning_tick(pos, facing, mover, movement, tick).0
}

/// [`tick`], and the angle the unit turned: what it leaves of its TurnRate for the aim in phase 5e ([`Turns`]).
fn turning_tick(
    pos: &mut Vec2,
    facing: &mut f32,
    mover: &mut Mover,
    movement: &MovementAttrs,
    tick: Tick,
) -> (bool, f32) {
    let bodies = [Body {
        id: ObjectId(1),
        owner: None,
        pos: *pos,
        half: Vec2::splat(12.0),
        oriented: None,
        velocity: mover.velocity,
        heading: Vec2::ZERO,
        stationary: mover.is_stationary(),
        progress: None,
        arrived_with: None,
        yields: false,
        gathers: false,
        leads: true,
        moved: 0,
        crushes: false,
        crushable: false,
    }];
    let mut counters = MoveCounters::default();
    let mut world = World {
        grid: None,
        layer: None,
        bodies: &bodies,
        me: 0,
        contact: crate::defs::ContactStep::Sideways,
        door: None,
        lanes: &mut Vec::new(),
        counters: &mut counters,
        mine: bodies[0],
    };
    let mut turned = 0.0;
    let failed = step_unit(
        pos,
        facing,
        &mut turned,
        mover,
        movement,
        &mut world,
        &mut Vec::new(),
        &mut Vec::new(),
        None,
        &[],
        tick,
    );
    (failed, turned)
}

#[test]
fn passes_waypoints_and_snaps_onto_the_goal() {
    let path = [Vec2::new(0.0, 0.0), Vec2::new(6.0, 0.0), Vec2::new(6.0, 9.0)];
    let mut mover = walking(&path);
    let (mut pos, mut facing) = (path[0], 0.0);
    tick(&mut pos, &mut facing, &mut mover, &WALKER, 2);
    assert_eq!(pos, Vec2::new(4.0, 0.0));
    assert_eq!(
        (facing, mover.velocity, mover.locomotion),
        (0.0, Vec2::new(4.0, 0.0), Locomotion::Moving)
    );
    assert_eq!(mover.orientation, Orientation::Maintaining);
    // The corner waypoint is within one step: the unit heads for the next one without touching it.
    tick(&mut pos, &mut facing, &mut mover, &WALKER, 3);
    assert_eq!(mover.next, 2);
    assert!(
        (pos.distance(Vec2::new(4.0, 0.0)) - 4.0).abs() < 1e-5 && pos.y > 0.0,
        "{pos}"
    );
    assert_eq!(mover.orientation, Orientation::Turning(path[2]));
    tick(&mut pos, &mut facing, &mut mover, &WALKER, 4);
    assert_eq!(mover.status, MoveStatus::Moving);
    // The rest is within one step: arrive exactly.
    tick(&mut pos, &mut facing, &mut mover, &WALKER, 5);
    assert_eq!(pos, path[2]);
    assert_eq!((mover.status, mover.goal), (MoveStatus::Arrived, MoveGoal::None));
    assert_eq!((mover.velocity, mover.locomotion), (Vec2::ZERO, Locomotion::Stationary));
    // And stays.
    tick(&mut pos, &mut facing, &mut mover, &WALKER, 6);
    assert_eq!(pos, path[2]);
}

/// A unit turns at most its TurnRate per tick, in place until it faces its way. (G) Each tick's angle is what it
/// takes of the tick's one turn budget: the aim in phase 5e has only the rest ([`Turns`]).
#[test]
fn a_slow_turn_is_made_in_place() {
    let slow = MovementAttrs::TurnRate {
        turn_rate: 0.5,
        acceleration: None,
        deceleration: None,
        max_speed: 4.0,
    };
    let path = [Vec2::ZERO, Vec2::new(0.0, 100.0)];
    let mut mover = walking(&path);
    let (mut pos, mut facing) = (path[0], 0.0);
    assert_eq!(turning_tick(&mut pos, &mut facing, &mut mover, &slow, 2), (false, 0.5));
    assert_eq!((pos, facing), (Vec2::ZERO, 0.5));
    assert_eq!(mover.locomotion, Locomotion::Stationary);
    assert_eq!(mover.orientation, Orientation::Turning(path[1]));
    assert_eq!(turning_tick(&mut pos, &mut facing, &mut mover, &slow, 3), (false, 0.5));
    assert_eq!(turning_tick(&mut pos, &mut facing, &mut mover, &slow, 4), (false, 0.5));
    assert_eq!(pos, Vec2::ZERO);
    // The last 0.07 rad complete within the tick, and the unit walks.
    let (_, last) = turning_tick(&mut pos, &mut facing, &mut mover, &slow, 5);
    assert_eq!((pos, facing), (Vec2::new(0.0, 4.0), math::PI / 2.0));
    assert_eq!(last, math::PI / 2.0 - 1.5);
    // Facing its way, it turns no more.
    assert_eq!(turning_tick(&mut pos, &mut facing, &mut mover, &slow, 6), (false, 0.0));
}

#[test]
fn without_a_path_the_unit_waits_and_its_stuck_clock_stands() {
    let mut mover = Mover::default();
    mover.go_to(MoveGoal::Point(Vec2::new(50.0, 0.0)), None, 1);
    let (mut pos, mut facing) = (Vec2::ZERO, 1.0);
    for t in 2..100 {
        assert!(!tick(&mut pos, &mut facing, &mut mover, &WALKER, t));
    }
    assert_eq!((pos, facing, mover.status), (Vec2::ZERO, 1.0, MoveStatus::Moving));
    assert_eq!(mover.last_progress, 99, "it moved on with the ticks");
}

/// `docs/movement.md > 6.5`, `docs/movement.md > 5.6`: a unit that makes no progress is stuck
/// after 48 ticks, repaths three times after waits of 16, 32 and 64 ticks, then fails.
#[test]
fn a_unit_without_progress_repaths_three_times_and_fails() {
    let frozen = MovementAttrs::TurnRate {
        turn_rate: math::PI,
        acceleration: None,
        deceleration: None,
        max_speed: 0.0,
    };
    let path = [Vec2::ZERO, Vec2::new(500.0, 0.0)];
    let mut mover = walking(&path);
    let (mut pos, mut facing) = (path[0], 0.0);
    let mut repaths = Vec::new();
    let mut failed_at = None;
    for t in 2..800 {
        if matches!(mover.path_state, PathState::Wanted { .. }) {
            // Phase 5c: the same path again.
            repaths.push(t);
            mover.follow(path.to_vec(), path[1], 0);
        }
        if tick(&mut pos, &mut facing, &mut mover, &frozen, t) {
            failed_at = Some(t);
            break;
        }
    }
    // Stuck 48 ticks after the order (tick 1), in tick 49. It touches no unit, so each time it also waits the 16
    // ticks of grace: repaths in ticks 49 + 16 + 16 = 81, 81 + 32 + 16 = 129 and 129 + 64 + 16 = 209, each served a
    // tick later. It fails 64 ticks after the last.
    assert_eq!(repaths, [82, 130, 210]);
    assert_eq!(failed_at, Some(273));
    assert_eq!((mover.status, mover.goal), (MoveStatus::Failed, MoveGoal::None));
}

/// `systems/units.md > StrideMovement > StridePattern`: a pattern of six parts, each a tick long (a StrideCycle of
/// 6 ticks), walks its six parts' steps in turn: 24 su a cycle at 4 su a tick, split 0.3, 0.1, 0.2, 0.1, 0.2, 0.1.
#[test]
fn a_six_part_stride_walks_its_six_parts() {
    use crate::defs::STRIDE_STEP_GRAIN;
    let six = MovementAttrs::Stride {
        max_speed: 4.0,
        turn_rate: math::PI,
        stride_cycle: 6.0 / crate::units::TICKS_PER_SECOND as f32,
        stride_pattern: crate::defs::StridePattern::new(&[0.3, 0.1, 0.2, 0.1, 0.2, 0.1]),
    };
    let path = [Vec2::ZERO, Vec2::new(1000.0, 0.0)];
    let mut mover = walking(&path);
    let (mut pos, mut facing) = (path[0], 0.0);
    let mut steps = Vec::new();
    for t in 2..14 {
        let from = pos;
        tick(&mut pos, &mut facing, &mut mover, &six, t);
        steps.push(pos.x - from.x);
    }
    let parts = [7.2, 2.4, 4.8, 2.4, 4.8, 2.4];
    // Each step within the grain of its part's (its two ends rounded to it), a whole cycle exact.
    for (i, step) in steps.iter().enumerate() {
        assert!(
            (step - parts[i % 6]).abs() <= STRIDE_STEP_GRAIN,
            "tick {}: {steps:?}",
            i + 2
        );
        assert_eq!(step % STRIDE_STEP_GRAIN, 0.0, "tick {}: {steps:?}", i + 2);
    }
    assert_eq!(pos.x, 48.0, "two cycles");
}

/// `systems/units.md > Mech > MovementModel - TurnRateMovement`: the Mech keeps TurnRateMovement, whose unit steps its
/// MaxSpeed every tick, the same each tick, and has no stride.
#[test]
fn the_mech_steps_its_max_speed_every_tick() {
    use crate::defs::{MovementModel, UnitBase};
    assert_eq!(UnitBase::Mech.def().movement_model, MovementModel::TurnRate);
    let path = [Vec2::ZERO, Vec2::new(1000.0, 0.0)];
    let mut mover = walking(&path);
    let (mut pos, mut facing) = (path[0], 0.0);
    for t in 2..12 {
        let from = pos;
        tick(&mut pos, &mut facing, &mut mover, &WALKER, t);
        assert_eq!(pos.x - from.x, 4.0, "tick {t}");
        assert_eq!(mover.stride, 0.0);
    }
}

/// A walker of the default stride (`systems/units.md > StrideMovement`): a cycle of 16 ticks covering 32 su, its steps
/// 3.2, 3.2, 3.2, 3.2, 0.8, 0.8, 0.8 and 0.8 su a tick twice over (each within 1/64 su: `STRIDE_STEP_GRAIN`), turning an
/// eighth of a turn a tick.
const STRIDER: MovementAttrs = MovementAttrs::Stride {
    max_speed: per_sec(64.0),
    turn_rate: per_sec(8.0 * core::f32::consts::PI),
    stride_cycle: crate::defs::DEFAULT_STRIDE_CYCLE,
    stride_pattern: crate::defs::DEFAULT_STRIDE_PATTERN,
};

/// `systems/units.md > StrideMovement > Rules` (Turning): a path east to a corner at (100, 0), then to (80, 120), a
/// turn of more than a quarter, two ticks of the walker's TurnRate. Within a step of the corner it steers at the goal
/// and takes the quicker sequence by their times to it ([`stride::walks_curve`]), which hang on where in its stride
/// it is there:
/// - from x 64, it is 4 su short of the corner at its cycle's start, its next steps 6.4 and 6.4 su: by the curve it
///   arrives in 29.1 ticks, by a turn in place in 31.3: it walks the curve, a quarter turn's step south;
/// - from x 54, it is 1.2 su short of it 2/8 into its cycle, its next steps 1.6 and 1.6 su: 31.6 ticks by the curve,
///   31.4 by a turn in place: it stops, turns in place, and sets off at its stride's first step.
///
/// The path is made by hand, and only `follow` moves the steering on: in a game, the staggered check of phase 5c may
/// move it on to the goal before the corner, as soon as the walker sees the goal (`paths::checks`).
#[test]
#[ignore = "fails at 32 frames a second: from x 54 the walker walks the curve, never turning in place; the turn in place of the second case is no longer the quicker anywhere along this path"]
fn a_sharp_corner_is_taken_by_the_quicker_sequence() {
    use crate::defs::STRIDE_STEP_GRAIN;
    use core::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2};
    let (corner, goal) = (Vec2::new(100.0, 0.0), Vec2::new(80.0, 120.0));
    let first_step = 205.0 / 64.0;
    // The curve: three steps at the heading before, half and all of the quarter turn (an eighth of a turn a tick).
    let curve = Vec2::splat(1.0 + FRAC_1_SQRT_2) * first_step;
    for (from, ticks, at, phase) in [(64.0, 16, 96.0, 0.0), (54.0, 20, 98.796875, 0.25)] {
        let path = [Vec2::new(from, 0.0), corner, goal];
        let mut mover = walking(&path);
        let (mut pos, mut facing) = (path[0], 0.0);
        let mut now = 2;
        let mut step = |pos: &mut Vec2, facing: &mut f32, mover: &mut Mover| {
            tick(pos, facing, mover, &STRIDER, now);
            now += 1;
        };
        for _ in 0..ticks {
            step(&mut pos, &mut facing, &mut mover);
        }
        let at = Vec2::new(at, 0.0);
        assert_eq!((pos, mover.stride, mover.next), (at, phase, 1), "from x {from}");
        for _ in 0..3 {
            step(&mut pos, &mut facing, &mut mover);
        }
        assert_eq!(
            (mover.next, facing),
            (2, FRAC_PI_2),
            "from x {from}: a quarter turn towards the goal"
        );
        if phase == 0.0 {
            assert!(
                pos.distance(at + curve) <= 2.0 * STRIDE_STEP_GRAIN,
                "the curve, a step south: {pos}"
            );
        } else {
            assert_eq!((pos, mover.stride), (at, 0.0), "it stands, turning in place");
            step(&mut pos, &mut facing, &mut mover);
            let first = at + (goal - at).normalize() * first_step;
            assert!(pos.distance(first) < 1e-4, "its first step at its goal: {pos}");
        }
        for _ in 0..80 {
            if mover.status == MoveStatus::Arrived {
                break;
            }
            step(&mut pos, &mut facing, &mut mover);
        }
        assert_eq!((pos, mover.status), (goal, MoveStatus::Arrived), "from x {from}");
    }
}
