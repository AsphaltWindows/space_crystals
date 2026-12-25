//! Unload All (`factions/syndicate/units/subterranean_transport.md > Placeholder stats`: F, above ground only;
//! `factions/syndicate/units/subterranean_transport.md > Rear hatch`; `sc_sim::carry`, `orders::unload`): an order,
//! untargeted and queueable, that brings the Transport to rest and then puts every passenger back on the map behind it,
//! on the rows behind its back, none overlapping it or another (`TestSim`'s no-overlap invariant I1 checks every tick),
//! each idle and facing as the Transport does (`systems/mechanics/carrying.md > Unloading`). A pocket with too little
//! room for them is `sim/holding/carriers/tests.rs`'s, and through the gate
//! `a_packed_unload_leaves_the_rest_aboard_until_a_move_and_another_f`'s.

use super::*;

/// A Guard's ring round a carrier, as `Sim::unload` spaces them: the circle round its centre that holds its Silhouette
/// however it lies, its own ([`GUARD_RADIUS`]), and `Holding::unload_gap_su`, 4 su, between it and the shape inside.
const GAP: f32 = 4.0;

/// Where unit `id` stands in `carrier`'s frame: along its facing, and across it to its left.
fn in_frame(t: &TestSim, carrier: ObjectId, id: ObjectId) -> Vec2 {
    let c = object(t, carrier);
    let ahead = sc_sim::math::facing_vector(c.facing);
    let across = Vec2::new(-ahead.y, ahead.x);
    let d = object(t, id).pos - c.pos;
    Vec2::new(d.dot(ahead), d.dot(across))
}

/// The rear hatch (`factions/syndicate/units/subterranean_transport.md > Rear hatch`): four Guards in front of a
/// Transport standing still, facing east, sent onto it, walk round it and board at its back, each behind its back edge
/// as it boards. Then, in the tick of its Unload All, all four come out, longest aboard first, on the nearest rows
/// behind it: two a row, a Guard's radius and the gap clear of its back (88.5 su behind its centre, then 133.5), 22.5
/// su either side of its middle, none at its sides or in front, none overlapping it or another. Each is idle, facing as
/// the Transport does; the Transport's order is over, its room 4 again, and the Tunnel Space in use the same.
#[test]
fn four_guards_in_front_board_at_its_back_and_come_out_behind_it() {
    let mut scenario = field().spawn(TRANSPORT, Some(P1), point(600.0, 600.0));
    for k in 0..4 {
        scenario = scenario.spawn(GUARD, Some(P1), point(800.0, 510.0 + 60.0 * k as f32));
    }
    let mut t = started(scenario);
    let transport = id(1);
    let guards: Vec<ObjectId> = (2..6).map(id).collect();
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&guards, OrderKind::Enter(transport)));
    // Where each stood in the Transport's frame as it boarded: at the end of the tick before.
    let (mut seen, mut boarded_at) = (vec![Vec2::ZERO; guards.len()], vec![None; guards.len()]);
    for _ in 0..600 {
        if aboard(&t, transport).len() == guards.len() {
            break;
        }
        for (k, &guard) in guards.iter().enumerate() {
            if t.sim().object(guard).is_some() {
                seen[k] = in_frame(&t, transport, guard);
            }
        }
        t.step();
        for (k, &guard) in guards.iter().enumerate() {
            if boarded_at[k].is_none() && t.sim().object(guard).is_none() {
                boarded_at[k] = Some(seen[k]);
            }
        }
    }
    assert_eq!(
        aboard(&t, transport).len(),
        guards.len(),
        "all four board\n{}",
        t.ascii(None)
    );
    for (k, at) in boarded_at.iter().enumerate() {
        let at = at.expect("boarded");
        println!("{:?} boards at {at} in the Transport's frame", guards[k]);
        assert!(
            at.x < -HALF.x && at.y.abs() <= HALF.y + GUARD_RADIUS + 0.01,
            "{:?} boards at its back: {at}",
            guards[k]
        );
    }
    let order_aboard = aboard(&t, transport);
    let space = space_used(&t, P1);
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[transport], OrderKind::UnloadAll));
    t.run_until(tick);
    let out: Vec<ObjectId> = unloaded(&t, transport).into_iter().map(|(_, unit)| unit).collect();
    assert_eq!(
        out, order_aboard,
        "all out in the tick of the order, longest aboard first"
    );
    let row = HALF.x + GUARD_RADIUS + GAP;
    let pitch = 2.0 * GUARD_RADIUS + GAP;
    let mut spots: Vec<(i32, i32)> = Vec::new();
    for &guard in &guards {
        let p = in_frame(&t, transport, guard);
        let rank = ((-p.x - row) / pitch).round();
        assert!(
            (-p.x - row - rank * pitch).abs() < 0.01 && rank < 2.0,
            "{guard:?} at {p}: on a row behind it"
        );
        assert!(
            (p.y.abs() - pitch / 2.0).abs() < 0.01,
            "{guard:?} at {p}: either side of its middle"
        );
        spots.push((rank as i32, p.y.signum() as i32));
        assert!(is_idle(&t, guard), "{guard:?} idles");
        assert_eq!(object(&t, guard).facing, object(&t, transport).facing);
    }
    spots.sort_unstable();
    assert_eq!(spots, [(0, -1), (0, 1), (1, -1), (1, 1)], "two rows of two");
    assert!(aboard(&t, transport).is_empty());
    assert!(is_idle(&t, transport), "its order is over");
    assert_eq!(t.sim().room(transport), CAPACITY as u32);
    assert_eq!(space_used(&t, P1), space);
}

/// Pressing F while it drives makes it stop, then unload (on the move, it stops first): a loaded Transport driving
/// east, given Unload All on its way, brakes, and its passengers come out only once it is at rest, round where it
/// stopped, short of where it was going.
#[test]
fn a_driving_transport_comes_to_rest_before_it_unloads() {
    let mut t = transport_and_guards(2);
    let transport = id(1);
    board(&mut t, &[id(2), id(3)], transport);
    let go = t.sim().tick() + 1;
    t.at(go, P1, order(&[transport], move_to(1800.0, 600.0)));
    t.run_until(go + 60);
    assert!(t.mover(1).momentum.length() > per_sec(64.0), "at speed");
    let given = t.sim().tick() + 1;
    t.at(given, P1, order(&[transport], OrderKind::UnloadAll));
    step_until(&mut t, 120, "it unloads", |t| !unloaded(t, transport).is_empty());
    let out = t.sim().tick();
    for (tick, _) in unloaded(&t, transport) {
        assert_eq!(tick, out);
    }
    assert!(out > given, "not in the tick of the order: it was braking");
    assert_eq!(t.mover(1).momentum, Vec2::ZERO, "at rest");
    let stopped = object(&t, transport).pos;
    assert!(stopped.x < 1700.0, "short of its goal: {stopped}");
    for guard in [id(2), id(3)] {
        let p = in_frame(&t, transport, guard);
        assert!(p.length() < 100.0, "{guard:?} round where it stopped: {p}");
    }
}

/// "Queueable": a Shift-queued Unload All after a Move waits for the move to end, and unloads where it ends.
#[test]
fn shift_queues_an_unload_after_a_move() {
    let mut t = transport_and_guards(2);
    let transport = id(1);
    board(&mut t, &[id(2), id(3)], transport);
    let go = t.sim().tick() + 1;
    let goal = Vec2::new(1000.0, 800.0);
    t.at(go, P1, order(&[transport], move_to(goal.x, goal.y)));
    t.at(go, P1, queued(&[transport], OrderKind::UnloadAll));
    t.run_until(go + 10);
    assert_eq!(aboard(&t, transport).len(), 2, "not yet");
    step_until(&mut t, 800, "it unloads", |t| aboard(t, transport).is_empty());
    assert!(object(&t, transport).pos.distance(goal) < 1.0, "where the move ended");
    for guard in [id(2), id(3)] {
        assert!(object(&t, guard).pos.distance(goal) < 100.0);
    }
}

/// The gate (`Sim::check_unload`): an Unload All is refused to a Transport with no one aboard
/// ([`Reject::NothingInside`], as an Eject All with no one inside) and to a Guard ([`Reject::LacksAbility`]); given to
/// a loaded Transport with a Guard beside it, the Transport takes it and the Guard ignores it.
#[test]
fn unload_all_is_refused_with_no_one_aboard_and_to_a_unit_that_carries_none() {
    let mut t = transport_and_guards(2);
    let (transport, guard, other) = (id(1), id(2), id(3));
    assert_eq!(
        gate(&t, P1, order(&[transport], OrderKind::UnloadAll)),
        Err(Reject::NothingInside)
    );
    assert_eq!(
        gate(&t, P1, order(&[guard], OrderKind::UnloadAll)),
        Err(Reject::LacksAbility)
    );
    board(&mut t, &[guard], transport);
    assert_eq!(gate(&t, P1, order(&[transport, other], OrderKind::UnloadAll)), Ok(()));
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[other], move_to(400.0, 900.0)));
    t.at(tick + 1, P1, order(&[transport, other], OrderKind::UnloadAll));
    t.run_until(tick + 1);
    assert_eq!(unloaded(&t, transport).len(), 1);
    let kind = (object(&t, other).orders.as_ref())
        .and_then(|orders| orders.current.as_ref())
        .map(|active| active.order.kind);
    assert_eq!(kind, Some(move_to(400.0, 900.0)), "the Guard keeps its move");
}

/// A pocket of open ground on tiles (4, 2) to (6, 3), x 256..448 and y 128..256, closed by cliffs but for its way east
/// on tiles (7, 2) to (8, 3), which player 2's Generator ([`PLUG`]) fills, onto the open ground east of column 8.
const POCKET: [&str; 8] = [
    "ccccccccc.......",
    "ccccccccc.......",
    "cccc............",
    "cccc............",
    "ccccccccc.......",
    "ccccccccc.......",
    "ccccccccc.......",
    "ccccccccc.......",
];
/// Player 2's Generator in [`POCKET`]'s way out; player 2 has another in the north-east corner.
const PLUG: ObjectId = ObjectId(6);

/// Unload a full Transport with the ground around it packed: only those with room come out; the rest stay and can be
/// unloaded after moving. Player 1's Transport, its 4 Guards boarded on the open ground, is put facing east at the east
/// end of [`POCKET`] (a debug command: the pocket holds no Guards beside it). Its F lets out the two longest aboard on
/// the one row behind it that the pocket has room for, and the other two stay aboard, the order over. Once the
/// Generator is gone, it drives out onto the open ground, and its next F lets the other two out behind it.
#[test]
fn a_packed_unload_leaves_the_rest_aboard_until_a_move_and_another_f() {
    let mut scenario = ScenarioBuilder::new(&POCKET.join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(TRANSPORT, Some(P1), point(860.0, 300.0));
    for (x, y) in [(660.0, 250.0), (660.0, 350.0), (720.0, 250.0), (720.0, 350.0)] {
        scenario = scenario.spawn(GUARD, Some(P1), point(x, y));
    }
    let scenario = (scenario.spawn(ObjectKind::Generator, Some(P2), tile(7, 2))).spawn(
        ObjectKind::Generator,
        Some(P2),
        tile(14, 0),
    );
    let mut t = started(scenario);
    let transport = id(1);
    let guards = [id(2), id(3), id(4), id(5)];
    board(&mut t, &guards, transport);
    let first = aboard(&t, transport);
    assert_eq!(first.len(), CAPACITY, "full");
    let put = t.sim().tick() + 1;
    let into_pocket = DebugCommand::SetPosition {
        id: transport,
        pos: Vec2::new(384.0, 192.0),
    };
    t.debug_at(put, into_pocket);
    t.run_until(put);

    let f = t.sim().tick() + 1;
    t.at(f, P1, order(&[transport], OrderKind::UnloadAll));
    step_until(&mut t, 120, "it unloads", |t| !unloaded(t, transport).is_empty());
    let out: Vec<ObjectId> = unloaded(&t, transport).iter().map(|&(_, unit)| unit).collect();
    assert_eq!(out, first[..2], "the two longest aboard, where there is room");
    for &guard in &out {
        assert!(in_frame(&t, transport, guard).x < -HALF.x, "{guard:?} behind it");
    }
    t.run(64);
    assert_eq!(aboard(&t, transport), first[2..], "no free spot: aboard still");
    assert!(is_idle(&t, transport), "the order over");

    let now = t.sim().tick();
    t.debug_at(now + 1, DebugCommand::Remove { id: PLUG });
    let goal = Vec2::new(800.0, 192.0);
    t.at(now + 2, P1, order(&[transport], move_to(goal.x, goal.y)));
    step_until(&mut t, 800, "out on the open ground", |t| {
        object(t, transport).pos.distance(goal) < 2.0 && is_idle(t, transport)
    });
    assert_eq!(aboard(&t, transport), first[2..], "aboard on the way");
    let again = t.sim().tick() + 1;
    t.at(again, P1, order(&[transport], OrderKind::UnloadAll));
    step_until(&mut t, 120, "the rest unload", |t| aboard(t, transport).is_empty());
    let rest: Vec<ObjectId> = (unloaded(&t, transport).iter())
        .filter(|&&(tick, _)| tick >= again)
        .map(|&(_, unit)| unit)
        .collect();
    assert_eq!(rest, first[2..], "the other two, after the move");
    for &guard in &rest {
        let p = in_frame(&t, transport, guard);
        assert!(p.x < -HALF.x && p.x > -100.0, "{guard:?} behind it: {p}");
    }
}

/// The rear hatch, crowded (`factions/syndicate/units/subterranean_transport.md > Rear hatch`): a loaded Transport
/// backed up against a range of Mountains, its back 2 su off them, gets no one out by its Unload All, though there is
/// room in front and at its sides: they all stay aboard, the order over. Driven off and back to face the Mountains, its
/// next Unload All lets all four out behind it.
#[test]
fn its_back_against_a_wall_unload_all_brings_nobody_out_and_turned_round_it_does() {
    let rows: Vec<String> = (0..24)
        .map(|_| format!("{}MMM{}", ".".repeat(6), ".".repeat(31)))
        .collect();
    let mut scenario = ScenarioBuilder::new(&rows.join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(TRANSPORT, Some(P1), point(960.0, 600.0));
    for k in 0..4 {
        scenario = scenario.spawn(GUARD, Some(P1), point(760.0, 510.0 + 60.0 * k as f32));
    }
    let mut t = started(scenario);
    let transport = id(1);
    let guards: Vec<ObjectId> = (2..6).map(id).collect();
    board(&mut t, &guards, transport);
    let wall = Vec2::new(576.0 + HALF.x + 2.0, 600.0);
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order(&[transport], OrderKind::Reverse(wall)));
    step_until(&mut t, 400, "it backs up to the Mountains", |t| {
        object(t, transport).pos.distance(wall) < 1.0 && is_idle(t, transport)
    });
    let f = t.sim().tick() + 1;
    t.at(f, P1, order(&[transport], OrderKind::UnloadAll));
    t.run(30);
    assert!(unloaded(&t, transport).is_empty(), "nobody out");
    assert_eq!(aboard(&t, transport).len(), CAPACITY, "all aboard still");
    assert!(is_idle(&t, transport), "the order over");
    let now = t.sim().tick() + 1;
    t.at(now, P1, order(&[transport], move_to(960.0, 600.0)));
    t.at(now, P1, queued(&[transport], move_to(680.0, 600.0)));
    step_until(&mut t, 600, "back, facing the Mountains", |t| {
        object(t, transport).pos.distance(Vec2::new(680.0, 600.0)) < 1.0 && is_idle(t, transport)
    });
    let again = t.sim().tick() + 1;
    t.at(again, P1, order(&[transport], OrderKind::UnloadAll));
    step_until(&mut t, 60, "they come out", |t| aboard(t, transport).is_empty());
    for &guard in &guards {
        let p = in_frame(&t, transport, guard);
        assert!(p.x < -HALF.x, "{guard:?} behind it: {p}");
    }
}
