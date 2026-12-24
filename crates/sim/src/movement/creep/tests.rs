//! The creeping turn in the plan of a vehicle that starts pressed against terrain, on its own, without a game: the
//! Seeker's and the Hand of Heaven's. The creep driven in a game is `crates/sim/tests/vehicles/creep.rs`'s.

use core::f32::consts::PI;

use super::*;
use crate::defs::{ContactStep, MovementAttrs, ObjectKind};
use crate::ids::ObjectId;
use crate::map::Map;
use crate::movement::space::{Body, Oriented};
use crate::movement::turns::first;
use crate::movement::{MoveCounters, TurnWaypoints};
use crate::mover::MoveGoal;
use crate::nav::{NavClass, NavGrid, NavRules};

/// A map 16 × 12 tiles with a block of cliffs 6 × 2 tiles, columns 4 to 9 and rows 2 and 3: its south face along
/// y = 256, its east face along x = 640.
fn block() -> NavGrid {
    let rows: Vec<String> = (0..12)
        .map(|row| {
            (0..16)
                .map(|column| {
                    if (4..=9).contains(&column) && (2..=3).contains(&row) {
                        'c'
                    } else {
                        '.'
                    }
                })
                .collect()
        })
        .collect();
    let map = Map::from_ascii(&rows.join("\n")).unwrap();
    NavGrid::build(&map, NavClass::Ground, 1, &[], NavRules::default())
}

/// The movement numbers and the model of `kind`, at rest.
fn model_of(kind: ObjectKind) -> (MovementAttrs, Model) {
    let movement = kind.def().unit.as_ref().expect("a unit").movement;
    let mover = Mover::default();
    let terms = crate::movement::drag::Terms {
        rugged: false,
        drag_only: false,
        pressed: false,
        brakes: false,
    };
    (movement, Model::of(&movement, &mover, terms).expect("a vehicle"))
}

/// Runs `f` on the World of `kind` alone at `pos`, facing `facing`, on `grid`, and returns what it returned and the
/// counters of the tick.
fn alone<R>(
    grid: &NavGrid,
    kind: ObjectKind,
    pos: Vec2,
    facing: f32,
    f: impl FnOnce(&mut World) -> R,
) -> (R, MoveCounters) {
    let def = kind.def();
    let oriented = Oriented::of(def, def.half_extents().expect("a unit"), facing);
    let bodies = [Body {
        id: ObjectId(1),
        owner: None,
        pos,
        half: oriented.bound_half(),
        oriented: Some(oriented),
        radius: None,
        velocity: Vec2::ZERO,
        heading: math::facing_vector(facing),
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
        grid: Some(grid),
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

/// What [`pressed`] planned for a unit: its mover, how its turn went, the counters of the tick, its target, and the
/// index of its movement model among the counters'.
struct Pressed {
    mover: Mover,
    tried: Tried,
    counts: TurnWaypoints,
    at: Vec2,
    target: Vec2,
    index: usize,
}

/// `kind`, its side pressed against the block's south face 10 su short of its east end, facing west, sent to a point
/// 300 su away 24° north of east: a turn of 156° towards the block, its arc and its spin cut by the face.
fn pressed(kind: ObjectKind) -> Pressed {
    let width = kind.def().half_extents().expect("a unit").y;
    let at = Vec2::new(630.0, 256.0 + width + 0.1);
    let target = at + math::facing_vector(-24f32.to_radians()) * 300.0;
    let (movement, model) = model_of(kind);
    let mut mover = Mover::default();
    mover.go_to(MoveGoal::Point(target), None, 1);
    mover.follow(vec![at, target], target, 0);
    let grid = block();
    let (tried, counters) = alone(&grid, kind, at, PI, |world| {
        first(at, PI, &mut mover, Some(&model), &movement, world, true)
    });
    Pressed {
        mover,
        tried,
        counts: counters.turn_waypoints,
        at,
        target,
        index: movement.model() as usize,
    }
}

/// The creep's pace for `kind`: its step and its turn a tick ([`pace`]).
fn pace_of(kind: ObjectKind) -> (f32, f32) {
    let reach = kind.def().half_extents().expect("a unit").length();
    pace(&model_of(kind).1, reach).expect("a vehicle")
}

/// Checks what every creep in a plan shares, and returns where the unit starts followed by the creep's waypoints: a
/// turn counted as a creep alone; the creep first, then the rest of the turn and the leg to `target` as given; a
/// waypoint each `step` of the creep at least, and one where it ends.
fn creep_of(pressed: &Pressed, step: f32) -> &[Vec2] {
    let Pressed {
        mover,
        tried,
        counts,
        target,
        index,
        ..
    } = pressed;
    assert_eq!(*tried, Tried::Given);
    assert_eq!(
        (counts.creep[*index], counts.first[*index], counts.cut[*index]),
        (1, 0, 0)
    );
    assert_eq!(mover.next, 1, "the creep's first waypoint is the one it heads for");
    assert!(
        mover.creep_end > 1 && mover.creep_end <= mover.turn_end,
        "{} {}",
        mover.creep_end,
        mover.turn_end
    );
    assert_eq!(
        mover.path.len(),
        usize::from(mover.turn_end) + 1,
        "the rest of the turn ends the leg"
    );
    assert_eq!(mover.path[usize::from(mover.turn_end)], *target);
    let creep = &mover.path[..usize::from(mover.creep_end)];
    for pair in creep.windows(2).take(creep.len() - 2) {
        assert!(
            pair[0].distance(pair[1]) >= step,
            "{pair:?} closer than the creep's step {step}"
        );
    }
    assert_ne!(
        creep[creep.len() - 2],
        creep[creep.len() - 1],
        "the creep ends where it got to"
    );
    creep
}

/// A Seeker can't turn in place: pressed against the face, its plan begins with a creep forward along it, west, with
/// the face holding it back, before the rest of its turn; its body never reaches into the face, which its half width
/// keeps it off whatever its heading.
#[test]
fn a_seeker_pressed_against_a_face_plans_a_creep_forward_along_it_first() {
    let pressed = pressed(ObjectKind::Seeker);
    let (step, _) = pace_of(ObjectKind::Seeker);
    let creep = creep_of(&pressed, step);
    assert!(creep[1].x < pressed.at.x, "it creeps forward, west: {}", creep[1]);
    let width = ObjectKind::Seeker.def().half_extents().expect("a unit").y;
    for waypoint in creep {
        assert!(waypoint.y >= 256.0 + width, "{waypoint} reaches into the face");
    }
}

/// A Hand of Heaven spins at rest, its spin cut by the face: its plan's creep backs off from the face, never towards
/// it, and no further than where a whole spin clears the face, its reach away, a step on at most.
#[test]
fn a_tracked_unit_pressed_against_a_face_plans_its_spin_backing_off_first() {
    let pressed = pressed(ObjectKind::HandOfHeaven);
    let (step, _) = pace_of(ObjectKind::HandOfHeaven);
    let creep = creep_of(&pressed, step);
    for pair in creep.windows(2) {
        assert!(pair[1].y > pair[0].y, "{pair:?} towards the face");
    }
    let reach = ObjectKind::HandOfHeaven.def().half_extents().expect("a unit").length();
    let end = creep[creep.len() - 1];
    assert!(
        end.y <= 256.0 + reach + step,
        "{end} backed off further than a whole spin needs"
    );
}
