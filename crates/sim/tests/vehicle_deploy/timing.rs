//! How long a deploy takes, and what the unit does meanwhile (`factions/gdo/units/artillery_rig.md > Modes`): it stays
//! the mobile type until the process completes.

use super::*;

/// It takes 48 ticks, during which the Rig neither moves nor attacks, and stays an Artillery Rig until the last tick,
/// then becomes the Deployed kind: a Deploy given in tick `t` starts at once, none of its 96 frames done, and takes one
/// a tick: the Rig is an Artillery Rig through tick `t + 47`, 47 frames done; in tick `t + 48` it is an Artillery Rig
/// (Deployed), with its `SimEvent::KindChanged`, idle, its deploy done. It stands on its spot, facing as it did,
/// throughout.
#[test]
fn a_deploy_takes_48_frames_and_the_rig_stays_mobile_until_the_last() {
    let mut t = field(RIG, |b| b);
    let at = place(&t, UNIT);
    let given = give(&mut t, &[UNIT], deploy(), false);
    for done in 0..FRAMES {
        let tick = t.sim().tick();
        assert_eq!(tick, given + done);
        assert_eq!(kind_of(&t, UNIT), RIG, "tick {tick}");
        assert_eq!(current(&t, UNIT), Some(deploy()), "tick {tick}");
        assert_eq!(progress(&t, UNIT), Some((DEPLOYED, done, FRAMES)), "tick {tick}");
        assert_eq!(place(&t, UNIT), at, "tick {tick}: it stands");
        t.step();
    }
    assert_eq!(t.sim().tick(), given + FRAMES);
    assert_eq!(kind_of(&t, UNIT), DEPLOYED);
    assert_eq!(kind_changes(&t), [(given + FRAMES, UNIT, DEPLOYED)]);
    assert_eq!((progress(&t, UNIT), current(&t, UNIT)), (None, None));
    assert!(queued(&t, UNIT).is_empty() && dropped(&t).is_empty());
    assert_eq!(place(&t, UNIT), at);
    t.run(200);
    assert_eq!((kind_of(&t, UNIT), place(&t, UNIT)), (DEPLOYED, at), "and stays so");
}

/// A Rig driving at full speed when its Deploy comes first brakes to a complete stop, as at any order that stops it
/// (`Mover::stop`: its Deceleration of a quarter su a frame, from 4 su a frame), driving nowhere, none of its frames
/// done meanwhile (`systems/mechanics/modes.md > Archetype: Deploy (an order)`). Its 96 frames start in the tick its
/// momentum reaches zero, and it deploys where it stopped, standing there throughout: the deploy takes its braking
/// time and 96 frames from the order.
#[test]
fn a_driving_rig_stops_before_its_frames_run() {
    let mut t = field(RIG, |b| b);
    give(&mut t, &[UNIT], move_to(from_home(gu(10.0), 0.0)), false);
    t.run(80);
    assert!(t.mover(UNIT.0).momentum.length() > 3.9, "at full speed");
    let given = give(&mut t, &[UNIT], deploy(), false);
    while t.mover(UNIT.0).momentum.length() > 0.0 {
        let tick = t.sim().tick();
        assert!(tick < given + 20, "it stops in about sixteen frames");
        assert_eq!(current(&t, UNIT), Some(deploy()), "tick {tick}");
        assert_eq!(
            progress(&t, UNIT),
            Some((DEPLOYED, 0, FRAMES)),
            "tick {tick}: it brakes, no frame done"
        );
        t.step();
    }
    let (rest, stopped) = (t.sim().tick(), place(&t, UNIT));
    let braking = rest - given;
    assert!(braking > 0, "it carried momentum");
    for done in 0..FRAMES {
        let tick = t.sim().tick();
        assert_eq!(progress(&t, UNIT), Some((DEPLOYED, done, FRAMES)), "tick {tick}");
        assert_eq!(
            (kind_of(&t, UNIT), place(&t, UNIT)),
            (RIG, stopped),
            "tick {tick}: it stands"
        );
        t.step();
    }
    assert_eq!((kind_of(&t, UNIT), place(&t, UNIT)), (DEPLOYED, stopped));
    assert_eq!(
        kind_changes(&t),
        [(given + braking + FRAMES, UNIT, DEPLOYED)],
        "braking time and 96 frames"
    );
}

/// Stop doesn't interrupt it: once deploying has started it always runs to completion. A Stop halfway is held like any
/// order, and the deploy completes on time; the Stop then leaves the deployed Rig idle, nothing dropped.
#[test]
fn stop_doesnt_interrupt_a_deploy() {
    let mut t = field(RIG, |b| b);
    let given = give(&mut t, &[UNIT], deploy(), false);
    t.run(40);
    give(&mut t, &[UNIT], OrderKind::Stop, false);
    assert_eq!(current(&t, UNIT), Some(deploy()));
    assert_eq!(queued(&t, UNIT), [OrderKind::Stop]);
    assert_eq!(progress(&t, UNIT), Some((DEPLOYED, 41, FRAMES)), "it goes on");
    t.run_until(given + FRAMES);
    assert_eq!(kind_changes(&t), [(given + FRAMES, UNIT, DEPLOYED)]);
    assert_eq!((current(&t, UNIT), queued(&t, UNIT)), (None, vec![]));
    assert!(dropped(&t).is_empty());
}

/// Undeploying is symmetric: the deployed Rig's Undeploy takes 96 frames, a deployed Rig until the last, and Stop
/// doesn't interrupt it either; then it is an Artillery Rig, which drives again.
#[test]
fn undeploying_takes_48_frames_too() {
    let mut t = deployed(|b| b);
    let at = place(&t, UNIT);
    let given = give(&mut t, &[UNIT], undeploy(), false);
    give(&mut t, &[UNIT], OrderKind::Stop, false);
    t.run_until(given + FRAMES - 1);
    assert_eq!(kind_of(&t, UNIT), DEPLOYED);
    assert_eq!(progress(&t, UNIT), Some((RIG, FRAMES - 1, FRAMES)));
    assert_eq!(place(&t, UNIT), at);
    t.step();
    assert_eq!(kind_of(&t, UNIT), RIG);
    assert_eq!(kind_changes(&t).last(), Some(&(given + FRAMES, UNIT, RIG)));
    let goal = from_home(gu(4.0), 0.0);
    give(&mut t, &[UNIT], move_to(goal), false);
    t.run(400);
    assert!(t.pos(UNIT.0).distance(goal) < 8.0, "it drives: {}", t.pos(UNIT.0));
}

/// A deployed Rig that shells a Peacekeeper by itself (auto-targeting on once it has deployed), told to undeploy
/// halfway through the aim of its next shell, fires no more: its aim is given up, and its turret, with an order that
/// names no target, scans for nothing while it undeploys, the Peacekeeper still in range and firing at it. Undeployed,
/// it has no attack.
#[test]
fn a_rig_that_undeploys_fires_no_new_shell() {
    let mut t = deployed(|b| b.spawn(PK, Some(P2), SpawnAt::Point(east_of_rig(4.0))));
    let on = t.sim().tick() + 1;
    t.debug_at(on, DebugCommand::SetAutoTargeting { on: true });
    t.run(120);
    let first = blasts_by(&t, UNIT);
    assert_eq!(first.len(), 1, "one shell so far: {first:?}");
    // Its next aim, of 16 frames, starts after its Cooldown of 48 and its Reload of 48.
    t.run_until(first[0] + 48 + 48 + 8);
    let given = give(&mut t, &[UNIT], undeploy(), false);
    t.run_until(given + FRAMES);
    assert_eq!(kind_of(&t, UNIT), RIG);
    assert!(object(&t, UNIT).attack.is_none(), "mobile, no attack");
    t.run(200);
    assert_eq!(blasts_by(&t, UNIT), first, "no shell after the first");
    assert!(t.sim().object(id(2)).is_some(), "the Peacekeeper lives, in range");
}
