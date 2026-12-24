//! Attack sequences (`systems/combat.md > AttackPhase`, `docs/architecture/combat.md > Combat`): each phase lasts
//! exactly its duration in ticks, the unit faces its target before it fires, and only Aiming and Reloading can be
//! interrupted.
//!
//! The target holds its position (`systems/controls/command_behaviors.md > HoldingPosition`), so it never moves; it may
//! fire back, which changes nothing here as long as the attacker lives (a test that runs longer than a Guard target
//! takes to kill the attacker keeps it beyond the Guard's Range). A unit left without an order looks for a target by
//! itself (`systems/controls/behaviors.md > BaseAutoTargeting`), so the tests that need the attacker to stay disengaged
//! send it away with a Move.

use sc_sim::combat::{self, AttackPhase};
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    DebugCommand, MoveGoal, ObjectId, ObjectKind, OrderKind, PlayerId, SimEvent, Target, Tick, Vec2, gu, math,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const ATTACKER: ObjectId = ObjectId(1);
const TARGET: ObjectId = ObjectId(2);

/// 16 × 8 tiles of open ground (1024 × 512 su).
const MAP: &str = "
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................
";

/// An `attacker` of player 1 (id 1) at (200, 250), facing east, and a `target` of player 2 (id 2) at `target_at`,
/// both spawned in tick 1; in tick 2 the attacker is ordered to attack and the target to hold its position.
fn engage(attacker: ObjectKind, target: ObjectKind, target_at: Vec2) -> TestSim {
    let mut t = ScenarioBuilder::new(MAP).start();
    t.spawn_unit_at(1, attacker, P1, Vec2::new(200.0, 250.0))
        .spawn_unit_at(1, target, P2, target_at)
        .order_at(2, P1, &[ATTACKER], OrderKind::Attack(TARGET), false)
        .order_at(2, P2, &[TARGET], OrderKind::Hold, false);
    t
}

/// The ticks in which `attacker`'s attacks took effect.
fn attack_ticks(t: &TestSim, attacker: ObjectId) -> Vec<Tick> {
    t.events()
        .iter()
        .filter(|(_, e)| matches!(e, SimEvent::Attacked { attacker: a, .. } if *a == attacker))
        .map(|&(tick, _)| tick)
        .collect()
}

fn phase(t: &TestSim, id: ObjectId) -> (Option<AttackPhase>, u32) {
    let state = t
        .sim()
        .object(id)
        .and_then(|o| o.attack.clone())
        .expect("a unit that attacks");
    (state.phase, state.elapsed)
}

fn may_move(t: &TestSim, id: ObjectId) -> bool {
    combat::may_move(t.sim().object(id).expect("exists"))
}

/// `factions/gdo/units/peacekeeper.md`: Aim 4, Firing 2, Cooldown 4, Reload 22, a period of 32 ticks. Ordered in
/// tick 2, it aims in ticks 2–5, fires in 6–7 (the hit lands at its end), cools down in 8–11 and reloads in 12–33; the
/// next sequence starts in 34. The target is a Field Engineer, which carries no weapon: within the Peacekeeper's
/// Range (3 grid units), a Guard would have it in its own Range of 4 and shoot back. Its 50 HP outlast the four shots.
#[test]
fn peacekeeper_attacks_every_32_ticks() {
    let mut t = engage(
        ObjectKind::Peacekeeper,
        ObjectKind::FieldEngineer,
        Vec2::new(380.0, 250.0),
    );
    let expected = [
        (2, Some(AttackPhase::Aiming { target: TARGET }), 1),
        (4, Some(AttackPhase::Aiming { target: TARGET }), 3),
        (5, Some(AttackPhase::Firing { target: Some(TARGET) }), 0),
        (6, Some(AttackPhase::Firing { target: Some(TARGET) }), 1),
        (7, Some(AttackPhase::Cooldown), 0),
        (10, Some(AttackPhase::Cooldown), 3),
        (11, Some(AttackPhase::Reloading), 0),
        (32, Some(AttackPhase::Reloading), 21),
        (33, None, 0),
        (34, Some(AttackPhase::Aiming { target: TARGET }), 1),
    ];
    for (tick, phase_after, elapsed) in expected {
        t.run_until(tick);
        assert_eq!(phase(&t, ATTACKER), (phase_after, elapsed), "after tick {tick}");
    }
    t.run_until(120);
    assert_eq!(attack_ticks(&t, ATTACKER), [7, 39, 71, 103]);
}

/// `factions/syndicate/units/guard.md`, its laser rifle: Aim 3, Firing 2, Cooldown 7, Reload 12, a period of 24 ticks.
/// Ordered in tick 2, it aims in ticks 2–4, fires in 5–6, cools down in 7–13 and reloads in 14–25; the next sequence
/// starts in 26. Its 11th hit of 7 (8, less the PointArmor 1) kills the Peacekeeper (75 HP).
#[test]
fn guard_attacks_every_24_ticks() {
    let mut t = engage(ObjectKind::Guard, ObjectKind::Peacekeeper, Vec2::new(350.0, 250.0));
    let expected = [
        (2, Some(AttackPhase::Aiming { target: TARGET }), 1),
        (3, Some(AttackPhase::Aiming { target: TARGET }), 2),
        (4, Some(AttackPhase::Firing { target: Some(TARGET) }), 0),
        (5, Some(AttackPhase::Firing { target: Some(TARGET) }), 1),
        (6, Some(AttackPhase::Cooldown), 0),
        (12, Some(AttackPhase::Cooldown), 6),
        (13, Some(AttackPhase::Reloading), 0),
        (24, Some(AttackPhase::Reloading), 11),
        (25, None, 0),
        (26, Some(AttackPhase::Aiming { target: TARGET }), 1),
    ];
    for (tick, phase_after, elapsed) in expected {
        t.run_until(tick);
        assert_eq!(phase(&t, ATTACKER), (phase_after, elapsed), "after tick {tick}");
    }
    t.run_until(260);
    assert_eq!(
        attack_ticks(&t, ATTACKER),
        [6, 30, 54, 78, 102, 126, 150, 174, 198, 222, 246]
    );
    assert!(t.sim().object(TARGET).is_none(), "dead");
}

/// `systems/controls/command_behaviors.md > AttackingObject` 2: a unit attacking from its base turns to face its target
/// while it aims (at its TurnRate, 45° a tick for infantry: `systems/units.md > StrideMovement`), and fires facing it.
#[test]
fn the_unit_turns_to_face_its_target_while_aiming() {
    // Due west of a unit facing east: half a turn, four ticks of it.
    let mut t = engage(ObjectKind::Peacekeeper, ObjectKind::Guard, Vec2::new(60.0, 250.0));
    t.run_until(2);
    let unit = t.sim().object(ATTACKER).unwrap();
    assert_eq!(
        (unit.prev_facing, unit.facing),
        (0.0, math::PI / 4.0),
        "one tick's turn"
    );
    t.run_until(7);
    assert_eq!(attack_ticks(&t, ATTACKER), [7]);
    // North-east: it turns back and fires facing it.
    t.debug_at(
        20,
        DebugCommand::SetPosition {
            id: TARGET,
            pos: Vec2::new(300.0, 150.0),
        },
    );
    t.run_until(39);
    let facing = t.sim().object(ATTACKER).unwrap().facing;
    assert!(
        (facing - math::vector_angle(Vec2::new(100.0, -100.0))).abs() < 1e-6,
        "{facing}"
    );
    assert_eq!(attack_ticks(&t, ATTACKER), [7, 39]);
}

/// `systems/combat.md > Aiming > Interruptible - true`: another command cancels the attack before anything is
/// fired. A Move takes the unit away without a shot (`systems/controls/behaviors.md > BaseAutoTargeting > Not active
/// during`: Move). After a Stop the unit has no order, acquires the enemy in sight by itself in the same tick, and
/// aims afresh: its shot lands a tick later than the one the Stop interrupted.
#[test]
fn a_new_order_interrupts_aiming() {
    let mut t = engage(ObjectKind::Peacekeeper, ObjectKind::Guard, Vec2::new(350.0, 250.0));
    let away = OrderKind::Move(Target::Point(Vec2::new(200.0, 480.0)));
    t.order_at(3, P1, &[ATTACKER], away, false);
    t.run_until(3);
    assert_eq!(phase(&t, ATTACKER), (None, 0));
    // The 230 su of the walk south take 50 steps (3 cycles of 72 su and 2 steps of 7.2): it arrives in tick 52 and,
    // idle, acquires the Guard by itself, so the walk is checked up to tick 50.
    t.run_until(50);
    assert_eq!(attack_ticks(&t, ATTACKER), [] as [Tick; 0]);
    assert_eq!(t.sim().object(ATTACKER).unwrap().attack.as_ref().unwrap().target, None);

    let mut t = engage(ObjectKind::Peacekeeper, ObjectKind::Guard, Vec2::new(350.0, 250.0));
    t.order_at(3, P1, &[ATTACKER], OrderKind::Stop, false);
    t.run_until(3);
    assert!(t.sim().object(ATTACKER).unwrap().orders.as_ref().unwrap().is_idle());
    assert_eq!(
        phase(&t, ATTACKER),
        (Some(AttackPhase::Aiming { target: TARGET }), 1),
        "a new aim, begun in the tick of the Stop"
    );
    t.run_until(10);
    assert_eq!(attack_ticks(&t, ATTACKER), [8]);
}

/// `systems/combat.md > Firing`, `systems/combat.md > Cooldown`: neither can be interrupted. A Stop given in the tick
/// the unit fires doesn't stop the shot, nor the cooldown after it; the unit can't move until it reloads
/// (`systems/combat.md > UnitBaseSource`): the movement step holds it with its goal. But the attack is disengaged: no
/// further sequence follows while the unit walks away.
#[test]
fn firing_and_cooldown_run_on_through_a_new_order() {
    let mut t = engage(ObjectKind::Peacekeeper, ObjectKind::Guard, Vec2::new(350.0, 250.0));
    t.order_at(7, P1, &[ATTACKER], OrderKind::Stop, false);
    t.order_at(
        8,
        P1,
        &[ATTACKER],
        OrderKind::Move(Target::Point(Vec2::new(900.0, 450.0))),
        false,
    );
    t.run_until(2);
    assert!(!may_move(&t, ATTACKER), "aiming");
    t.run_until(5);
    assert_eq!(
        phase(&t, ATTACKER).0,
        Some(AttackPhase::Firing { target: Some(TARGET) })
    );
    assert!(!may_move(&t, ATTACKER), "firing next");
    t.run_until(7);
    assert_eq!(attack_ticks(&t, ATTACKER), [7], "the shot lands");
    assert_eq!(phase(&t, ATTACKER), (Some(AttackPhase::Cooldown), 0));
    assert!(!may_move(&t, ATTACKER) && !combat::may_turn(t.sim().object(ATTACKER).unwrap()));
    let start = Vec2::new(200.0, 250.0);
    let pos = |t: &TestSim| t.sim().object(ATTACKER).unwrap().pos;
    t.run_until(8);
    assert_eq!(
        phase(&t, ATTACKER),
        (Some(AttackPhase::Cooldown), 1),
        "the move order doesn't cut it short"
    );
    assert_eq!(pos(&t), start, "held in place");
    t.run_until(11);
    assert_eq!(phase(&t, ATTACKER), (Some(AttackPhase::Reloading), 0));
    assert!(may_move(&t, ATTACKER), "free while reloading");
    assert_eq!(pos(&t), start, "held in place");
    let mover = t.sim().object(ATTACKER).unwrap().mover.as_ref().unwrap();
    assert_eq!(mover.goal, MoveGoal::Point(Vec2::new(900.0, 450.0)), "the move waits");
    t.run_until(12);
    assert!(pos(&t).x > start.x, "it leaves once it reloads: {}", pos(&t));
    // Three periods: no sequence followed. (Not much longer: the Guard on Hold, which it walks past, shoots it with its
    // hits of 17.)
    t.run_until(107);
    assert_eq!(attack_ticks(&t, ATTACKER), [7], "disengaged");
    assert_eq!(t.sim().object(ATTACKER).unwrap().attack.as_ref().unwrap().target, None);
}

/// `systems/combat.md > Reloading > Interruptible - true`: the unit is free to do other things, but its weapon isn't
/// ready any sooner: attacking again after a Stop fires when the reload is over, as if nothing had happened.
#[test]
fn an_interrupted_reload_keeps_counting() {
    let mut t = engage(ObjectKind::Peacekeeper, ObjectKind::Guard, Vec2::new(350.0, 250.0));
    t.order_at(16, P1, &[ATTACKER], OrderKind::Stop, false);
    t.order_at(20, P1, &[ATTACKER], OrderKind::Attack(TARGET), false);
    t.run_until(17);
    assert_eq!(phase(&t, ATTACKER), (Some(AttackPhase::Reloading), 6));
    t.run_until(80);
    assert_eq!(attack_ticks(&t, ATTACKER), [7, 39, 71]);
}

/// `systems/combat.md > Aiming`: the target must stay valid throughout; one that leaves the range cancels the aim.
/// The unit goes after it (`systems/controls/command_behaviors.md > AttackingObject` 4) and attacks again once the gap
/// between their edges is back within its Range, 3 grid units.
#[test]
fn a_target_leaving_range_cancels_the_aim_and_the_unit_goes_after_it() {
    let mut t = engage(ObjectKind::Peacekeeper, ObjectKind::Guard, Vec2::new(350.0, 250.0));
    // A gap of 280 su: beyond its Range (192), still in its owner's sight.
    let away = Vec2::new(200.0 + 280.0 + sc_sim::defs::HEAVY_INFANTRY_DIAMETER / 2.0, 250.0);
    t.debug_at(3, DebugCommand::SetPosition { id: TARGET, pos: away });
    t.run_until(3);
    assert_eq!(phase(&t, ATTACKER), (None, 0), "the aim is cancelled");
    assert_eq!(t.sim().object(ATTACKER).unwrap().pos, Vec2::new(200.0, 250.0));
    t.run_until(84);
    let unit = t.sim().object(ATTACKER).unwrap();
    // The Peacekeeper's strides from tick 4 on (in tick 3 it was still aiming), 72 su every 16 steps, steps of 7.2 su
    // and then 1.8: the target's edge is 480, so it must be 88 su on, and its 19th step (a cycle and 3 steps of 7.2),
    // in tick 22, takes it 93.59375 su on, the gap under 192; its hit lands 6 ticks (Aiming 4, Firing 2) after the tick
    // before.
    assert_eq!(
        unit.pos,
        Vec2::new(200.0 + 93.59375, 250.0),
        "it stops as soon as it is in range"
    );
    assert_eq!(
        unit.orders.as_ref().unwrap().current.as_ref().map(|a| a.order.kind),
        Some(OrderKind::Attack(TARGET)),
    );
    // Its next shot lands in tick 59, a period of 32 later.
    assert_eq!(attack_ticks(&t, ATTACKER), [27, 59]);
}

/// Out of range from the start (`systems/controls/command_behaviors.md > AttackingObject` 1): the unit approaches until
/// the target is in range, then attacks; in range from the start, it attacks from where it stands.
#[test]
fn out_of_range_the_unit_closes_in_and_in_range_it_attacks() {
    let mut far = engage(
        ObjectKind::Peacekeeper,
        ObjectKind::Guard,
        Vec2::new(200.0 + 270.0 + sc_sim::defs::HEAVY_INFANTRY_DIAMETER / 2.0, 250.0),
    );
    far.run_until(100);
    let unit = far.sim().object(ATTACKER).unwrap();
    // Its strides, 72 su every 16 steps (7.2 su in each of the first 4 steps): the target's edge is 470, so it must be
    // 78 su on; 17 steps (a cycle and a step of 7.2), 79.2 su, close the gap to under 192 su.
    assert_eq!(unit.pos, Vec2::new(279.20313, 250.0), "17 steps close the gap");
    // It moves in ticks 2 to 18; its hit lands 6 ticks (Aiming 4, Firing 2) after the tick before; a shot every 32
    // ticks.
    assert_eq!(attack_ticks(&far, ATTACKER), [23, 55, 87]);
    assert!(!unit.orders.as_ref().unwrap().is_idle());

    let mut near = engage(
        ObjectKind::Peacekeeper,
        ObjectKind::Guard,
        Vec2::new(200.0 + gu(3.0), 250.0),
    );
    near.run_until(100);
    assert_eq!(attack_ticks(&near, ATTACKER), [7, 39, 71]);
    assert_eq!(near.sim().object(ATTACKER).unwrap().pos, Vec2::new(200.0, 250.0));
}

/// `systems/combat.md > ValidTarget`: a unit can't attack itself; the order completes at once.
#[test]
fn a_unit_ordered_to_attack_itself_drops_the_order() {
    let mut t = engage(ObjectKind::Peacekeeper, ObjectKind::Guard, Vec2::new(350.0, 250.0));
    t.order_at(3, P1, &[ATTACKER], OrderKind::Attack(ATTACKER), false);
    t.run_until(3);
    assert_eq!(phase(&t, ATTACKER), (None, 0), "the aim at the Guard was interrupted");
    t.run_until(4);
    let unit = t.sim().object(ATTACKER).unwrap();
    assert!(unit.orders.as_ref().unwrap().is_idle());
    // Without an order it picks the Guard again by itself, and its shot lands two ticks late.
    t.run_until(10);
    assert_eq!(attack_ticks(&t, ATTACKER), [9]);
}
