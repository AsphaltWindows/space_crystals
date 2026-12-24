//! Parking at the Factory (`core/entities.md > Entrance and exit > Exit Doorway` point 7; `sim/producers/park.rs`):
//! five Raptors and five Twisters at the Factory with the default point, the 5th Raptor stalling in the doorway; and
//! with the point cleared, the stall stays the player's. The Junkyard's cases are `tests/junkyard/parking.rs`'.

use sc_sim::defs::MovementAttrs;
use sc_sim::{MoveGoal, MoveStatus};

use super::*;

/// Runs `t` until the Factory has released `count` units in all, checking every tick that it never waits for its
/// doorway; then for `settle` more ticks, calling `each` after every tick. Returns the units, in the order they came
/// out.
fn release_all(t: &mut TestSim, count: usize, settle: Tick, mut each: impl FnMut(&TestSim)) -> Vec<ObjectId> {
    let limit = t.sim().tick() + count as Tick * TWISTER_FRAMES + 100;
    while produced(t, WORKS).len() < count {
        assert!(
            t.sim().tick() < limit,
            "{} out\n{}",
            produced(t, WORKS).len(),
            t.ascii(None)
        );
        t.step();
        let stalled = t.sim().production_status(WORKS).is_some_and(|status| status.waiting);
        assert!(!stalled, "tick {}: stalled\n{}", t.sim().tick(), t.ascii(None));
        each(t);
    }
    for _ in 0..settle {
        t.step();
        each(t);
    }
    produced(t, WORKS).into_iter().map(|(_, unit)| unit).collect()
}

/// Five Raptors and five Twisters at the Factory, with the default point, queued at once, the five Raptors first. The
/// Raptors come out one after the other, the Factory never waiting for its doorway while they do, and each is sent to
/// the free spot nearest the rally point where it fits as it comes out (`core/entities.md > Entrance and exit > Exit
/// Doorway` point 7, Parking around a taken rally point): the first onto the point, the 2nd and the 3rd round it,
/// clear of the doorway's way out (the box a Raptor has just outside side B, touching it, `Sim::park`); the 4th to a
/// spot beside that way out, nearer the door than the point and inside the turning circle it leaves the doorway on,
/// which it reaches only by a forward loop. Its loop meets a parked Raptor and it stops short, in the way out; the 5th
/// stands in the doorway behind it, stopped, its move over, and the Factory waits for its doorway, the five Twisters
/// still queued: a later vehicle stalls in the doorway where an earlier one stands in its loop, as the design accepts.
/// The four out are stopped, idle, round the point, none farther from it than 3 grid units and its own reach (the half
/// diagonal of its Silhouette), no two boxes overlapping.
#[test]
fn five_raptors_take_the_nearest_free_spots_round_the_default_rally_point_and_the_fifth_stalls_in_the_doorway() {
    let mut t = works(5);
    for kind in [RAPTOR; 5].into_iter().chain([TWISTER; 5]) {
        t.at(2, P1, train(kind));
    }
    t.run_until(2);
    let door = door(&t, WORKS);
    let Some(Rally::Point(point)) = rally_of(&t, WORKS) else {
        panic!("a default rally point");
    };
    // The spot each Raptor is sent to as it comes out.
    let mut spots: Vec<Vec2> = Vec::new();
    let raptors = release_all(&mut t, 5, 400, |t| {
        if let Some(&(_, raptor)) = produced(t, WORKS).get(spots.len())
            && let MoveGoal::Point(spot) = t.mover(raptor.0).goal
        {
            spots.push(spot);
        }
    });
    assert_eq!(raptors.len(), 5);
    assert_eq!(spots.len(), 5, "each sent to a spot");
    let radius = 3.0 * 64.0;
    let (along, across) = (door.outward().abs(), Vec2::new(-door.outward().y, door.outward().x));
    let lane = Shape::rect(
        door.middle() + door.outward() * RAPTOR_HALF.x,
        along * RAPTOR_HALF.x + (Vec2::ONE - along) * RAPTOR_HALF.y,
    );
    for (i, &raptor) in raptors[..4].iter().enumerate() {
        let o = object(&t, raptor);
        assert_eq!(o.kind, RAPTOR, "{i}");
        assert!(parked(&t, raptor), "{i}: parked: {:?}", t.mover(raptor.0));
        let reach = o.def().half_extents().unwrap().length();
        assert!(
            o.pos.distance(point) <= radius + reach,
            "{i} round the point: {}, {} su off\n{}",
            o.pos,
            o.pos.distance(point),
            t.ascii(None)
        );
        assert!(
            i == 3 || !shape(&t, raptor).overlaps(&lane),
            "{i}: clear of the doorway's way out: at {}",
            o.pos
        );
        for &other in &raptors[i + 1..4] {
            assert!(
                !shape(&t, raptor).overlaps(&shape(&t, other)),
                "{raptor:?} and {other:?}"
            );
        }
    }
    assert!(
        object(&t, raptors[0]).pos.distance(point) < 1.0,
        "the first on the point"
    );
    // The 4th's spot: beside the way out, nearer the door than the point, and inside the circle of its
    // MinimumTurnRadius on that side of where it leaves the doorway, facing out.
    let (spot, fourth) = (spots[3], raptors[3]);
    let from_door = spot - door.middle();
    assert!(
        from_door.dot(door.outward()) < RALLY_OUT && from_door.dot(across).abs() > RAPTOR_HALF.y,
        "the 4th's spot beside the way out: {spot}"
    );
    let MovementAttrs::FixedTurnRadius {
        minimum_turn_radius, ..
    } = RAPTOR.def().unit.as_ref().expect("a unit").movement
    else {
        panic!("FixedTurnRadiusMovement");
    };
    let lip = door.middle() + door.outward() * RAPTOR_HALF.x;
    let centre = lip + across * minimum_turn_radius.copysign(from_door.dot(across));
    assert!(
        centre.distance(spot) < minimum_turn_radius,
        "the 4th's spot inside its turning circle: {spot}"
    );
    let at = object(&t, fourth).pos;
    assert!(
        at.distance(spot) > 1.0 && shape(&t, fourth).overlaps(&lane),
        "the 4th short of its spot, in the way out: at {at}"
    );
    assert!(
        raptors[..3]
            .iter()
            .any(|&other| shape(&t, other).gap(&shape(&t, fourth)) < 1.0),
        "the 4th against a parked Raptor: at {at}"
    );
    let fifth = raptors[4];
    let mover = t.mover(fifth.0);
    assert!(
        mover.exit == Some(WORKS) && mover.momentum == Vec2::ZERO && t.status(fifth.0) == MoveStatus::Arrived,
        "the 5th in the doorway, stopped: {mover:?}"
    );
    step_until(&mut t, TWISTER_FRAMES, "the Factory waiting for its doorway", |t| {
        t.sim().production_status(WORKS).is_some_and(|status| status.waiting)
    });
    assert_eq!(produced(&t, WORKS).len(), 5, "the Twisters still queued");
}

/// `core/entities.md > Entrance and exit > Exit Doorway`
#[test]
fn with_the_rally_point_cleared_the_stall_stays_the_players() {
    let mut t = works(0);
    t.at(
        2,
        P1,
        production(WORKS, ProductionCommand::SetRally(Target::Object(WORKS))),
    );
    t.run_until(2);
    assert_eq!(rally_of(&t, WORKS), None, "cleared");
    let door = door(&t, WORKS);
    for _ in 0..3 {
        t.at(3, P1, train(RAPTOR));
    }
    let half = RAPTOR_HALF.x;
    step_until(&mut t, 3 * RAPTOR_FRAMES, "two Raptors out", |t| {
        produced(t, WORKS).len() == 2
    });
    run_for(&mut t, 2 * RAPTOR_FRAMES);
    let [(_, first), (_, second)] = produced(&t, WORKS)[..] else {
        panic!("two Raptors: {:?}", produced(&t, WORKS));
    };
    let first_at = door.middle() + door.outward() * half;
    assert!(
        object(&t, first).pos.distance(first_at) < 1e-3,
        "the first just clear of side B: {}",
        object(&t, first).pos
    );
    let second_at = door.middle() - door.outward() * half;
    assert!(
        object(&t, second).pos.distance(second_at) <= 1.0 / 64.0,
        "the second fully inside: {}",
        object(&t, second).pos
    );
    let (a, b) = (shape(&t, first), shape(&t, second));
    assert!(!a.overlaps(&b) && a.gap(&b) < 0.1, "touching the first");
    assert_eq!(t.mover(second.0).exit, Some(WORKS), "the second still in the doorway");
    assert_eq!(produced(&t, WORKS).len(), 2, "the third waits inside");
    let status = t.sim().production_status(WORKS).expect("a producer");
    assert!(status.waiting, "{status:?}");
    let away = door.middle() + door.outward() * 400.0;
    let next = t.sim().tick() + 1;
    t.at(next, P1, order(&[first], OrderKind::Move(at(away))));
    step_until(&mut t, 200, "the third out", |t| produced(t, WORKS).len() == 3);
}
