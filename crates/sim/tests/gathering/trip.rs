//! One Drone's loop (`factions/colonists/units/drone.md > Gathering`): its trip, pinned at TRIP ticks (`TRIP`), and
//! mining interrupted by another order (`systems/mechanics/gathering.md > Interrupted mining`).

use super::*;

/// One Drone, the patch 2 grid units from the node. It mines for 2 s, the
/// patch loses 8 as the mining ends, it unloads for 0.125 s, and the bank rises by 8 at the end of each drop-off.
/// The trip time with DragMovement is pinned here: 125 ticks, the 64 of mining and the 4 of drop-off, 29 out and 28
/// back from rest to within reach, thrusting at 0.3375 and 0.1125 su/tick² against a drag of 0.075, braking in the
/// last ticks.
#[test]
fn one_drone_carries_loads_of_eight_from_the_patch_to_the_node() {
    let mut t = one_patch(1500).start();
    let start = bank(&t, P1);
    gather(&mut t, 1, P1, &[3], 1);
    // The first leg: from rest to within reach of the patch, 65.5 su, turning north as it sets off: 25 ticks, thrusting
    // up to 0.45 su/tick² facing it against a drag of 0.075.
    let began = mines_from(&mut t, 3);
    assert_eq!(began, 25);
    assert_eq!(drop_off(&t, 3), Some(id(2)), "auto-assigned: the nearest Egress Node");
    assert_eq!(order(&t, 3), Some(OrderKind::Gather(id(1))));
    // `factions/colonists/units/drone.md > Gathering`: MiningDuration. The load is taken as the mining ends, in the
    // economy phase.
    t.run_until(began + MINING - 2);
    assert_eq!((load(&t, 3), remaining(&t, 1)), (0, 1500));
    assert_eq!(
        phase(&t, 3),
        Some(GatherPhase::Mining {
            done: MINING - 1,
            load: None
        })
    );
    t.step();
    assert_eq!((load(&t, 3), remaining(&t, 1)), (LOAD, 1500 - LOAD));
    assert_eq!(phase(&t, 3), Some(GatherPhase::ToDropOff));
    assert_eq!(bank(&t, P1), start, "nothing enters the pool before the drop-off");
    // The way back, then DropOffDuration.
    let unloading = run_to(&mut t, 80, "it unloads", |t| {
        matches!(phase(t, 3), Some(GatherPhase::DroppingOff { .. }))
    });
    assert_eq!(
        unloading,
        began + MINING - 1 + 29,
        "29 ticks from the patch to within reach of the node: thrust, top speed never reached, braking"
    );
    assert_eq!((load(&t, 3), bank(&t, P1)), (LOAD, start));
    t.run(DROP_OFF - 1);
    assert_eq!((load(&t, 3), bank(&t, P1)), (0, start + LOAD));
    assert_eq!(deliveries(&t), [(unloading + DROP_OFF - 1, 3, 2, LOAD)]);
    // And again, for good: a delivery every TRIP ticks, the first loop one tick longer.
    t.run_until(unloading + DROP_OFF - 1 + 5 * TRIP + 1);
    let ticks: Vec<Tick> = deliveries(&t).iter().map(|d| d.0).collect();
    assert_eq!(ticks, [120, 246, 371, 496, 621, 746]);
    assert_eq!(bank(&t, P1), start + 6 * LOAD);
    assert_eq!(
        remaining(&t, 1) + load(&t, 3) + 6 * LOAD,
        1500,
        "nothing lost on the way"
    );
    assert_eq!(
        order(&t, 3),
        Some(OrderKind::Gather(id(1))),
        "a Gather never ends on its own"
    );
    assert_eq!(t.sim().returning_drones(id(2)), [id(3)]);
}

/// Order a mining Drone away at frame 40 (`systems/mechanics/gathering.md > Interrupted mining`): it carries nothing;
/// another waiting Drone starts mining that patch immediately: the Drone that
/// waited mines from that very tick.
#[test]
fn interrupted_mining_collects_nothing_and_frees_the_patch_at_once() {
    // Patch 1, node 2, Drone 3 (south) mines, Drone 4 (north) waits.
    let mut t = one_patch(1500).spawn(DRONE, Some(P1), centre(5, 0)).start();
    gather(&mut t, 1, P1, &[3, 4], 1);
    let began = mines_from(&mut t, 3);
    assert!(is_waiting(&t, 4));
    let away = OrderKind::Move(Target::Point(Vec2::new(800.0, 288.0)));
    t.order_at(began + 40, P1, &[id(3)], away, false);
    t.run_until(began + 40);
    assert_eq!((order(&t, 3), load(&t, 3), remaining(&t, 1)), (Some(away), 0, 1500));
    assert_eq!(phase(&t, 4), Some(GatherPhase::Mining { done: 1, load: None }));
    t.run_until(began + 40 + MINING - 1);
    assert_eq!((load(&t, 4), remaining(&t, 1)), (LOAD, 1500 - LOAD));
}

/// A patch's last 3 take a full load's time (`systems/mechanics/gathering.md > Last load of a patch`), and
/// `systems/mechanics/gathering.md > Interrupted mining` counts from it: a Drone ordered away from them at frame 40,
/// past 3 times its time per resource but short of the 64, collects nothing, and the patch keeps its 3.
#[test]
fn a_drone_ordered_away_from_a_patchs_last_3_at_frame_40_collects_nothing() {
    let mut t = one_patch(3).start();
    gather(&mut t, 1, P1, &[3], 1);
    let began = mines_from(&mut t, 3);
    let away = OrderKind::Move(Target::Point(Vec2::new(800.0, 288.0)));
    t.order_at(began + 40, P1, &[id(3)], away, false);
    t.run_until(began + MINING);
    assert_eq!((order(&t, 3), load(&t, 3), remaining(&t, 1)), (Some(away), 0, 3));
}
