//! Both stages Shift-queued as order steps (`orders::anchor`), on the game of `super`: a launch goes off at its turn
//! from where the caster stands then, a teleport at its turn while the anchor flies, each dropped when it can't go off
//! then (`systems/mechanics/anchored_teleport.md > Stage 2: teleport`).

use super::*;

fn order(kind: OrderKind, queue: bool) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![CASTER],
            kind,
            queue,
        },
    }
}

fn walk(to: Vec2) -> PlayerCommand {
    order(OrderKind::Move(Target::Point(to)), false)
}

fn launch(at: Vec2) -> PlayerCommand {
    order(OrderKind::PhaseAnchor { at }, true)
}

fn shift() -> PlayerCommand {
    order(OrderKind::PhaseShift, true)
}

/// Steps until a tick whose events `until` matches: every event up to it.
fn run_until(sim: &mut Sim, until: impl Fn(&SimEvent) -> bool) -> Vec<SimEvent> {
    let mut all = Vec::new();
    for _ in 0..1500 {
        let events = step(sim, Vec::new());
        let done = events.iter().any(&until);
        all.extend(events);
        if done {
            return all;
        }
    }
    panic!("never came");
}

fn launched(events: &[SimEvent]) -> Vec<(Vec2, Vec2)> {
    (events.iter())
        .filter_map(|e| match *e {
            SimEvent::AnchorLaunched {
                unit: CASTER, from, to, ..
            } => Some((from, to)),
            _ => None,
        })
        .collect()
}

fn shifted(events: &[SimEvent]) -> Vec<Vec2> {
    (events.iter())
        .filter_map(|e| match *e {
            SimEvent::PhaseShifted { unit: CASTER, from, .. } => Some(from),
            _ => None,
        })
        .collect()
}

fn is_dropped(e: &SimEvent) -> bool {
    matches!(e, SimEvent::OrderDropped { unit: CASTER, .. })
}

fn dropped(events: &[SimEvent]) -> Vec<OrderKind> {
    (events.iter())
        .filter_map(|e| match *e {
            SimEvent::OrderDropped { unit: CASTER, order } => Some(order),
            _ => None,
        })
        .collect()
}

fn pos(sim: &Sim) -> Vec2 {
    sim.object(CASTER).unwrap().pos
}

/// A walk, then a queued launch: nothing flies until the caster arrives, then it launches from where it stands, its
/// cooldown starting then.
#[test]
fn a_queued_launch_goes_off_on_arrival_from_there() {
    let (_defs, mut sim) = game();
    let there = FROM + Vec2::new(400.0, 0.0);
    let at = there + Vec2::new(0.0, -200.0);
    step(&mut sim, vec![walk(there)]);
    assert_eq!(refused(&sim, &launch(at)), None);
    let events = step(&mut sim, vec![launch(at)]);
    assert_eq!(launched(&events), Vec::new(), "not at once");
    assert_eq!(sim.ability_cooldown(CASTER, KEY), None);
    let events = run_until(&mut sim, |e| matches!(e, SimEvent::AnchorLaunched { .. }));
    let [(from, to)] = launched(&events)[..] else {
        panic!("one launch");
    };
    assert!(from.distance(there) < 40.0, "launched on arrival: {from}");
    assert!(near(from, pos(&sim)), "from where it stands");
    assert!(near(to, at));
    assert_eq!(dropped(&events), Vec::new());
    assert_eq!(
        sim.ability_cooldown(CASTER, KEY),
        Some((COOLDOWN - 1, COOLDOWN)),
        "its cooldown started then"
    );
}

/// A queued launch whose cooldown still runs at its turn is dropped, no cooldown restarted and nothing launched.
#[test]
fn a_queued_launch_cooling_down_at_its_turn_is_dropped() {
    let (_defs, mut sim) = game();
    step(&mut sim, vec![press(FROM + Vec2::new(0.0, 160.0))]);
    let t = sim.tick();
    let at = FROM + Vec2::new(200.0, -200.0);
    step(&mut sim, vec![walk(FROM + Vec2::new(200.0, 0.0))]);
    assert_eq!(refused(&sim, &launch(at)), None, "queued while cooling down");
    step(&mut sim, vec![launch(at)]);
    let events = run_until(&mut sim, is_dropped);
    assert_eq!(dropped(&events), vec![OrderKind::PhaseAnchor { at }]);
    assert_eq!(launched(&events), Vec::new());
    let left = COOLDOWN - 1 - (sim.tick() - t);
    assert_eq!(
        sim.ability_cooldown(CASTER, KEY),
        Some((left, COOLDOWN)),
        "the first still running, none restarted"
    );
    assert!(sim.object(CASTER).unwrap().orders.as_ref().is_none_or(|o| o.is_idle()));
}

/// A teleport may be queued only while the anchor flies: refused before the launch, and while a launch is merely
/// queued.
#[test]
fn a_queued_shift_is_refused_while_no_anchor_flies() {
    let (_defs, mut sim) = game();
    assert_eq!(refused(&sim, &shift()), Some(Reject::NoAnchor));
    step(&mut sim, vec![walk(FROM + Vec2::new(400.0, 0.0))]);
    step(&mut sim, vec![launch(FROM + Vec2::new(400.0, -200.0))]);
    assert_eq!(sim.anchor_of(CASTER), None);
    assert_eq!(
        refused(&sim, &shift()),
        Some(Reject::NoAnchor),
        "a queued launch is no anchor"
    );
}

/// Queued behind a walk while a slow anchor flies, the teleport goes off once the caster arrives, from there.
#[test]
fn a_queued_shift_while_one_flies_teleports_at_its_turn() {
    let (_defs, mut sim) = game_with(anchor(2.0, COOLDOWN));
    step(&mut sim, vec![press(FROM + Vec2::new(320.0, 0.0))]);
    let there = FROM + Vec2::new(0.0, -120.0);
    step(&mut sim, vec![walk(there)]);
    assert_eq!(refused(&sim, &shift()), None);
    let events = step(&mut sim, vec![shift()]);
    assert_eq!(shifted(&events), Vec::new(), "not at once");
    let events = run_until(&mut sim, |e| matches!(e, SimEvent::PhaseShifted { .. }));
    let [from] = shifted(&events)[..] else {
        panic!("one teleport");
    };
    assert!(from.distance(there) < 40.0, "teleported on arrival: {from}");
    assert_eq!(dropped(&events), Vec::new());
    assert_eq!(sim.anchor_of(CASTER), None, "its anchor used");
}

/// Its anchor landed before its turn, a queued teleport is dropped, the caster staying where it arrived.
#[test]
fn a_queued_shift_whose_anchor_landed_first_is_dropped() {
    let (_defs, mut sim) = game();
    step(&mut sim, vec![press(FROM + Vec2::new(0.0, 160.0))]);
    step(&mut sim, vec![walk(FROM + Vec2::new(400.0, 0.0))]);
    assert_eq!(refused(&sim, &shift()), None, "accepted while it flies");
    step(&mut sim, vec![shift()]);
    let events = run_until(&mut sim, is_dropped);
    assert_eq!(fizzles(&events).len(), 1, "landed first");
    assert_eq!(dropped(&events), vec![OrderKind::PhaseShift]);
    assert_eq!(shifted(&events), Vec::new());
}
