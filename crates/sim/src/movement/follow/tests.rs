//! One unit's ticks against tiles, without a game: a DragMovement unit's creep along an obstacle and the stuck clock,
//! and a wheeled unit on a way its behaviour handed it ([`Mover::way`]). The scenario tests are
//! `crates/sim/tests/movement_drag/`.

use core::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8};

use super::*;
use crate::defs::ObjectKind;
use crate::map::Map;
use crate::movement::MoveCounters;
use crate::movement::space::Body;
use crate::movement::tracked::Tracked;
use crate::nav::{Nav, NavClass, NavRules};
use crate::units::{per_sec, per_sec2};
const MAX_REPATHS: u8 = crate::tuning::movement::BUILTIN.max_repaths;

/// `factions/colonists/units/drone.md > UnitBaseAttributes[HoverVehicle]` (`movement/drag/tests.rs` checks them against
/// the Drone's def).
const DRONE: MovementAttrs = MovementAttrs::Drag {
    forward_acceleration: per_sec2(345.6),
    omni_directional_acceleration: per_sec2(115.2),
    drag_ratio: per_sec(2.4),
    turn_rate: per_sec(4.0 * core::f32::consts::PI),
};

/// A Drone rests against a wall to its south, and its steering target lies far east and a little south, behind the
/// wall's line: every tick its move runs into the wall, the blocked part is dropped and its velocity is 0, so it creeps
/// east at single-tick acceleration, where a free Drone would be at 6 su a tick: its thrust, 0.45 su a tick², scaled
/// for a tick by `(1 − keep) ÷ DragRatio`, `keep = (1 − 2 × DragRatio)^½` at 32 ticks a second (`movement::drag`),
/// 0.4683 su a tick, of which its step east keeps more than 7/8, its facing a few degrees off the wall's line. For 400
/// ticks, four times the give-up time, it is never stuck, asks for no other route and doesn't fail: it is getting
/// closer all the while.
#[test]
fn a_drone_creeping_along_a_wall_makes_progress_and_never_gives_up() {
    let MovementAttrs::Drag {
        forward_acceleration,
        omni_directional_acceleration,
        drag_ratio,
        ..
    } = DRONE
    else {
        unreachable!("the Drone drives by its DragMovement");
    };
    let keep = (1.0 - 2.0 * drag_ratio).sqrt();
    let creep = (forward_acceleration + omni_directional_acceleration) * (1.0 - keep) / drag_ratio;
    assert!((creep - 0.4683).abs() < 1e-4, "{creep}");
    let least = 0.875 * creep;
    let rows = [".".repeat(48), ".".repeat(48), "M".repeat(48), "M".repeat(48)];
    let map = Map::from_ascii(&rows.join("\n")).unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::GroundRugged, 1)], NavRules::default());
    let grid = nav.grid(NavClass::GroundRugged, 1).unwrap();
    let half = Vec2::splat(18.0);
    // Its box rests on the wall, which begins at y = 128.
    let start = Vec2::new(96.0, 128.0 - half.y);
    let target = Vec2::new(2900.0, start.y + 150.0);
    let mut mover = Mover::default();
    mover.go_to(MoveGoal::Point(target), None, 1);
    mover.follow(vec![start, target], target, 0);
    let (mut pos, mut facing) = (start, 0.0);
    let mut counters = MoveCounters::default();
    for tick in 1..=400 {
        let bodies = [Body {
            id: ObjectId(1),
            owner: None,
            pos,
            half,
            oriented: None,
            radius: None,
            velocity: mover.velocity,
            heading: target - pos,
            stationary: mover.is_stationary(),
            progress: Some(mover.last_progress),
            arrived_with: None,
            yields: false,
            gathers: false,
            leads: true,
            leg_began: None,
            moved: 0,
            crushes: false,
            crushable: false,
        }];
        let mut world = World {
            grid: Some(grid),
            layer: None,
            bodies: &bodies,
            me: 0,
            contact: crate::defs::ContactStep::Sideways,
            door: None,
            lanes: &mut Vec::new(),
            counters: &mut counters,
            mine: bodies[0],
        };
        let from = pos;
        let failed = step_unit_on(
            &mut pos,
            &mut facing,
            &mut 0.0,
            &mut mover,
            &DRONE,
            Terms::default(),
            &mut world,
            &mut Vec::new(),
            &mut Vec::new(),
            None,
            &[],
            tick,
        );
        let step = pos - from;
        assert!(!failed && mover.status == MoveStatus::Moving, "tick {tick}: {mover:?}");
        assert_eq!(pos.y, start.y, "tick {tick}: along the wall, never into it");
        assert!(
            step.x > least && step.x <= creep + 1e-4,
            "tick {tick}: single-tick acceleration: {step}"
        );
        assert_eq!(mover.momentum, Vec2::ZERO, "tick {tick}: it met the wall");
        assert!(!mover.is_stuck(tick), "tick {tick}: creeping closer is progress");
        assert_eq!(mover.repaths_left, MAX_REPATHS, "tick {tick}");
        assert_eq!(mover.path_state, PathState::Ready, "tick {tick}");
        assert!(
            tick - mover.last_progress <= 8,
            "tick {tick}: last progress {}",
            mover.last_progress
        );
    }
    assert!(pos.x > start.x + 400.0 * least);
}

/// The Assault Bike's movement numbers (`factions/syndicate/units/assault_bike.md`).
fn bike() -> MovementAttrs {
    ObjectKind::AssaultBike.def().unit.as_ref().expect("a unit").movement
}

/// The Assault Bike's MinimumTurnRadius, su.
fn bike_radius() -> f32 {
    let MovementAttrs::FixedTurnRadius {
        minimum_turn_radius, ..
    } = bike()
    else {
        panic!("the Assault Bike drives by its FixedTurnRadiusMovement");
    };
    minimum_turn_radius
}

/// One tick of a Bike alone on open ground, at `pos` facing `facing` (its box plays no part): whether its move failed.
fn bike_tick(
    grid: &crate::nav::NavGrid,
    counters: &mut MoveCounters,
    pos: &mut Vec2,
    facing: &mut f32,
    mover: &mut Mover,
    tick: Tick,
) -> bool {
    unit_tick(&bike(), grid, counters, pos, facing, mover, tick)
}

/// One tick of a unit that moves by `movement` alone on open ground, as [`bike_tick`]'s Bike.
fn unit_tick(
    movement: &MovementAttrs,
    grid: &crate::nav::NavGrid,
    counters: &mut MoveCounters,
    pos: &mut Vec2,
    facing: &mut f32,
    mover: &mut Mover,
    tick: Tick,
) -> bool {
    unit_tick_with(movement, Terms::default(), grid, counters, pos, facing, mover, tick)
}

/// [`unit_tick`] with the tick's `terms`.
#[expect(
    clippy::too_many_arguments,
    reason = "the unit's state, split into the borrows the step holds"
)]
fn unit_tick_with(
    movement: &MovementAttrs,
    terms: Terms,
    grid: &crate::nav::NavGrid,
    counters: &mut MoveCounters,
    pos: &mut Vec2,
    facing: &mut f32,
    mover: &mut Mover,
    tick: Tick,
) -> bool {
    let bodies = [Body {
        id: ObjectId(1),
        owner: None,
        pos: *pos,
        half: Vec2::splat(12.0),
        oriented: None,
        radius: None,
        velocity: mover.velocity,
        heading: Vec2::from_angle(*facing),
        stationary: mover.is_stationary(),
        progress: Some(mover.last_progress),
        arrived_with: None,
        yields: false,
        gathers: false,
        leads: true,
        leg_began: None,
        moved: 0,
        crushes: false,
        crushable: false,
    }];
    let mut world = World {
        grid: Some(grid),
        layer: None,
        bodies: &bodies,
        me: 0,
        contact: crate::defs::ContactStep::Sideways,
        door: None,
        lanes: &mut Vec::new(),
        counters,
        mine: bodies[0],
    };
    step_unit_on(
        pos,
        facing,
        &mut 0.0,
        mover,
        movement,
        terms,
        &mut world,
        &mut Vec::new(),
        &mut Vec::new(),
        None,
        &[],
        tick,
    )
}

/// A Bike handed a way that turns round on its turning circle, as `orders::approach` hands one ([`Mover::follow_way`]):
/// 4 tiles east, a half circle of its MinimumTurnRadius through a waypoint every eighth of a turn, and 4 tiles back
/// west. It drives the way as planned: the way stays its own, from its start to its end, it passes its waypoints in
/// turn, those along the arc of a turn it begins at a corner in place of the corner's (`super::turns`), one a tick but
/// for the last of an arc's with the waypoint its turn ends at (the arc ends where the Bike heads for that one, which
/// may lie within a step of it, both then within the reach a way's waypoints pass at, [`passed`]), the length left
/// falls every tick, and it arrives at the way's end.
#[test]
fn a_bike_handed_a_way_that_turns_round_at_its_radius_drives_it_as_planned_and_arrives() {
    const TICKS: Tick = 300;
    let map = Map::from_ascii(&vec![".".repeat(24); 16].join("\n")).unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::Ground, 1)], NavRules::default());
    let grid = nav.grid(NavClass::Ground, 1).unwrap();
    let radius = bike_radius();
    let start = Vec2::splat(3.5 * SU_PER_GU);
    // The circle's centre lies south of where the turn begins: the Bike turns clockwise on screen, east to west.
    let centre = start + Vec2::new(4.0 * SU_PER_GU, radius);
    let mut way = vec![start];
    way.extend((0..=4).map(|k| centre + Vec2::from_angle(k as f32 * FRAC_PI_4 - FRAC_PI_2) * radius));
    let end = way[5] - Vec2::X * 4.0 * SU_PER_GU;
    way.push(end);
    // The length of the path `path` left from `pos`, heading for waypoint `next`.
    let left = |path: &[Vec2], pos: Vec2, next: usize| {
        pos.distance(path[next]) + (path[next..].windows(2)).map(|w| w[0].distance(w[1])).sum::<f32>()
    };
    let mut mover = Mover::default();
    mover.go_to(MoveGoal::Point(end), None, 1);
    mover.follow_way(way.clone(), end, 0);
    let (mut pos, mut facing) = (start, 0.0);
    let mut counters = MoveCounters::default();
    let (mut next, mut length) = (usize::from(mover.next), left(&way, start, usize::from(mover.next)));
    let (mut last, mut turn_end) = (way.len() - 1, usize::from(mover.turn_end));
    for tick in 1..=TICKS {
        let failed = bike_tick(grid, &mut counters, &mut pos, &mut facing, &mut mover, tick);
        assert!(!failed, "tick {tick}: its move didn't fail: {mover:?}");
        if mover.status == MoveStatus::Arrived {
            assert!(
                next == last && pos.distance(end) < 1.0,
                "tick {tick}: it arrived at the way's end: {pos}, heading for waypoint {next}"
            );
            assert!(
                counters.turn_waypoints.begun.iter().sum::<u32>() > 0,
                "it turned on waypoints along its arcs"
            );
            return;
        }
        assert_eq!(mover.status, MoveStatus::Moving, "tick {tick}");
        assert!(
            mover.way && mover.path.first() == Some(&start) && mover.path.last() == Some(&end),
            "tick {tick}: the way is still the one it was handed"
        );
        let now = usize::from(mover.next);
        assert!(
            (next..=next + 1).contains(&now) || (now == next + 2 && turn_end == next + 1),
            "tick {tick}: it passes one waypoint a tick, but an arc's last with its turn's end: from {next} to {now}"
        );
        let then = length;
        length = left(&mover.path, pos, now);
        assert!(
            length < then,
            "tick {tick}: the length left fell: {then:.1} to {length:.1} su"
        );
        (next, last, turn_end) = (now, mover.path.len() - 1, usize::from(mover.turn_end));
    }
    panic!("it arrived within {TICKS} ticks: {length:.0} su left, at {pos}");
}

/// A Bike at full speed east handed a way whose end lies inside its turning circle, 45° to its right and 1.4 tiles
/// off, as a way planned from where it would stand rather than where it is can end. Every tick it turns at full
/// lock for the end, its heading turning by the length it moves over its MinimumTurnRadius, never straight on: no
/// forward loop, which would carry it on and round, nearly a lap of its circle. It arrives once past the line through
/// the end square to the way's last leg, and coasts to rest along its heading, within its radius of the end.
#[test]
fn a_bike_handed_a_way_whose_end_lies_inside_its_turning_circle_turns_at_full_lock_and_coasts_to_rest_past_it() {
    const TICKS: Tick = 60;
    let map = Map::from_ascii(&vec![".".repeat(24); 16].join("\n")).unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::Ground, 1)], NavRules::default());
    let grid = nav.grid(NavClass::Ground, 1).unwrap();
    let radius = bike_radius();
    let start = Vec2::splat(4.5 * SU_PER_GU);
    let end = start + Vec2::splat(SU_PER_GU);
    // The circle it turns on towards the end, clockwise on screen, its centre to its right.
    assert!(
        end.distance(start + Vec2::Y * radius) < radius,
        "the end lies inside its turning circle"
    );
    let mut mover = Mover::default();
    mover.go_to(MoveGoal::Point(end), None, 1);
    mover.follow_way(vec![start, end], end, 0);
    mover.momentum = Vec2::X * bike().max_speed();
    let (mut pos, mut facing) = (start, 0.0);
    let mut counters = MoveCounters::default();
    let mut arrived = None;
    for tick in 1..=TICKS {
        let (from, heading) = (pos, facing);
        let failed = bike_tick(grid, &mut counters, &mut pos, &mut facing, &mut mover, tick);
        assert!(!failed, "tick {tick}: its move didn't fail: {mover:?}");
        let (moved, turned) = (pos.distance(from), math::wrap_angle(facing - heading));
        if arrived.is_none() && mover.status == MoveStatus::Arrived {
            assert!(
                (from - end).dot(end - start) > 0.0,
                "tick {tick}: it arrived past the end, beyond the line square to the leg: {from}"
            );
            arrived = Some(tick);
        }
        match arrived {
            None => {
                assert_eq!(mover.status, MoveStatus::Moving, "tick {tick}");
                assert!(
                    moved > 0.0 && (turned - moved / radius).abs() < 1e-3,
                    "tick {tick}: it turned at full lock: {turned:.4} rad over {moved:.2} su"
                );
            }
            Some(at) => {
                assert_eq!(turned, 0.0, "tick {tick}: coasting, its heading stays");
                if moved == 0.0 {
                    assert!(
                        pos.distance(end) < radius,
                        "it rests within its radius of the end: {pos}, {:.0} su off, arrived in tick {at}",
                        pos.distance(end)
                    );
                    return;
                }
            }
        }
    }
    panic!("it came to rest within {TICKS} ticks: at {pos}, arrived {arrived:?}");
}

/// A Lancer on a path as its pathfinder hands one and a Bike on a way its behaviour handed it ([`Mover::follow_way`]),
/// each at full speed east, the end 4 tiles straight on. Driven through its end ([`Mover::through`]), as a behaviour
/// drives a way that arrives with its target in Range and arc (`orders::engage::drive`), neither brakes for it: each
/// moves its whole step every tick until it is past the end, arrives once beyond the line through the end square to its
/// leg, and coasts to rest beyond it. The same leg braked for, as any other is: each slows before the end and rests on
/// it, or within a step of it.
#[test]
fn a_unit_driven_through_its_end_keeps_its_speed_past_it_and_coasts_to_rest_beyond() {
    const TICKS: Tick = 120;
    let map = Map::from_ascii(&vec![".".repeat(24); 16].join("\n")).unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::Ground, 1)], NavRules::default());
    let grid = nav.grid(NavClass::Ground, 1).unwrap();
    let lancer = ObjectKind::Lancer.def().unit.as_ref().expect("a unit").movement;
    let start = Vec2::new(4.5, 8.5) * SU_PER_GU;
    let end = start + Vec2::X * 4.0 * SU_PER_GU;
    for (name, movement, handed) in [("Lancer", lancer, false), ("Bike", bike(), true)] {
        let top = movement.max_speed();
        for through in [true, false] {
            let mut mover = Mover::default();
            mover.go_to(MoveGoal::Point(end), None, 1);
            if handed {
                mover.follow_way(vec![start, end], end, 0);
            } else {
                mover.follow(vec![start, end], end, 0);
            }
            mover.through = through;
            mover.momentum = Vec2::X * top;
            let (mut pos, mut facing) = (start, 0.0);
            let mut counters = MoveCounters::default();
            // The tick it arrived in, and its slowest step before it.
            let (mut arrived, mut slowest) = (None, top);
            let rest = (1..=TICKS).find_map(|tick| {
                let from = pos;
                let failed = unit_tick(&movement, grid, &mut counters, &mut pos, &mut facing, &mut mover, tick);
                assert!(
                    !failed,
                    "{name}, through {through}, tick {tick}: its move didn't fail: {mover:?}"
                );
                let moved = pos.distance(from);
                if arrived.is_none() && mover.status == MoveStatus::Arrived {
                    arrived = Some(tick);
                    if through {
                        assert!(
                            (from - end).dot(end - start) > 0.0,
                            "{name}, tick {tick}: it arrived past the end, beyond the line square to the leg: {from}"
                        );
                    }
                } else if arrived.is_none() {
                    slowest = slowest.min(moved);
                }
                (arrived.is_some() && moved == 0.0).then_some(pos)
            });
            let rest = rest.unwrap_or_else(|| panic!("{name}, through {through}: at rest in {TICKS} ticks: {pos}"));
            if through {
                assert!(
                    (slowest - top).abs() < 1e-3,
                    "{name}: its whole step every tick till it arrived, {top:.2} su: its slowest {slowest:.2}"
                );
                assert!(
                    rest.x > end.x + top,
                    "{name}: it rests beyond its end, more than a step on: {rest}, its end {end}, arrived {arrived:?}"
                );
            } else {
                assert!(
                    slowest < top - 1.0,
                    "{name}: it braked before its end: its slowest step {slowest:.2}"
                );
                assert!(
                    rest.distance(end) <= top,
                    "{name}: it rests on its end, or within a step of it: {rest}, its end {end}"
                );
            }
        }
    }
}

/// A way that comes in going east to the waypoint `at` and turns there by `turn` radians, clockwise on screen.
fn corner(turn: f32) -> [Vec2; 3] {
    let at = Vec2::splat(16.0 * SU_PER_GU);
    [
        at - Vec2::X * 8.0 * SU_PER_GU,
        at,
        at + Vec2::from_angle(turn) * 8.0 * SU_PER_GU,
    ]
}

/// Whether a unit whose model is `model`, `short` su short of `corner(turn)`'s waypoint on its leg in, has passed it.
fn passed_short(model: Option<&Model>, turn: f32, short: f32) -> bool {
    let way = corner(turn);
    passed(way[1] - Vec2::X * short, &way, 1, |turn| turn_in(model, turn))
}

/// A wheeled unit on a way its behaviour handed it passes a waypoint where it begins to turn into the leg out: at its
/// radius times the tangent of half the turn, its whole radius at a quarter turn, but never short of half a tile. On a
/// straight it passes a waypoint within half a tile, or past it, beyond the line through it square to the way. A unit
/// that isn't wheeled begins no turn short of a waypoint.
#[test]
fn a_wheeled_unit_passes_a_waypoint_of_its_handed_way_where_it_begins_to_turn_into_the_leg_out() {
    let mover = Mover::default();
    let bike = Model::of(&bike(), &mover, Terms::default());
    let radius = bike_radius();
    let half_tile = SU_PER_GU / 2.0;
    for (turn, at) in [
        (FRAC_PI_2, radius),
        (FRAC_PI_4, radius * crate::math::tan(FRAC_PI_8)),
        (0.0, half_tile),
    ] {
        assert!(
            at >= half_tile,
            "a turn-in of {at:.1} su is no shorter than half a tile"
        );
        assert!(
            passed_short(bike.as_ref(), turn, at - 0.5),
            "turning {:.1}°, a Bike {:.1} su short has passed it",
            turn.to_degrees(),
            at - 0.5
        );
        assert!(
            !passed_short(bike.as_ref(), turn, at + 0.5),
            "turning {:.1}°, a Bike {:.1} su short hasn't passed it",
            turn.to_degrees(),
            at + 0.5
        );
    }
    // On a straight, past it: along the way, or beside it beyond the square line, but not beside it short of that.
    let way = corner(0.0);
    let bike_passed = |pos: Vec2| passed(pos, &way, 1, |turn| turn_in(bike.as_ref(), turn));
    assert!(
        bike_passed(way[1] + Vec2::X * 2.0 * SU_PER_GU),
        "2 tiles past it along the way"
    );
    assert!(
        bike_passed(way[1] + Vec2::new(1.0, 3.0 * SU_PER_GU)),
        "beside it, just past it"
    );
    assert!(
        !bike_passed(way[1] + Vec2::new(-1.0, 3.0 * SU_PER_GU)),
        "beside it, just short of it"
    );
    // A unit that isn't wheeled, with momentum or none: nothing, so at a quarter turn it passes the waypoint within
    // half a tile only.
    let drone = Model::of(&DRONE, &mover, Terms::default());
    assert_eq!(turn_in(drone.as_ref(), FRAC_PI_2), 0.0);
    assert_eq!(turn_in(None, FRAC_PI_2), 0.0);
    assert!(passed_short(drone.as_ref(), FRAC_PI_2, half_tile - 0.5));
    assert!(!passed_short(drone.as_ref(), FRAC_PI_2, half_tile + 0.5));
}

/// A Drone on open ground, handed a path of two legs, passes its first waypoint within one step of it (a Drone's
/// step is at most 6 su a tick): the tick it does, the leg it heads for begins where it stood at the start of that
/// tick, and its next waypoint is the path's end. Until then the leg is the path's first.
#[test]
fn a_leg_begins_where_the_unit_stood_when_it_passed_a_waypoint() {
    let map = Map::from_ascii(&vec![".".repeat(24); 16].join("\n")).unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::GroundRugged, 1)], NavRules::default());
    let grid = nav.grid(NavClass::GroundRugged, 1).unwrap();
    let start = Vec2::splat(3.5 * SU_PER_GU);
    let corner = start + Vec2::X * 4.0 * SU_PER_GU;
    let end = corner + Vec2::Y * 4.0 * SU_PER_GU;
    let mut mover = Mover::default();
    mover.go_to(MoveGoal::Point(end), None, 1);
    mover.follow(vec![start, corner, end], end, 0);
    assert_eq!(mover.leg_start, start, "the path's first point");
    let (mut pos, mut facing) = (start, 0.0);
    let mut counters = MoveCounters::default();
    for tick in 1..=400 {
        let before = pos;
        let was = mover.next;
        let failed = unit_tick(&DRONE, grid, &mut counters, &mut pos, &mut facing, &mut mover, tick);
        assert!(!failed, "tick {tick}: {mover:?}");
        if mover.next != was {
            assert_eq!(mover.next, was + 1, "one waypoint passed");
            assert_eq!(
                mover.leg_start, before,
                "tick {tick}: where it stood when it passed the corner"
            );
            assert!(
                before.distance(corner) <= 6.0 + 1e-3,
                "tick {tick}: within a step of the corner"
            );
            return;
        }
        assert_eq!(mover.leg_start, start, "tick {tick}: the first leg till then");
    }
    panic!("it never passed the corner: {pos}");
}

/// A Drone pressed against what blocks it (its last move's, `Terms::pressed`), at rest 10 su short of the corner of a
/// path of two legs, passes the corner its 24 su square covers, which lies beyond its step of 6 su: the leg it heads
/// for, to the path's end, begins where it stood, as after any waypoint passed (`docs/movement.md > 5.6`, Deviation
/// from the leg), not at the path's first point, where the leg it passed began, 4 tiles back.
#[test]
fn a_pressed_unit_passing_a_waypoint_its_silhouette_covers_begins_its_next_leg_where_it_stood() {
    let map = Map::from_ascii(&vec![".".repeat(24); 16].join("\n")).unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::GroundRugged, 1)], NavRules::default());
    let grid = nav.grid(NavClass::GroundRugged, 1).unwrap();
    let start = Vec2::splat(3.5 * SU_PER_GU);
    let corner = start + Vec2::X * 4.0 * SU_PER_GU;
    let end = corner + Vec2::Y * 4.0 * SU_PER_GU;
    let mut mover = Mover::default();
    mover.go_to(MoveGoal::Point(end), None, 1);
    mover.follow(vec![start, corner, end], end, 0);
    let stood = corner - Vec2::X * 10.0;
    assert!(DRONE.max_speed() < 10.0, "beyond its step");
    let (mut pos, mut facing) = (stood, 0.0);
    let pressed = Terms {
        pressed: true,
        ..Terms::default()
    };
    let mut counters = MoveCounters::default();
    let failed = unit_tick_with(
        &DRONE,
        pressed,
        grid,
        &mut counters,
        &mut pos,
        &mut facing,
        &mut mover,
        1,
    );
    assert!(!failed, "{mover:?}");
    assert_eq!(mover.next, 2, "the corner passed: {mover:?}");
    assert_eq!(mover.leg_start, stood, "where it stood when it passed the corner");
}

/// How far `point` lies from the segment from `a` to `b`.
fn off_segment(point: Vec2, a: Vec2, b: Vec2) -> f32 {
    let along = b - a;
    let t = if along == Vec2::ZERO {
        0.0
    } else {
        ((point - a).dot(along) / along.length_squared()).clamp(0.0, 1.0)
    };
    point.distance(a + along * t)
}

/// Drives a unit that moves by `movement` alone on open ground, 24 × 16 tiles, from rest at `path[0]` facing east
/// along `path` as planned, until it heads for the waypoint after the first turn it is given waypoints for
/// (`super::turns`). Returns the turn's legs, from where it began through its waypoints, and the most any position it
/// took on them strays from them.
fn drives_a_turn(movement: &MovementAttrs, path: &[Vec2]) -> (Vec<Vec2>, f32) {
    const TICKS: Tick = 600;
    let map = Map::from_ascii(&vec![".".repeat(24); 16].join("\n")).unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::Ground, 1)], NavRules::default());
    let grid = nav.grid(NavClass::Ground, 1).unwrap();
    let end = *path.last().expect("a path");
    let mut mover = Mover::default();
    mover.go_to(MoveGoal::Point(end), None, 1);
    mover.follow(path.to_vec(), end, 0);
    let (mut pos, mut facing) = (path[0], 0.0);
    let mut counters = MoveCounters::default();
    let mut turn: Option<(Vec<Vec2>, usize)> = None;
    let mut stray = 0.0_f32;
    for tick in 1..=TICKS {
        let failed = unit_tick(movement, grid, &mut counters, &mut pos, &mut facing, &mut mover, tick);
        assert!(!failed && mover.status == MoveStatus::Moving, "tick {tick}: {mover:?}");
        if turn.is_none() && mover.turn_end != 0 {
            let mut legs = vec![mover.leg_start];
            legs.extend_from_slice(&mover.path[usize::from(mover.next)..usize::from(mover.turn_end)]);
            turn = Some((legs, usize::from(mover.turn_end)));
        }
        if let Some((legs, after)) = &turn {
            if usize::from(mover.next) >= *after {
                return (legs.clone(), stray);
            }
            let off = legs
                .windows(2)
                .map(|leg| off_segment(pos, leg[0], leg[1]))
                .fold(f32::INFINITY, f32::min);
            stray = stray.max(off);
        }
    }
    panic!("it drove a turn on waypoints within {TICKS} ticks: {mover:?}");
}

/// A right turn 10 tiles east of where a unit stands, onto a leg 10 tiles south.
fn right_angle() -> [Vec2; 3] {
    let start = Vec2::splat(3.5 * SU_PER_GU);
    let corner = start + Vec2::X * 10.0 * SU_PER_GU;
    [start, corner, corner + Vec2::Y * 10.0 * SU_PER_GU]
}

/// A Bike at full speed drives the arc of its right turn on its turning circle, within its waypoints' chords' sagitta
/// (`Movement::turn_sagitta_su`) of them: an arc of radius `r` (its MinimumTurnRadius) whose waypoints lie on it, `α`
/// apart, strays from the chord between two by its sagitta `r × (1 − cos(α ÷ 2))` at its middle, where it bulges
/// past the chord most. It drives that arc: the most it strays is that sagitta, within a tenth of a su.
#[test]
fn a_bike_drives_the_arc_of_its_turn_within_the_sagitta_of_its_waypoints_chords() {
    let tuning = &crate::ruleset::rules().tuning.movement;
    let (legs, stray) = drives_a_turn(&bike(), &right_angle());
    let r = bike_radius();
    let parts = (FRAC_PI_2 / (2.0 * libm::acosf(1.0 - tuning.turn_sagitta_su / r))).ceil();
    assert_eq!(legs.len() as f32, parts + 1.0, "{legs:?}");
    let sagitta = r * (1.0 - math::cos(FRAC_PI_2 / parts / 2.0));
    assert!(sagitta <= tuning.turn_sagitta_su, "{sagitta}");
    assert!(
        (stray - sagitta).abs() < 0.1,
        "it strays {stray} su from its chords, its arc {sagitta} su"
    );
}

/// A Hand of Heaven at full speed, braked for its right turn to its corner choice (`Tracked::ahead`), drives the arc of
/// that speed (`Tracked::arc`) as the Bike drives its circle: the most it strays from its waypoints' chords is their
/// sagitta `r × (1 − cos(α ÷ 2))`, within a tenth of a su, its radius `r` and the turn `α` between two waypoints from
/// the first chord, which leaves where the turn began turned by `α ÷ 2` from the way it drove, east: `r` is the
/// chord's length over `2 × sin(α ÷ 2)`, about 81 su.
#[test]
fn a_hand_of_heaven_drives_the_arc_of_its_turn_within_the_sagitta_of_its_waypoints_chords() {
    let tuning = &crate::ruleset::rules().tuning.movement;
    let movement = ObjectKind::HandOfHeaven.def().unit.as_ref().expect("a unit").movement;
    let (legs, stray) = drives_a_turn(&movement, &right_angle());
    assert!(legs.len() >= 3, "{legs:?}");
    let chord = legs[1] - legs[0];
    let half = math::atan2(chord.y, chord.x);
    let radius = chord.length() / (2.0 * math::sin(half));
    let sagitta = radius * (1.0 - math::cos(half));
    assert!(
        (79.0..84.0).contains(&radius) && sagitta <= tuning.turn_sagitta_su,
        "{radius} su, {sagitta} su"
    );
    assert!(
        (stray - sagitta).abs() < 0.1,
        "it strays {stray} su from its chords, its arc {sagitta} su: {legs:?}"
    );
}

/// A Bike driving east at 0.39 su a tick, its goal 0.39 su ahead and 0.005 su to its right, inside its turning circle,
/// as a Bike repositioning to shell a spot comes to its firing position. The goal lies within the step that lands it
/// there, so it lands on it in this tick, its heading turned by no more than that step allows on its
/// MinimumTurnRadius, rather than driving on to loop round to it (`systems/units.md > Ground Collision`).
#[test]
fn a_bike_a_hair_short_of_its_goal_inside_its_turning_circle_lands_on_it_without_a_loop() {
    let map = Map::from_ascii(&vec![".".repeat(24); 16].join("\n")).unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::Ground, 1)], NavRules::default());
    let grid = nav.grid(NavClass::Ground, 1).unwrap();
    let (radius, start) = (bike_radius(), Vec2::splat(3.5 * SU_PER_GU));
    let goal = start + Vec2::new(0.39, 0.005);
    // Facing east, the circle it turns on towards its right has its centre `radius` south of it.
    assert!(
        goal.distance(start + Vec2::Y * radius) < radius,
        "the goal lies inside its turning circle"
    );
    let mut mover = Mover::default();
    mover.go_to(MoveGoal::Point(goal), None, 1);
    mover.follow(vec![start, goal], goal, 0);
    let speed = start.distance(goal);
    mover.momentum = Vec2::X * speed;
    let (mut pos, mut facing) = (start, 0.0);
    let mut counters = MoveCounters::default();
    let failed = bike_tick(grid, &mut counters, &mut pos, &mut facing, &mut mover, 1);
    assert!(!failed && mover.status == MoveStatus::Arrived, "it arrived: {mover:?}");
    assert_eq!(pos, goal, "on its goal");
    assert!(
        facing.abs() <= speed / radius + 1e-6,
        "its heading turned by {facing} rad, at most {} rad",
        speed / radius
    );
}

/// A Hand of Heaven braked by its behaviour on the arc of its turn, as Pursuit braking brakes a chaser on its planned
/// route (`Terms::brakes`; `systems/controls/command_behaviors.md > AttackingObject`, Pursuit braking). A
/// SpeedTurnRadiusMovement unit may turn as it stops, by its turning law at its speed (`systems/combat.md >
/// LocomotionOrientationConstraints[SpeedTurnRadiusMovement]`), so it steers on along its turn, at no more than the
/// speed a tick's braking leaves it. From the tick its heading first turns at the right angle's corner, it brakes
/// every tick: its speed falls in each, and its heading turns on as it moves, until it is at rest.
#[test]
fn a_hand_of_heaven_braking_on_the_arc_of_its_turn_turns_along_it_as_it_brakes() {
    const TICKS: Tick = 600;
    let movement = ObjectKind::HandOfHeaven.def().unit.as_ref().expect("a unit").movement;
    let map = Map::from_ascii(&vec![".".repeat(24); 16].join("\n")).unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::Ground, 1)], NavRules::default());
    let grid = nav.grid(NavClass::Ground, 1).unwrap();
    let path = right_angle();
    let end = path[2];
    let mut mover = Mover::default();
    mover.go_to(MoveGoal::Point(end), None, 1);
    mover.follow(path.to_vec(), end, 0);
    let (mut pos, mut facing) = (path[0], 0.0);
    let mut counters = MoveCounters::default();
    let (mut braking, mut turned) = (false, 0);
    for tick in 1..=TICKS {
        let terms = Terms {
            brakes: braking,
            ..Terms::default()
        };
        let (speed, heading) = (mover.momentum.length(), facing);
        let failed = unit_tick_with(
            &movement,
            terms,
            grid,
            &mut counters,
            &mut pos,
            &mut facing,
            &mut mover,
            tick,
        );
        assert!(!failed && mover.status == MoveStatus::Moving, "tick {tick}: {mover:?}");
        if !braking {
            braking = facing != heading;
            continue;
        }
        if mover.momentum == Vec2::ZERO {
            assert!(turned > 1, "its heading turned in {turned} of the ticks it braked in");
            return;
        }
        let now = mover.momentum.length();
        assert!(
            now < speed,
            "tick {tick}: braking, its speed fell from {speed} su a tick, to {now}"
        );
        turned += usize::from(facing != heading);
    }
    panic!("it came to rest braking within {TICKS} ticks: {mover:?}");
}

/// The Artillery Rig's movement numbers (`factions/gdo/units/artillery_rig.md`): braking from its MaxSpeed of 4 su a
/// tick by its Deceleration of 0.25 su a tick it covers 3.75 + 3.5 + … + 0.25 = 30 su.
fn rig() -> MovementAttrs {
    ObjectKind::ArtilleryRig.def().unit.as_ref().expect("a unit").movement
}

/// A unit that moves by `movement`, handed `path` at rest on its start, facing along its first leg, on open ground:
/// where it is and its speed (the length of its move) after each tick, until it arrives.
fn drives_path(movement: &MovementAttrs, path: &[Vec2]) -> Vec<(Vec2, f32)> {
    const TICKS: Tick = 2000;
    let map = Map::from_ascii(&vec![".".repeat(40); 16].join("\n")).unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::Ground, 1)], NavRules::default());
    let grid = nav.grid(NavClass::Ground, 1).unwrap();
    let end = *path.last().expect("a path");
    let mut mover = Mover::default();
    mover.go_to(MoveGoal::Point(end), None, 1);
    mover.follow(path.to_vec(), end, 0);
    let (mut pos, mut facing) = (path[0], math::vector_angle(path[1] - path[0]));
    let mut counters = MoveCounters::default();
    let mut ticks = Vec::new();
    for tick in 1..=TICKS {
        let from = pos;
        let failed = unit_tick(movement, grid, &mut counters, &mut pos, &mut facing, &mut mover, tick);
        assert!(!failed, "tick {tick}: {mover:?}");
        ticks.push((pos, pos.distance(from)));
        if mover.status == MoveStatus::Arrived {
            return ticks;
        }
    }
    panic!("it arrived within {TICKS} ticks: {mover:?}");
}

/// The corner choice from its top speed of a unit that moves by `movement` on open ground at `path[k]`, for the turn
/// there from the leg in onto the leg out (`Tracked::corner_speed`).
fn corner_choice(movement: &MovementAttrs, path: &[Vec2], k: usize) -> f32 {
    let map = Map::from_ascii(&vec![".".repeat(40); 16].join("\n")).unwrap();
    let nav = Nav::build(&map, &[], &[(NavClass::Ground, 1)], NavRules::default());
    let tracked = Tracked::of(movement, &Mover::default()).expect("a SpeedTurnRadiusMovement unit");
    let (into, out) = (path[k] - path[k - 1], path[k + 1] - path[k]);
    let travel = into.normalize();
    let turn = math::wrap_angle(math::vector_angle(out) - math::vector_angle(travel));
    let bodies = [Body {
        id: ObjectId(1),
        owner: None,
        pos: path[k],
        half: Vec2::splat(12.0),
        oriented: None,
        radius: None,
        velocity: Vec2::ZERO,
        heading: travel,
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
    let world = World {
        grid: nav.grid(NavClass::Ground, 1),
        layer: None,
        bodies: &bodies,
        me: 0,
        contact: crate::defs::ContactStep::Sideways,
        door: None,
        lanes: &mut Vec::new(),
        counters: &mut MoveCounters::default(),
        mine: bodies[0],
    };
    let top = movement.max_speed();
    tracked.corner_speed(&world, path[k], math::vector_angle(travel), travel, turn, top)
}

/// The speed of the tick in which a unit that drove `ticks` came nearest `point`, and that tick's index.
fn nearest(ticks: &[(Vec2, f32)], point: Vec2) -> (usize, f32) {
    let (at, &(_, speed)) = (ticks.iter().enumerate())
        .min_by(|a, b| a.1.0.distance(point).total_cmp(&b.1.0.distance(point)))
        .expect("a tick");
    (at, speed)
}

/// The speed of the move that first brought a unit that drove `ticks` with the step `step` within that step and
/// `Movement::tracked_miss_su` of the corner `corner`, where it passes it and begins its turn there
/// (`super::turns::due`): the speed it takes the corner at.
fn at_corner(ticks: &[(Vec2, f32)], corner: Vec2, step: f32) -> f32 {
    let reach = step + crate::ruleset::rules().tuning.movement.tracked_miss_su;
    let &(_, speed) = (ticks.iter())
        .find(|&&(pos, _)| pos.distance(corner) <= reach)
        .expect("it came to the corner");
    speed
}

/// The unit vector at `degrees` clockwise on screen from east.
fn heading(degrees: f32) -> Vec2 {
    math::facing_vector(degrees.to_radians())
}

/// Two corners closer together than the Rig's braking distance from full speed: up a leg 10 tiles east at full
/// speed, a slight turn of 4° to the right, and 20 su on a sharp turn of 120°. It takes both at no more than each
/// corner's speed (the corner choice from its top speed, `Tracked::corner_speed`), the sharp one within a tick's
/// Deceleration of it, its last braking move before it passes the corner (`Tracked::ahead`): it brakes for the sharp
/// turn before the slight one, in time (`Tracked::plan`), and passes the slight one at 4.03 su a tick, the sharp one
/// at 1.85 (its corner speed 1.56). Braking for each corner only once it heads for it, it would pass the slight turn
/// at its corner choice, 4.84, too fast to brake to the sharp one's in 20 su.
#[test]
fn a_rig_takes_two_corners_closer_than_its_braking_distance_at_each_corner_s_speed() {
    let movement = rig();
    let MovementAttrs::SpeedTurnRadius {
        deceleration: Some(decel),
        ..
    } = movement
    else {
        panic!("the Rig drives by its SpeedTurnRadiusMovement");
    };
    let start = Vec2::new(3.5, 4.5) * SU_PER_GU;
    let slight = start + Vec2::X * 10.0 * SU_PER_GU;
    let sharp = slight + heading(4.0) * 20.0;
    let path = [start, slight, sharp, sharp + heading(124.0) * 6.0 * SU_PER_GU];
    let (c_slight, c_sharp) = (corner_choice(&movement, &path, 1), corner_choice(&movement, &path, 2));
    let ticks = drives_path(&movement, &path);
    let top = ticks.iter().map(|&(_, speed)| speed).fold(0.0, f32::max);
    let step = movement.max_speed();
    let (at_slight, at_sharp) = (at_corner(&ticks, slight, step), at_corner(&ticks, sharp, step));
    println!("top {top}; the slight turn at {at_slight} (corner {c_slight}), the sharp at {at_sharp} ({c_sharp})");
    assert!((top - step).abs() < 1e-3, "it was at full speed: {top}");
    assert!(
        at_slight < c_slight,
        "the slight turn at {at_slight}, its speed {c_slight}"
    );
    assert!(
        at_sharp <= c_sharp + decel,
        "the sharp turn at {at_sharp}, its speed {c_sharp}"
    );
}

/// Out of a corner it speeds up at its Acceleration, as far as the next corner's cap allows: the Rig round a turn of
/// 135° and 100 su on round another of 120°. Off the first turn's arc, at 1.25 su a tick, its speed rises by
/// Acceleration a tick to a peak short of its top speed, 3.59, where braking by Deceleration brings it to the second
/// turn's speed by the time it gets there (its last rise no more than Acceleration, up to that cap), and from there it
/// brakes, by no more than Deceleration a tick (`Tracked::plan`).
#[test]
fn out_of_a_corner_a_rig_speeds_up_at_its_acceleration_as_far_as_the_next_corner_s_cap_allows() {
    let movement = rig();
    let MovementAttrs::SpeedTurnRadius {
        acceleration: Some(accel),
        deceleration: Some(decel),
        ..
    } = movement
    else {
        panic!("the Rig drives by its SpeedTurnRadiusMovement");
    };
    let start = Vec2::new(3.5, 6.5) * SU_PER_GU;
    let first = start + Vec2::X * 10.0 * SU_PER_GU;
    let second = first + heading(135.0) * 100.0;
    let path = [start, first, second, second + heading(255.0) * 5.0 * SU_PER_GU];
    let ticks = drives_path(&movement, &path);
    let ((from, _), (to, _)) = (nearest(&ticks, first), nearest(&ticks, second));
    let speeds: Vec<f32> = ticks[from..=to].iter().map(|&(_, speed)| speed).collect();
    println!("from the first turn to the second: {speeds:?}");
    // On the first turn's arc it keeps the arc's speed (`Tracked::keeps`), then it speeds up.
    let rise = (1..speeds.len())
        .find(|&k| speeds[k] - speeds[k - 1] > accel * 0.5)
        .expect("it sped up");
    assert!(
        speeds[..rise].iter().all(|&speed| (speed - speeds[0]).abs() < 1e-3),
        "{speeds:?}"
    );
    let peak = (rise..speeds.len())
        .max_by(|&a, &b| speeds[a].total_cmp(&speeds[b]))
        .unwrap();
    for k in rise..=peak {
        let gain = speeds[k] - speeds[k - 1];
        let full = (gain - accel).abs() < 1e-3;
        assert!(
            full || (k == peak && gain > 0.0 && gain < accel),
            "tick {k} after the first turn: it gained {gain}"
        );
    }
    for k in peak + 1..speeds.len() {
        let loss = speeds[k - 1] - speeds[k];
        assert!(
            (0.0..=decel + 1e-3).contains(&loss),
            "tick {k} after the first turn: it lost {loss}"
        );
    }
    assert!(speeds[peak] < movement.max_speed(), "its peak {}", speeds[peak]);
}

/// A path with one corner is driven as the corner ahead alone drives it (`Tracked::plan`: nothing after its one
/// corner slows it): the Rig 10 tiles east at full speed, round a right angle, 6 tiles south to its goal. Pinned, as
/// it drives it braking for its one corner alone: it arrives in tick 292, at 2.344 su a tick nearest the corner.
#[test]
fn a_rig_drives_a_path_with_one_corner_as_the_corner_ahead_alone_drives_it() {
    let movement = rig();
    let start = Vec2::new(3.5, 3.5) * SU_PER_GU;
    let corner = start + Vec2::X * 10.0 * SU_PER_GU;
    let path = [start, corner, corner + Vec2::Y * 6.0 * SU_PER_GU];
    let ticks = drives_path(&movement, &path);
    let (_, at_corner) = nearest(&ticks, corner);
    println!("arrived in tick {}, at the corner {at_corner}", ticks.len());
    assert_eq!((ticks.len(), at_corner), (292, 2.3437428));
}
