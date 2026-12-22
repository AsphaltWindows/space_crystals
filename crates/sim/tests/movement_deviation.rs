//! A unit that strays from its leg (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, step 4):
//! within the tolerance, or farther but with a clear line and within 1 grid unit, it plans nothing (the steering heads
//! for its waypoint); beyond 1 grid unit, or with no line to its waypoint, it plans a new path at once. The scenes here
//! are the ones the sim's own pushes can stage: jostled units in crowds. A unit carried 70 su off its route or pushed
//! behind the end of a wall can't be staged by a push of the sim's (a teleport plans again by its own rule), so the
//! checks that need them are the lib tests of `paths/checks/tests.rs`.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{MoveStatus, ObjectId};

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
        repaths += t.sim().move_counters().deviation_repaths.iter().sum::<u32>();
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
        repaths += t.sim().move_counters().deviation_repaths.iter().sum::<u32>();
        if (1..=16).all(|id| mover(&t, id).status == MoveStatus::Arrived) {
            assert_eq!(repaths, 0, "tick {tick}: deviation re-paths");
            return;
        }
    }
    panic!("not all arrived: {repaths} deviation re-paths");
}
