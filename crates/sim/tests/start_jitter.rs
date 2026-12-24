//! The infantry's start jitter (`systems/units.md > StrideMovement > Rules`, Start jitter): the wait of 0, 1 or 2 ticks
//! a unit draws when it sets off on an order after a command. Twelve Peacekeepers ordered together set off over three
//! ticks, a computer player's as a person's, and on an order queued behind a Stop; a queued order waits only after a
//! command since the unit last set off; walkers redirected walk on for their wait; the movement no command starts, a
//! vehicle's, a Stop and a Hold never wait; a save mid-wait and a replay play on as the game they came from.

use sc_sim::jitter::draw;
use sc_sim::testing::{ScenarioBuilder, TestSim, at_reach};
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, ProductionCommand,
    Replay, Sim, SimConfig, SpawnAt, TICKS_PER_SECOND, Target, Tick, TilePos, Vec2,
};
use serde_json::Value;

use crate::unit_moves::{OPEN, P1, PK, move_to, v};

/// A computer player's seat: the sim takes its commands as a person's.
const P2: PlayerId = PlayerId(2);
/// The scenario's seed, which the waits are drawn from while the option is on (`Sim::jitter_seed`).
const SEED: u64 = 7;
/// The tick of the order.
const ORDER: Tick = 3;
/// The column's units: the first twelve objects.
const UNITS: u32 = 12;

fn units() -> Vec<ObjectId> {
    (1..=UNITS).map(ObjectId).collect()
}

/// Each unit's tick of setting off on an order it sets off on in `tick`, after a command: that tick plus its wait.
fn drawn(tick: Tick, ids: &[ObjectId]) -> Vec<Tick> {
    ids.iter().map(|&id| tick + draw(SEED, tick, id)).collect()
}

/// A game on the open map from the seed [`SEED`], with the start jitter on or off.
fn game(jitter: bool) -> TestSim {
    let config = SimConfig {
        start_jitter: jitter,
        ..SimConfig::DEBUG
    };
    TestSim::with_config(ScenarioBuilder::new(OPEN).seed(SEED).build(), config)
}

/// The line of the column's unit `id`, 48 su below the one before it.
fn row(id: ObjectId) -> f32 {
    120.0 + 48.0 * (id.0 - 1) as f32
}

/// Twelve Peacekeepers of `owner` standing in a column at x = 200 su, 48 su apart (round, 27 su across: 21 su between
/// them).
fn standing(owner: PlayerId, jitter: bool) -> TestSim {
    let mut t = game(jitter);
    for id in units() {
        t.spawn_unit_at(1, PK, owner, v(200.0, row(id)));
    }
    t
}

/// The column, ordered together in tick [`ORDER`] to a point 600 su east of its middle.
fn column(jitter: bool) -> TestSim {
    let mut t = standing(P1, jitter);
    t.order_at(ORDER, P1, &units(), move_to(v(800.0, 384.0)), false);
    t
}

/// The column, each unit told in tick [`ORDER`] (its own command) to walk east along its own line.
fn walking(jitter: bool) -> TestSim {
    let mut t = standing(P1, jitter);
    for id in units() {
        t.order_at(ORDER, P1, &[id], move_to(v(1000.0, row(id))), false);
    }
    t
}

/// A unit's position and facing: what its step changes when it walks or turns.
fn place(sim: &Sim, id: ObjectId) -> (Vec2, f32) {
    let o = sim.object(id).expect("exists");
    (o.pos, o.facing)
}

/// For each of `ids`, the first tick from `from` on whose step changed its place (`moved`) or left it as it was (not
/// `moved`), within 8 ticks.
fn first_ticks(t: &mut TestSim, ids: &[ObjectId], from: Tick, moved: bool) -> Vec<Tick> {
    t.run_until(from - 1);
    let mut before: Vec<_> = ids.iter().map(|&id| place(t.sim(), id)).collect();
    let mut first: Vec<Option<Tick>> = vec![None; ids.len()];
    for _ in 0..8 {
        t.step();
        let tick = t.sim().tick();
        for ((&id, before), first) in ids.iter().zip(&mut before).zip(&mut first) {
            let now = place(t.sim(), id);
            if first.is_none() && (now != *before) == moved {
                *first = Some(tick);
            }
            *before = now;
        }
    }
    let what = if moved { "move" } else { "stop" };
    let firsts = first.iter().zip(ids);
    firsts
        .map(|(first, id)| first.unwrap_or_else(|| panic!("{id:?} didn't {what} in the 8 ticks from tick {from}")))
        .collect()
}

/// Each of `ids`' first tick of movement from `from` on.
fn set_offs_from(t: &mut TestSim, ids: &[ObjectId], from: Tick) -> Vec<Tick> {
    first_ticks(t, ids, from, true)
}

/// Each of the column's units' first tick of movement from [`ORDER`] on.
fn set_offs(t: &mut TestSim) -> Vec<Tick> {
    set_offs_from(t, &units(), ORDER)
}

/// A wait depends on the seed, the unit and the tick alone, and is 0, 1 or 2 ticks: among twelve units setting off in
/// one tick, each of them.
#[test]
fn a_wait_is_drawn_from_the_seed_the_unit_and_the_tick() {
    let waits: Vec<Tick> = units().into_iter().map(|id| draw(SEED, ORDER, id)).collect();
    let again: Vec<Tick> = units().into_iter().map(|id| draw(SEED, ORDER, id)).collect();
    assert_eq!(waits, again, "the same seed, unit and tick give the same wait");
    assert!(waits.iter().all(|&wait| wait <= 2), "{waits:?}");
    for wait in 0..=2 {
        assert!(waits.contains(&wait), "no unit waits {wait} ticks: {waits:?}");
    }
}

/// Without the option every unit sets off in the order's tick. With it each sets off in the tick its wait gives, the
/// order's tick and the two after it among them, standing still until then, and the game's own random draws are as
/// without it: the waits come from a stream of their own.
#[test]
fn twelve_peacekeepers_ordered_together_set_off_over_three_ticks() {
    let mut off = column(false);
    assert_eq!(set_offs(&mut off), vec![ORDER; UNITS as usize]);

    let mut on = column(true);
    let firsts = set_offs(&mut on);
    assert_eq!(
        firsts,
        drawn(ORDER, &units()),
        "each unit's first tick of movement, against its wait"
    );
    for tick in ORDER..=ORDER + 2 {
        assert!(firsts.contains(&tick), "no unit sets off in tick {tick}: {firsts:?}");
    }

    let rng = |t: &TestSim| serde_json::to_value(t.sim()).expect("a state serializes")["rng"].clone();
    assert!(rng(&on).is_object(), "the game's random state is saved");
    assert_eq!(rng(&on), rng(&off), "the jitter leaves the game's random draws alone");
}

/// A computer player orders its units through the same commands as a person (`Command::Order` from its seat): its
/// column, ordered together, sets off over the three ticks too, each unit in the tick its wait gives.
#[test]
fn a_computer_players_group_sets_off_staggered() {
    let mut t = standing(P2, true);
    t.order_at(ORDER, P2, &units(), move_to(v(800.0, 384.0)), false);
    assert_eq!(set_offs(&mut t), drawn(ORDER, &units()));
}

/// The column told Stop and, in the same tick, Shift-Move: standing, each unit completes its Stop at once, reaches the
/// queued Move and sets off on it in the tick its wait gives (without the option, all of them in the order's tick).
/// A Stop completes once the unit has stopped, so the queued Move starts (a Hold's case is
/// `a_move_queued_behind_a_hold_never_starts`).
#[test]
fn stop_then_shift_move_sets_each_unit_off_after_its_wait() {
    let ordered = |jitter: bool| {
        let mut t = standing(P1, jitter);
        t.order_at(ORDER, P1, &units(), OrderKind::Stop, false);
        t.order_at(ORDER, P1, &units(), move_to(v(800.0, 384.0)), true);
        t
    };
    assert_eq!(set_offs(&mut ordered(false)), vec![ORDER; UNITS as usize]);
    assert_eq!(set_offs(&mut ordered(true)), drawn(ORDER, &units()));
}

/// A unit's current order's kind, and the kinds queued behind it.
fn orders_of(t: &TestSim, id: ObjectId) -> (Option<OrderKind>, Vec<OrderKind>) {
    let orders = t.sim().object(id).and_then(|o| o.orders.as_ref()).expect("has orders");
    let current = orders.current.as_ref().map(|active| active.order.kind);
    (current, orders.queue.iter().map(|order| order.kind).collect())
}

/// The column told Hold and, in the same tick, Shift-Move: a Hold never completes
/// (`systems/controls/command_behaviors.md > HoldingPosition`), so the Move queued behind it never starts: for 10 s no
/// unit moves, each still on Hold with the Move queued (`systems/controls/commands.md > HoldPosition`).
#[test]
fn a_move_queued_behind_a_hold_never_starts() {
    let mut t = standing(P1, true);
    t.order_at(ORDER, P1, &units(), OrderKind::Hold, false);
    t.order_at(ORDER, P1, &units(), move_to(v(800.0, 384.0)), true);
    t.run_until(ORDER);
    let start: Vec<_> = units().iter().map(|&id| place(t.sim(), id)).collect();
    for _ in 0..10 * TICKS_PER_SECOND {
        t.step();
        for (&id, start) in units().iter().zip(&start) {
            assert_eq!(place(t.sim(), id), *start, "{id:?} moved by tick {}", t.sim().tick());
        }
    }
    for id in units() {
        let (current, queue) = orders_of(&t, id);
        assert_eq!(current, Some(OrderKind::Hold), "{id:?} is on Hold");
        assert_eq!(queue.len(), 1, "{id:?} keeps the Move queued: {queue:?}");
        assert!(matches!(queue[0], OrderKind::Move(_)), "{:?}", queue[0]);
    }
}

/// Each unit told to walk east along its own line to x = 1000 su and, Shift-queued in the same tick, Hold: it walks
/// there, then holds where it stands for good. The walk takes at most the distance over the stride's mean speed (72 su
/// per 16-tick cycle, a Peacekeeper's MaxSpeed of 4.5 su a tick), a whole cycle for where in it the unit starts, and
/// the 2 ticks of the longest wait.
#[test]
fn a_hold_queued_behind_a_move_holds_the_unit_where_it_arrives() {
    const GOAL_X: f32 = 1000.0;
    const HOLD_FOR: u32 = 300;
    let mut t = standing(P1, true);
    for id in units() {
        t.order_at(ORDER, P1, &[id], move_to(v(GOAL_X, row(id))), false);
        t.order_at(ORDER, P1, &[id], OrderKind::Hold, true);
    }
    let walk = ((GOAL_X - 200.0) / 4.5).ceil() as Tick + 16 + 2;
    // The Move completes in the order phase after the tick of arrival.
    t.run_until(ORDER + walk + 1);
    for id in units() {
        let (current, queue) = orders_of(&t, id);
        assert_eq!(
            current,
            Some(OrderKind::Hold),
            "{id:?} holds by tick {}",
            t.sim().tick()
        );
        assert!(queue.is_empty(), "{id:?}: {queue:?}");
        let (at, _) = place(t.sim(), id);
        assert!(
            at.distance(v(GOAL_X, row(id))) < 1.0,
            "{id:?} holds at its destination: {at}"
        );
    }
    let held: Vec<_> = units().iter().map(|&id| place(t.sim(), id)).collect();
    t.run(HOLD_FOR);
    for (&id, held) in units().iter().zip(&held) {
        assert_eq!(place(t.sim(), id), *held, "{id:?} stayed");
        assert_eq!(orders_of(&t, id).0, Some(OrderKind::Hold));
    }
}

/// The column, each unit told in tick [`ORDER`] (its own command) to walk to x = 300 su on its own line, and in tick
/// `queued`, Shift-queued, on to x = 500 su.
fn queued(queued: Tick) -> TestSim {
    let mut t = standing(P1, true);
    for id in units() {
        t.order_at(ORDER, P1, &[id], move_to(v(300.0, row(id))), false);
        t.order_at(queued, P1, &[id], move_to(v(500.0, row(id))), true);
    }
    t
}

/// For each of the column's units of [`queued`]: the tick it reaches its queued Move (the order becomes its current
/// one) and the tick it sets off on it (the first from then on whose step changes its place), within 200 ticks. The
/// units spawn in tick 1: the places are read from then on.
fn reaching(t: &mut TestSim) -> Vec<(Tick, Tick)> {
    let ids = units();
    t.run_until(1);
    let mut before: Vec<_> = ids.iter().map(|&id| place(t.sim(), id)).collect();
    let mut found: Vec<(Option<Tick>, Option<Tick>)> = vec![(None, None); ids.len()];
    while found.iter().any(|(_, set_off)| set_off.is_none()) {
        assert!(
            t.sim().tick() < 200,
            "a unit didn't set off on its queued Move by tick 200: {found:?}"
        );
        t.step();
        let tick = t.sim().tick();
        for ((&id, before), (reached, set_off)) in ids.iter().zip(&mut before).zip(&mut found) {
            let o = t.sim().object(id).expect("exists");
            let current = o.orders.as_ref().and_then(|orders| orders.current.as_ref());
            if reached.is_none()
                && let Some(active) = current.filter(|active| active.order.kind == move_to(v(500.0, row(id))))
            {
                *reached = Some(active.since);
            }
            let now = place(t.sim(), id);
            if reached.is_some() && set_off.is_none() && now != *before {
                *set_off = Some(tick);
            }
            *before = now;
        }
    }
    let both =
        |(reached, set_off): (Option<Tick>, Option<Tick>)| (reached.expect("reached"), set_off.expect("set off"));
    found.into_iter().map(both).collect()
}

/// A Move, then a Shift-Move given while the units walk (in tick 10): the Shift-Move's command marks each unit again,
/// so when it reaches the queued Move, standing at the end of the first, it waits the draw of that tick before setting
/// off. Both given in tick [`ORDER`]: each unit set off on the first Move after both commands, so it reaches the queued
/// one with no command since, and sets off on it at once.
#[test]
fn a_queued_move_waits_only_after_a_command_since_the_last_set_off() {
    let late = reaching(&mut queued(10));
    let waits: Vec<Tick> = late
        .iter()
        .zip(units())
        .map(|(&(reached, _), id)| draw(SEED, reached, id))
        .collect();
    assert!(waits.iter().any(|&wait| wait > 0), "{waits:?}");
    for ((&(reached, set_off), wait), id) in late.iter().zip(&waits).zip(units()) {
        assert_eq!(
            set_off,
            reached + wait,
            "{id:?} reaches its queued Move in tick {reached}"
        );
    }

    for ((reached, set_off), id) in reaching(&mut queued(ORDER)).into_iter().zip(units()) {
        assert_eq!(set_off, reached, "{id:?} reaches its queued Move in tick {reached}");
    }
}

/// The tick the walkers are redirected in, all of them on their way.
const REDIRECT: Tick = 12;
/// A thirteenth Peacekeeper, standing below the column.
const STANDER: ObjectId = ObjectId(13);

/// The column walking east and the stander; with `redirect`, the column redirected in tick [`REDIRECT`] a little to the
/// south (each unit its own command) and the stander ordered east in that tick.
fn redirected(redirect: bool) -> TestSim {
    let mut t = walking(true);
    t.spawn_unit_at(1, PK, P1, v(200.0, 720.0));
    if redirect {
        for id in units() {
            t.order_at(REDIRECT, P1, &[id], move_to(v(800.0, row(id) + 60.0)), false);
        }
        t.order_at(REDIRECT, P1, &[STANDER], move_to(v(800.0, 720.0)), false);
    }
    t
}

/// Twelve walking Peacekeepers redirected: none stops. For its wait each walks on along its old path, exactly as it
/// would have without the new order (on its old line), then turns onto the new path, a curve. The standing one stands
/// for its wait, then sets off.
#[test]
fn walkers_redirected_walk_on_for_their_wait() {
    let mut on = redirected(true);
    let mut kept = redirected(false);
    on.run_until(REDIRECT - 1);
    kept.run_until(REDIRECT - 1);
    let all: Vec<ObjectId> = units().into_iter().chain([STANDER]).collect();
    let places = |t: &TestSim| -> Vec<(Vec2, f32)> { all.iter().map(|&id| place(t.sim(), id)).collect() };
    // Each unit's place after ticks REDIRECT - 1 to REDIRECT + 3, redirected and not.
    let (mut new, mut old) = (vec![places(&on)], vec![places(&kept)]);
    for _ in 0..4 {
        on.step();
        kept.step();
        new.push(places(&on));
        old.push(places(&kept));
    }
    let waits: Vec<usize> = all.iter().map(|&id| draw(SEED, REDIRECT, id) as usize).collect();
    let walkers = UNITS as usize;
    for wait in 0..=2 {
        assert!(
            waits[..walkers].contains(&wait),
            "no walker waits {wait} ticks: {waits:?}"
        );
    }
    for (i, (&id, &wait)) in all.iter().zip(&waits).enumerate().take(walkers) {
        for k in 1..=wait {
            let tick = REDIRECT - 1 + k as Tick;
            assert_eq!(new[k][i], old[k][i], "{id:?} walks its old path in tick {tick}");
            assert_eq!(new[k][i].0.y, row(id), "{id:?} on its old line in tick {tick}");
            assert_ne!(new[k][i].0, new[k - 1][i].0, "{id:?} doesn't stop in tick {tick}");
        }
        assert_ne!(
            new[wait + 1][i],
            old[wait + 1][i],
            "{id:?} turns onto its new path after its wait of {wait}"
        );
    }
    let (stander, wait) = (walkers, waits[walkers]);
    let stood = new[1..=wait].iter().all(|places| places[stander] == new[0][stander]);
    assert!(stood, "the standing unit stands for its wait of {wait}");
    assert_ne!(new[wait + 1][stander], new[0][stander], "then sets off");
}

/// A chase of a target the unit acquired is movement it starts by itself: a Peacekeeper marked by a command (a Stop,
/// which leaves the mark) that acquires an enemy in its acquisition reach, out of range, chases it in the same tick
/// with the option on as off, and keeps its mark.
#[test]
fn a_chase_of_an_acquired_target_doesnt_wait() {
    let origin = v(300.0, 384.0);
    let chasing = |jitter: bool| {
        let mut t = game(jitter);
        t.spawn_unit_at(1, PK, P1, origin);
        t.order_at(2, P1, &[ObjectId(1)], OrderKind::Stop, false);
        // Its edge 18 su inside the reach, its centre a round Peacekeeper's radius beyond it.
        let radius = sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0;
        t.spawn_unit_at(4, PK, P2, at_reach(PK, origin, Vec2::X, 18.0) + v(radius, 0.0));
        t
    };
    let (mut off, mut on) = (chasing(false), chasing(true));
    on.run_until(3);
    assert!(on.mover(1).jitter.marked, "the Stop leaves its mark");
    let chaser = [ObjectId(1)];
    assert_eq!(set_offs_from(&mut on, &chaser, 4), set_offs_from(&mut off, &chaser, 4));
    assert!(on.mover(1).jitter.marked, "a chase is no set-off on an order");
}

/// A Barracks' Peacekeeper walks to its rally point in the same ticks with the option on as off: the way to a rally
/// point is movement the game gives the unit.
#[test]
fn a_produced_unit_goes_to_its_rally_point_without_waiting() {
    let walk = |jitter: bool| -> Vec<(Vec2, f32)> {
        let scenario = ScenarioBuilder::new(&vec![".".repeat(30); 16].join("\n"))
            .seed(SEED)
            .spawn(
                ObjectKind::DeploymentCenter,
                Some(P1),
                SpawnAt::Tile(TilePos::new(1, 1)),
            )
            .spawn(ObjectKind::Barracks, Some(P1), SpawnAt::Tile(TilePos::new(8, 4)))
            .build();
        let config = SimConfig {
            start_jitter: jitter,
            ..SimConfig::DEBUG
        };
        let mut t = TestSim::with_config(scenario, config);
        let resources = DebugCommand::SetResources {
            player: P1,
            crystals: 10_000,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        };
        t.debug_at(1, resources);
        let barracks = || vec![ObjectId(2)];
        let rally = ProductionCommand::SetRally(Target::Point(v(1200.0, 700.0)));
        t.at(
            1,
            P1,
            Command::Production {
                objects: barracks(),
                command: rally,
            },
        );
        t.at(
            1,
            P1,
            Command::Production {
                objects: barracks(),
                command: ProductionCommand::Train(PK),
            },
        );
        let unit = (0..400)
            .find_map(|_| {
                t.step();
                t.sim().objects().find(|o| o.kind == PK).map(|o| o.id)
            })
            .expect("a Peacekeeper made within 400 ticks");
        (0..8).map(|_| place(t.step().sim(), unit)).collect()
    };
    let off = walk(false);
    assert_ne!(off[0], off[7], "it walks");
    assert_eq!(walk(true), off);
}

/// A vehicle never waits: six Assault Bikes (TurnRateMovement), each ordered east in tick [`ORDER`] though the draws
/// for their ids in that tick aren't all 0, set off in the same ticks with the option on as off, unmarked.
#[test]
fn a_vehicle_doesnt_wait() {
    let bikes: Vec<ObjectId> = (1..=6).map(ObjectId).collect();
    let ordered = |jitter: bool| {
        let mut t = game(jitter);
        for &id in &bikes {
            let y = 120.0 + 96.0 * (id.0 - 1) as f32;
            t.spawn_unit_at(1, ObjectKind::AssaultBike, P1, v(200.0, y));
            t.order_at(ORDER, P1, &[id], move_to(v(800.0, y)), false);
        }
        t
    };
    assert_ne!(drawn(ORDER, &bikes), vec![ORDER; bikes.len()]);
    let (mut off, mut on) = (ordered(false), ordered(true));
    assert_eq!(
        set_offs_from(&mut on, &bikes, ORDER),
        set_offs_from(&mut off, &bikes, ORDER)
    );
    assert!(
        bikes.iter().all(|id| !on.mover(id.0).jitter.marked),
        "a command marks no vehicle"
    );
}

/// A Stop and a Hold are no set-off: the walking column told Stop (its first six units) and Hold (the others) in tick
/// 12 stops in that tick, with the option on as off, and keeps its marks; so a later Move (in tick 20) waits, each unit
/// setting off on it in the tick its wait gives.
#[test]
fn a_stop_and_a_hold_dont_wait_and_keep_the_mark() {
    const HALT: Tick = 12;
    const LATER: Tick = 20;
    let halted = |jitter: bool| {
        let mut t = walking(jitter);
        let ids = units();
        t.order_at(HALT, P1, &ids[..6], OrderKind::Stop, false);
        t.order_at(HALT, P1, &ids[6..], OrderKind::Hold, false);
        t
    };
    let (mut off, mut on) = (halted(false), halted(true));
    assert_eq!(first_ticks(&mut off, &units(), HALT, false), vec![HALT; UNITS as usize]);
    assert_eq!(first_ticks(&mut on, &units(), HALT, false), vec![HALT; UNITS as usize]);
    for id in units() {
        let jitter = &on.mover(id.0).jitter;
        assert!(
            jitter.marked && jitter.wait.is_none(),
            "{id:?} keeps its mark, not waiting: {jitter:?}"
        );
    }
    on.order_at(LATER, P1, &units(), move_to(v(200.0, 384.0)), false);
    assert_eq!(set_offs_from(&mut on, &units(), LATER), drawn(LATER, &units()));
}

/// Removes `key` from every object in `value`; whether there was one.
fn strip(value: &mut Value, key: &str) -> bool {
    match value {
        Value::Object(map) => {
            let found = map.remove(key).is_some();
            map.values_mut().fold(found, |found, value| strip(value, key) | found)
        }
        Value::Array(items) => items.iter_mut().fold(false, |found, item| strip(item, key) | found),
        _ => false,
    }
}

/// A JSON save in the order's tick, units waiting, loaded: the original and the loaded game, stepped together, keep
/// the same hashes, and each waiting unit sets off in the loaded game in the tick its wait gives. A replay with the
/// option replays to its hash. A file without the option (as written before it existed) reads as off: the replay
/// replays to the hash of the game played without it, and a save to the state of that game.
#[test]
fn a_save_mid_wait_and_a_replay_play_on_as_the_game() {
    let mut t = column(true);
    t.run_until(ORDER);
    let waiting: Vec<bool> = units().iter().map(|&id| t.mover(id.0).jitter.wait.is_some()).collect();
    let waits: Vec<Tick> = units().into_iter().map(|id| draw(SEED, ORDER, id)).collect();
    assert_eq!(
        waiting,
        waits.iter().map(|&wait| wait > 0).collect::<Vec<_>>(),
        "the units waiting at the save"
    );
    let json = serde_json::to_string(t.sim()).expect("a state serializes");
    let mut loaded: Sim = serde_json::from_str(&json).expect("a save loads");
    assert_eq!(&loaded, t.sim());
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    let mut before: Vec<_> = units().into_iter().map(|id| place(&loaded, id)).collect();
    let mut set_off: Vec<Option<Tick>> = vec![None; UNITS as usize];
    for _ in 0..8 {
        let tick = t.sim().tick() + 1;
        t.step();
        loaded.step(&t.replay().inputs[tick as usize - 1]);
        assert_eq!(loaded.state_hash(), t.sim().state_hash(), "tick {tick}");
        for ((id, before), set_off) in units().into_iter().zip(&mut before).zip(&mut set_off) {
            let now = place(&loaded, id);
            if set_off.is_none() && now != *before {
                *set_off = Some(tick);
            }
            *before = now;
        }
    }
    for ((id, wait), set_off) in units().into_iter().zip(waits).zip(set_off) {
        if wait > 0 {
            assert_eq!(
                set_off,
                Some(ORDER + wait),
                "{id:?}, waiting {wait} ticks from tick {ORDER}"
            );
        }
    }

    let file = serde_json::to_value(t.replay()).expect("a replay serializes");
    let replay: Replay = serde_json::from_value(file.clone()).expect("a replay reads");
    assert_eq!(
        replay.run().state_hash(),
        t.sim().state_hash(),
        "a replay with the option"
    );
    let mut old = file;
    assert!(strip(&mut old, "start_jitter"), "the replay has the option");
    let replay: Replay = serde_json::from_value(old).expect("a replay without the option reads");
    let mut off = column(false);
    off.run_until(t.sim().tick());
    assert_eq!(
        replay.run().state_hash(),
        off.sim().state_hash(),
        "a replay without the option"
    );

    let mut early = column(true);
    early.run_until(ORDER - 1);
    let mut save = serde_json::to_value(early.sim()).expect("a state serializes");
    assert!(
        strip(&mut save, "start_jitter") & strip(&mut save, "jitter_seed"),
        "the save has the option"
    );
    let loaded: Sim = serde_json::from_value(save).expect("a save without the option loads");
    let mut off = column(false);
    off.run_until(ORDER - 1);
    assert!(!loaded.config().start_jitter);
    assert_eq!(&loaded, off.sim(), "a save without the option");
}

/// A Peacekeeper marked by a Stop, which doesn't set it off, then taken aboard a landed Chopper by the Chopper's Load:
/// the Enter the game gives it is a set-off, so it uses the mark, and carries none aboard
/// (`systems/units.md > StrideMovement > Rules`, Start jitter). No command can mark a unit aboard: a command to it is
/// refused, so a mark can't be left on a unit inside a carrier to be used by an eject.
#[test]
fn a_boarding_game_order_uses_the_mark_and_a_unit_aboard_takes_no_command() {
    let map = vec![".".repeat(40); 24].join("\n");
    let config = SimConfig {
        start_jitter: true,
        ..SimConfig::DEBUG
    };
    let scenario = ScenarioBuilder::new(&map)
        .seed(SEED)
        .faction(P1, Faction::Gdo)
        .spawn(ObjectKind::SupplyChopper, Some(P1), SpawnAt::Point(v(600.0, 600.0)))
        .spawn(PK, Some(P1), SpawnAt::Point(v(1800.0, 1000.0)))
        .build();
    let mut t = TestSim::with_config(scenario, config);
    let (chopper, pk) = (ObjectId(1), ObjectId(2));
    t.without_auto_targeting();
    t.order_at(2, P1, &[pk], OrderKind::Stop, false);
    t.order_at(3, P1, &[chopper], OrderKind::Load(pk), false);
    t.run_until(2);
    assert!(t.mover(pk.0).jitter.marked, "the Stop marked it");
    for _ in 0..600 {
        if t.sim().held_unit(pk).is_some() {
            break;
        }
        t.step();
    }
    let held = t.sim().held_unit(pk).expect("it boarded within 600 ticks");
    let jitter = &held.object.mover.as_ref().expect("a mover").jitter;
    assert!(jitter.is_clear(), "aboard it carries no mark: {jitter:?}");
    let stop = Command::Order {
        units: vec![pk],
        kind: OrderKind::Stop,
        queue: false,
    };
    let refused = t.sim().validate(&PlayerCommand {
        player: P1,
        command: stop,
    });
    assert!(refused.is_err(), "a command to a unit aboard is refused");
}
