//! What ends a channel and what starts one (`super`; `orders/shroud.rs`; `factions/cults/units/disciple.md >
//! Placeholder stats > Shroud numbers`).

use sc_sim::testing::invariants::Invariants;
use sc_sim::{Command, PlayerCommand, Reject, Sim, Target, TickInputs};

use super::*;

/// A point of energy in `Object::energy`'s units, and what the Disciple's 0.75 a second adds in a tick (1,536 units).
const ONE: u32 = sc_sim::energy::ONE;
const A_TICK: u32 = 1536;

fn shroud(queue: bool) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![ObjectId(1)],
            kind: OrderKind::Shroud,
            queue,
        },
    }
}

fn energy(sim: &Sim) -> u32 {
    sim.object(ObjectId(1)).and_then(|o| o.energy).expect("a pool")
}

/// The Disciple (1) under its own cloud, shot by player 2's Militant (2) from outside it, takes the releases' shares
/// and channels on; a Move ends its channel in the tick it is given. The Militant fires every 20 ticks, and a release
/// comes 16 ticks after the shot it carries, before the next: a release every 20 ticks, one shot in each. The cloud
/// lingers where it was as the Disciple walks off, and vanishes 48 ticks after the Move.
#[test]
fn damage_doesnt_end_the_channel_and_a_new_order_does() {
    let mut t = quiet(
        flat(20, 14)
            .spawn(DISCIPLE, Some(P1), point(400.0, 400.0))
            .spawn(MILITANT, Some(P2), point(400.0, 620.0))
            .start(),
    );
    order(&mut t, 1, P1, &[1], OrderKind::Shroud);
    order(&mut t, 2, P2, &[2], OrderKind::Attack(ObjectId(1)));
    step_until(&mut t, 200, "three releases on the Disciple", |t| {
        hits_on(t, 1).len() == 3
    });
    assert!(
        hits_on(&t, 1).iter().all(|&(_, by, damage)| (by, damage) == (1, 0.5)),
        "{:?}",
        hits_on(&t, 1)
    );
    let (first, second) = (releases(&t)[0].clone(), releases(&t)[1].clone());
    assert_eq!(
        (second.0 - first.0, first.2, second.2),
        (20, 4.0, 4.0),
        "{:?}",
        releases(&t)
    );
    assert_eq!(clouds(&t), [vec![1]], "it channels on");
    let ended = |t: &TestSim| {
        (t.events().iter())
            .find(|(_, e)| matches!(e, SimEvent::ShroudEnded { .. }))
            .map(|e| e.0)
    };
    assert_eq!(ended(&t), None);
    let moved = t.sim().tick() + 1;
    order(
        &mut t,
        moved,
        P1,
        &[1],
        OrderKind::Move(Target::Point(Vec2::new(400.0, 200.0))),
    );
    t.step();
    assert_eq!(ended(&t), Some(moved), "the Move ended it at once");
    let members: Vec<_> = (t.sim().clouds().list().iter())
        .flat_map(|c| c.members.clone())
        .collect();
    assert_eq!(members.len(), 1, "its cloud lingers: {members:?}");
    assert_eq!(
        (members[0].at, members[0].until),
        (Vec2::new(400.0, 400.0), Some(moved + LINGER)),
        "where it was"
    );
    t.run_until(moved + LINGER - 1);
    assert_eq!(clouds(&t), [vec![1]], "a tick before its time");
    assert!(t.pos(1).y < 400.0 - 40.0, "walking off: {}", t.pos(1));
    t.step();
    assert_eq!(clouds(&t), Vec::<Vec<u32>>::new(), "gone 48 ticks after the Move");
}

/// From full, 200 energy (a save edited to it), the channel pays its drain of 10,240 units a tick, its regeneration of
/// 1,536 going on, 1,505 ticks (`orders/shroud.rs`), and ends in the next, when its energy (7,680 units, 15/128 of a
/// point) can't pay one: 1,505 ticks, 47.0 s, after it started, about 47 s from full. Then the gate refuses another
/// below 10 energy (`Reject::NotEnoughEnergy`), and takes it from the tick its regeneration reaches 10, 421 ticks on,
/// 512 units over.
#[test]
fn from_full_a_channel_runs_dry_1505_ticks_after_it_starts_and_another_needs_10_energy() {
    let t = flat(20, 10).spawn(DISCIPLE, Some(P1), point(300.0, 300.0)).start();
    let mut json = serde_json::to_value(t.sim()).unwrap();
    json["objects"][0]["energy"] = serde_json::json!(200 * ONE);
    let mut sim: Sim = serde_json::from_value(json).unwrap();
    let mut rules = Invariants::new(&sim);
    let mut step = |sim: &mut Sim, commands: Vec<PlayerCommand>| {
        let inputs = TickInputs { commands };
        sim.step(&inputs);
        rules.check(sim, &inputs).unwrap();
    };
    step(&mut sim, vec![shroud(false)]);
    let start = sim.tick();
    assert_eq!(
        energy(&sim),
        200 * ONE - 10_240 + A_TICK,
        "a tick's drain, and its regeneration"
    );
    let ended = |sim: &Sim| (sim.events().iter()).any(|e| matches!(e, SimEvent::ShroudEnded { .. }));
    while !ended(&sim) {
        assert!(sim.tick() < start + 1600, "it runs dry");
        assert_eq!(sim.clouds().list().len(), 1, "tick {}", sim.tick());
        step(&mut sim, Vec::new());
    }
    assert_eq!(sim.tick(), start + 1505, "1,505 ticks after it started");
    assert_eq!(energy(&sim), 7_680 + A_TICK, "7,680 left, and the tick's regeneration");
    // Its cloud lingers.
    let lingering = sim.clouds().list()[0].members[0].until;
    assert_eq!(lingering, Some(sim.tick() + LINGER), "its cloud lingers");
    let mut accepted = None;
    while accepted.is_none() {
        let ready = energy(&sim) >= 10 * ONE;
        let expected = if ready { Ok(()) } else { Err(Reject::NotEnoughEnergy) };
        assert_eq!(sim.validate(&shroud(false)), expected, "{} units", energy(&sim));
        if ready {
            accepted = Some(sim.tick());
        } else {
            step(&mut sim, Vec::new());
        }
    }
    assert_eq!(
        (accepted, energy(&sim)),
        (Some(start + 1505 + 421), 10 * ONE + 512),
        "10, and 512 units"
    );
}

/// It needs at least 10 energy to start, judged at its turn for an order queued behind another
/// (`systems/mechanics/energy_and_effects.md > Queueing`): the gate takes a Shift-queued Shroud behind one under way,
/// and the first runs dry 376 ticks on, with 4,096 units left; the queued one's turn comes then, below 10, and it is
/// dropped in that tick with its `SimEvent::OrderDropped` (`orders/shroud.rs`): no second channel, nothing paid, and
/// the Disciple idle. Then, still below 10, the gate takes a queued Shroud and refuses one without Shift.
#[test]
fn a_queued_shroud_short_of_10_energy_at_its_turn_is_dropped() {
    let mut t = flat(20, 10).spawn(DISCIPLE, Some(P1), point(300.0, 300.0)).start();
    order(&mut t, 1, P1, &[1], OrderKind::Shroud);
    t.order_at(1, P1, &[ObjectId(1)], OrderKind::Shroud, true);
    t.step();
    assert_eq!(
        t.sim()
            .object(ObjectId(1))
            .unwrap()
            .orders
            .as_ref()
            .unwrap()
            .queue
            .len(),
        1,
        "queued"
    );
    let ended = |t: &TestSim| {
        (t.events().iter())
            .find(|(_, e)| matches!(e, SimEvent::ShroudEnded { .. }))
            .map(|e| e.0)
    };
    step_until(&mut t, 800, "the first runs dry", |t| ended(t).is_some());
    assert_eq!(ended(&t), Some(377), "376 ticks paid, from tick 1");
    let started: Vec<Tick> = (t.events().iter())
        .filter(|(_, e)| matches!(e, SimEvent::ShroudStarted { .. }))
        .map(|e| e.0)
        .collect();
    assert_eq!(started, [1], "the queued one never channels");
    let dropped: Vec<Tick> = (t.events().iter())
        .filter(|(_, e)| {
            *e == SimEvent::OrderDropped {
                unit: ObjectId(1),
                order: OrderKind::Shroud,
            }
        })
        .map(|e| e.0)
        .collect();
    assert_eq!(dropped, [377], "dropped at its turn");
    let orders = t.sim().object(ObjectId(1)).unwrap().orders.clone().unwrap();
    assert!(orders.is_idle(), "{orders:?}");
    assert_eq!(energy(t.sim()), 4_096 + A_TICK);
    assert_eq!(t.sim().validate(&shroud(true)), Ok(()), "queued: judged at its turn");
    assert_eq!(t.sim().validate(&shroud(false)), Err(Reject::NotEnoughEnergy));
    // The first's cloud lingers, the queued one's none.
    let members: Vec<_> = (t.sim().clouds().list().iter())
        .flat_map(|c| c.members.clone())
        .collect();
    assert_eq!(members.len(), 1, "{members:?}");
    assert_eq!((members[0].since, members[0].until), (1, Some(377 + LINGER)));
}

/// Shift-queued behind a Move, with a Move back queued behind it: the Disciple walks to the point and starts its
/// channel there at its turn, its energy judged then; the channel runs dry, standing, and the Move back starts in that
/// tick. A save with the three queued loads as the same game, which goes on alike.
#[test]
fn a_shroud_queued_behind_a_move_starts_on_arrival_and_the_next_step_waits_for_its_end() {
    let (from, to) = (Vec2::new(300.0, 300.0), Vec2::new(300.0, 500.0));
    let mut t = flat(20, 10).spawn(DISCIPLE, Some(P1), point(from.x, from.y)).start();
    order(&mut t, 1, P1, &[1], OrderKind::Move(Target::Point(to)));
    t.order_at(2, P1, &[ObjectId(1)], OrderKind::Shroud, true);
    t.order_at(3, P1, &[ObjectId(1)], OrderKind::Move(Target::Point(from)), true);
    t.run_until(3);
    let orders = t.sim().object(ObjectId(1)).unwrap().orders.clone().unwrap();
    assert_eq!(orders.queue.len(), 2, "both queued: {orders:?}");
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(t.sim()).unwrap()).unwrap();
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    let started = |t: &TestSim| {
        (t.events().iter()).find_map(|(tick, e)| match *e {
            SimEvent::ShroudStarted { at, .. } => Some((*tick, at)),
            _ => None,
        })
    };
    let ended = |t: &TestSim| {
        (t.events().iter())
            .find(|(_, e)| matches!(e, SimEvent::ShroudEnded { .. }))
            .map(|e| e.0)
    };
    while started(&t).is_none() {
        assert!(t.sim().tick() < 800, "it channels");
        t.step();
        loaded.step(t.replay().inputs.last().unwrap());
    }
    let (start, at) = started(&t).unwrap();
    assert!(at.distance(to) < 8.0, "at the Move's end: {at}");
    while ended(&t).is_none() {
        assert!(t.sim().tick() < start + 800, "it runs dry");
        assert!(t.pos(1).distance(to) < 8.0, "standing while it channels");
        t.step();
        loaded.step(t.replay().inputs.last().unwrap());
    }
    let end = t.sim().tick();
    while t.pos(1).distance(from) >= 1.0 {
        assert!(t.sim().tick() < end + 800, "then it walks back");
        t.step();
        loaded.step(t.replay().inputs.last().unwrap());
    }
    assert_eq!(
        loaded.state_hash(),
        t.sim().state_hash(),
        "the loaded game went on alike"
    );
}

/// A Disciple channelling Shroud, Shift+Move: it keeps channelling until out of energy, then moves. A plain right-click
/// ends the channel at once (`systems/controls/commands.md > Unit Command`: a Shift-queued command is appended to the
/// queue and never replaces the current one). From its 50 the Disciple channels from tick 1; a Move Shift-queued in
/// tick 40 waits behind the channel, which runs dry in tick 377 as it does without one (the test above), the Disciple
/// standing where it was; then the Move starts and takes it to its point. The same game with the Move given without
/// Shift ends the channel in its tick, 40, and the Disciple walks off at once.
#[test]
fn a_shift_queued_move_waits_behind_the_channel_and_a_plain_one_ends_it_at_once() {
    let (from, to) = (Vec2::new(300.0, 300.0), Vec2::new(300.0, 500.0));
    let game = |queue: bool| {
        let mut t = flat(20, 10).spawn(DISCIPLE, Some(P1), point(from.x, from.y)).start();
        order(&mut t, 1, P1, &[1], OrderKind::Shroud);
        t.order_at(40, P1, &[ObjectId(1)], OrderKind::Move(Target::Point(to)), queue);
        t
    };
    let ended = |t: &TestSim| {
        (t.events().iter())
            .find(|(_, e)| matches!(e, SimEvent::ShroudEnded { .. }))
            .map(|e| e.0)
    };

    let mut t = game(true);
    t.run_until(40);
    let orders = t.sim().object(ObjectId(1)).unwrap().orders.clone().unwrap();
    assert_eq!(orders.queue.len(), 1, "queued behind the channel: {orders:?}");
    t.run_until(376);
    assert_eq!((ended(&t), clouds(&t)), (None, vec![vec![1]]), "it channels on");
    assert_eq!(t.pos(1), from, "standing");
    step_until(&mut t, 20, "it runs dry", |t| ended(t).is_some());
    assert_eq!(ended(&t), Some(377), "out of energy, as without the Move");
    step_until(&mut t, 400, "then it moves there", |t| t.pos(1).distance(to) < 1.0);

    let mut t = game(false);
    t.run_until(40);
    assert_eq!(
        (ended(&t), clouds(&t)),
        (Some(40), vec![vec![1]]),
        "the Move ended it at once, its cloud lingering"
    );
    t.run_until(60);
    assert!(t.pos(1).y > from.y + 20.0, "walking off: {}", t.pos(1));
}
