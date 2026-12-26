//! The Carrier (`factions/colonists/units/carrier.md`), a Hangar carrier (`systems/mechanics/carrying.md > Hangar
//! carrier`): trained at the Star Portal with a Navigation Spire; Talons only, boarding it in the air from any
//! distance, following it while it is full or in stasis; no Unload All; thrown out alive when it is destroyed.
//!
//! Player 1 is the Colonists, player 2 the Cults. Units are spawned directly, with auto-targeting off.

use sc_sim::defs::OnUnitEffect;
use sc_sim::testing::{ScenarioBuilder, TestSim, binding_references, dangling_references, referenced_ids};
use sc_sim::{
    Ability, Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId,
    ProductionCommand, Rally, Reject, Replay, Sim, SimEvent, SpawnAt, Target, TargetView, Tick, TilePos, Vec2, carry,
    stasis,
};

use ObjectKind::{
    Barracks, BioPortal, Carrier, EgressNode, Generator, HandOfHeaven, NavigationSpire, Peacekeeper, SabreLegionnaire,
    ShieldBattery, StarPortal, SupplyChopper, Talon,
};

const P1: PlayerId = PlayerId(1);
const FOG_DELAY_TICKS: Tick = sc_sim::tuning::vision::BUILTIN.fog_delay_ticks;
const P2: PlayerId = PlayerId(2);
/// Player 1's Carrier in [`hangar`].
const CARRIER: ObjectId = ObjectId(1);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

fn field(w: usize, h: usize) -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(w); h].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Cults)
}

fn quiet(mut t: TestSim) -> TestSim {
    t.without_auto_targeting();
    t
}

fn bank(t: &mut TestSim, crystals: u32) {
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
}

fn production(portal: u32, command: ProductionCommand) -> Command {
    Command::Production {
        objects: vec![id(portal)],
        command,
    }
}

fn order(units: &[ObjectId], kind: OrderKind) -> Command {
    Command::Order {
        units: units.to_vec(),
        kind,
        queue: false,
    }
}

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

fn aboard(t: &TestSim) -> Vec<ObjectId> {
    t.sim().passengers(CARRIER).iter().map(|held| held.object.id).collect()
}

fn on_map(t: &TestSim, unit: ObjectId) -> bool {
    t.sim().object(unit).is_some()
}

/// Whether `unit` is on the map with an Enter onto the Carrier, current or queued (`carry::boarding`).
fn following(t: &TestSim, unit: ObjectId) -> bool {
    t.sim().object(unit).is_some_and(|o| carry::boarding(o, CARRIER))
}

fn is_idle(t: &TestSim, unit: ObjectId) -> bool {
    (t.sim().object(unit)).is_some_and(|o| o.orders.as_ref().is_some_and(|orders| orders.is_idle()))
}

fn distance(t: &TestSim, a: ObjectId, b: ObjectId) -> f32 {
    t.sim().object(a).unwrap().pos.distance(t.sim().object(b).unwrap().pos)
}

/// Steps until `done`, at most `ticks` ticks; panics naming `what` otherwise.
fn step_until(t: &mut TestSim, ticks: Tick, what: &str, done: impl Fn(&TestSim) -> bool) {
    let end = t.sim().tick() + ticks;
    while !done(t) {
        assert!(t.sim().tick() < end, "{what}: not by tick {end}");
        t.step();
    }
}

/// Player 1's Carrier (1) at (1200, 640) and `talons` Talons (2, 3, ...) from (560, 240), 160 su apart going
/// south: started with auto-targeting off, two ticks run.
fn hangar(talons: u32) -> TestSim {
    let mut b = field(60, 30).spawn(Carrier, Some(P1), point(1200.0, 640.0));
    for k in 0..talons {
        b = b.spawn(Talon, Some(P1), point(560.0, 240.0 + 160.0 * k as f32));
    }
    let mut t = quiet(b.start());
    t.step().step();
    t
}

fn talons(n: u32) -> Vec<ObjectId> {
    (2..2 + n).map(id).collect()
}

/// Player 1's Carrier (1) at (1200, 640) with `n` Talons (2, 3, ...) aboard, longest aboard first, and what `extra`
/// spawns after them (ids from 2 + `n`): auto-targeting off, run until all `n` have boarded.
fn loaded(n: u32, extra: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    let mut b = field(60, 30).spawn(Carrier, Some(P1), point(1200.0, 640.0));
    for k in 0..n {
        b = b.spawn(Talon, Some(P1), point(1100.0 + 40.0 * k as f32, 500.0));
    }
    let mut t = quiet(extra(b).start());
    t.step();
    for (k, &talon) in talons(n).iter().enumerate() {
        t.at(4 + 8 * k as Tick, P1, order(&[talon], OrderKind::Enter(CARRIER)));
    }
    step_until(&mut t, 600, "all board", |t| aboard(t).len() == n as usize);
    assert_eq!(aboard(&t), talons(n), "longest aboard first");
    t
}

/// [`loaded`] with player 2's Prayer Mobile at (1450, 640), which player 1 sees (one that outlasts a stream's
/// Attacks), its id returned.
fn facing_an_enemy(n: u32) -> (TestSim, ObjectId) {
    let t = loaded(n, |b| b.spawn(HandOfHeaven, Some(P2), point(1450.0, 640.0)));
    let enemy = id(2 + n);
    assert!(t.sim().is_visible(P1, t.sim().object(enemy).unwrap()));
    (t, enemy)
}

fn launch(carriers: &[ObjectId], target: Target) -> Command {
    order(carriers, OrderKind::LaunchTalons(target))
}

fn current(t: &TestSim, unit: ObjectId) -> Option<OrderKind> {
    let o = t.sim().object(unit)?;
    o.orders.as_ref()?.current.as_ref().map(|active| active.order.kind)
}

/// `unit`'s first order: its current one, else the first queued (an order given takes over in the next tick).
fn first_order(t: &TestSim, unit: ObjectId) -> Option<OrderKind> {
    let o = t.sim().object(unit)?;
    current(t, unit).or_else(|| o.orders.as_ref()?.queue.front().map(|order| order.kind))
}

type Launch = (Tick, ObjectId, ObjectId, Option<OrderKind>);

/// Gives `command` in the next tick, then [`step_launches`].
fn run_launches(t: &mut TestSim, command: Command, ticks: Tick) -> Vec<Launch> {
    let at = t.sim().tick() + 1;
    t.at(at, P1, command);
    step_launches(t, ticks)
}

/// Steps `ticks` ticks: each launch then, in order (the tick whose step launched it, the Talon, its carrier, the
/// Talon's first order at the end of that step).
fn step_launches(t: &mut TestSim, ticks: Tick) -> Vec<Launch> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        let seen = t.events().len();
        t.step();
        let new: Vec<(Tick, ObjectId, ObjectId)> = (t.events()[seen..].iter())
            .filter_map(|&(at, ref e)| match *e {
                SimEvent::TalonLaunched { unit, carrier } => Some((at, unit, carrier)),
                _ => None,
            })
            .collect();
        out.extend(
            new.into_iter()
                .map(|(at, unit, carrier)| (at, unit, carrier, first_order(t, unit))),
        );
    }
    out
}

fn ticks_of(launches: &[Launch]) -> Vec<Tick> {
    launches.iter().map(|l| l.0).collect()
}

fn units_of(launches: &[Launch]) -> Vec<ObjectId> {
    launches.iter().map(|l| l.1).collect()
}

/// Whether `carrier` has no current order.
fn launch_over(t: &TestSim, carrier: ObjectId) -> bool {
    current(t, carrier).is_none()
}

/// W at a Star Portal trains a Carrier for 400 Space Crystals in 960 frames, only while a Navigation Spire stands.
#[test]
fn the_star_portal_trains_a_carrier_only_with_a_navigation_spire() {
    let start = |spire: bool| {
        let mut b = field(50, 24)
            .spawn(StarPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
            .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)))
            .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 6)));
        if spire {
            b = b.spawn(NavigationSpire, Some(P1), SpawnAt::Tile(TilePos::new(30, 6)));
        }
        let mut t = quiet(b.start());
        bank(&mut t, 1000);
        t.step().step();
        t
    };
    let t = start(false);
    assert_eq!(
        validate(&t, production(1, ProductionCommand::Train(Carrier))),
        Err(Reject::Requires(NavigationSpire))
    );
    let mut t = start(true);
    let at = t.sim().tick() + 1;
    t.at(at, P1, production(1, ProductionCommand::Train(Carrier)));
    t.step().step();
    assert_eq!(t.sim().player(P1).unwrap().crystals, 1000 - 400);
    let carriers = |t: &TestSim| t.sim().objects().filter(|o| o.kind == Carrier).count();
    t.run_until(at + 1900);
    assert_eq!(carriers(&t), 0, "not yet");
    t.run_until(at + 1920 + 40);
    assert_eq!(carriers(&t), 1, "trained");
}

/// The Talon is the only unit that boards it: not another glider (the Cults' Sparrow), nor a hovercraft (the
/// Observer), nor a ground unit.
#[test]
fn only_the_talon_boards_it() {
    let hold = carry::def_of_kind(Carrier).expect("a carrier");
    let takers: Vec<ObjectKind> = (ObjectKind::ALL.iter().copied())
        .filter(|&kind| carry::takes(hold, kind))
        .collect();
    assert_eq!(takers, [Talon]);
    for kind in [ObjectKind::Sparrow, ObjectKind::Observer, ObjectKind::RifleLegionnaire] {
        assert!(!carry::takes(hold, kind), "{kind:?}");
    }
}

/// Talons sent onto it from far off fly after it as it moves away and board it on reaching it, in the air.
#[test]
fn talons_ordered_to_enter_fly_after_it_and_board_it_in_the_air() {
    let mut t = hangar(3);
    let talons = talons(3);
    let at = t.sim().tick() + 1;
    t.at(
        at,
        P1,
        order(&[CARRIER], OrderKind::Move(Target::Point(Vec2::new(3200.0, 900.0)))),
    );
    t.at(at, P1, order(&talons, OrderKind::Enter(CARRIER)));
    t.step().step();
    let from = t.sim().object(CARRIER).unwrap().pos;
    step_until(&mut t, 600, "all three board", |t| aboard(t).len() == 3);
    let moved = t.sim().object(CARRIER).unwrap().pos.distance(from);
    assert!(moved > 200.0, "it moved while they came: {moved}");
    let boarded = (t.events().iter())
        .filter(|(_, e)| matches!(*e, SimEvent::Boarded { carrier, .. } if carrier == CARRIER))
        .count();
    assert_eq!(boarded, 3);
    assert!(talons.iter().all(|&unit| !on_map(&t, unit)));
}

/// A seventh Talon sent onto a full Carrier keeps its Enter and follows it, circling. (Its boarding once a place is
/// free needs a passenger out, by Launch Talons; stasis's test covers boarding by a Talon that waited.)
#[test]
fn a_talon_at_the_full_carrier_keeps_its_enter_and_follows_it() {
    let mut t = hangar(7);
    let talons = talons(7);
    let at = t.sim().tick() + 1;
    t.at(at, P1, order(&talons[..6], OrderKind::Enter(CARRIER)));
    step_until(&mut t, 600, "six board", |t| aboard(t).len() == 6);
    let seventh = talons[6];
    let at = t.sim().tick() + 1;
    t.at(at, P1, order(&[seventh], OrderKind::Enter(CARRIER)));
    t.run(300);
    assert!(following(&t, seventh), "still its Enter");
    assert!(
        distance(&t, seventh, CARRIER) < 400.0,
        "circling it: {}",
        distance(&t, seventh, CARRIER)
    );
    assert_eq!(aboard(&t).len(), 6);
    assert!(!(t.events().iter()).any(|(_, e)| matches!(*e, SimEvent::EnterFailed { unit, .. } if unit == seventh)));
    let at = t.sim().tick() + 1;
    t.at(at, P1, launch(&[CARRIER], Target::Point(Vec2::new(2400.0, 640.0))));
    step_until(&mut t, 400, "it boards a freed place", |t| aboard(t) == [seventh]);
}

/// No Unload All on it: Launch is its only way out.
#[test]
fn unload_all_is_refused() {
    let mut t = hangar(1);
    let at = t.sim().tick() + 1;
    t.at(at, P1, order(&talons(1), OrderKind::Enter(CARRIER)));
    step_until(&mut t, 800, "it boards", |t| aboard(t).len() == 1);
    assert_eq!(
        validate(&t, order(&[CARRIER], OrderKind::UnloadAll)),
        Err(Reject::LacksAbility)
    );
}

/// A Talon that reaches it in stasis follows it and waits; it boards once the stasis has ended.
#[test]
fn a_talon_waits_out_its_stasis_then_boards() {
    let mut t = quiet(
        field(60, 30)
            .spawn(Carrier, Some(P1), point(1200.0, 640.0))
            .spawn(Talon, Some(P1), point(800.0, 640.0))
            .spawn(ShieldBattery, Some(P1), point(1000.0, 900.0))
            .start(),
    );
    let battery = id(3);
    t.grant_at(1, P1, sc_sim::Tech::StasisShield);
    // 100 energy, from 50 at three quarters a second; its cabin turns to the Carrier before the cast goes off.
    t.run_until(2188);
    let cast = Command::Ability {
        units: vec![battery],
        ability: Ability::CastOn {
            spell: OnUnitEffect::Stasis,
            target: CARRIER,
        },
    };
    t.at(2190, P1, cast);
    t.run_until(2206);
    assert!(stasis::holds(t.sim().object(CARRIER).unwrap()));
    let talon = id(2);
    t.at(2208, P1, order(&[talon], OrderKind::Enter(CARRIER)));
    t.run_until(2202 + 240);
    assert!(stasis::holds(t.sim().object(CARRIER).unwrap()), "still in stasis");
    assert!(aboard(&t).is_empty(), "nothing boards it in stasis");
    assert!(following(&t, talon), "still its Enter");
    assert!(
        distance(&t, talon, CARRIER) < 400.0,
        "circling it: {}",
        distance(&t, talon, CARRIER)
    );
    step_until(&mut t, 400, "it boards after the stasis", |t| aboard(t) == [talon]);
}

/// Destroyed with six aboard: the six come out alive where it was, idle in the air, each with a `ThrownOut`, and
/// spread apart within a few ticks.
#[test]
fn destroyed_it_throws_its_talons_out_alive() {
    let mut t = hangar(6);
    let talons = talons(6);
    let at = t.sim().tick() + 1;
    t.at(at, P1, order(&talons, OrderKind::Enter(CARRIER)));
    step_until(&mut t, 1200, "six board", |t| aboard(t).len() == 6);
    let fell = t.sim().tick() + 1;
    let pos = t.sim().object(CARRIER).unwrap().pos;
    t.debug_at(fell, DebugCommand::Remove { id: CARRIER });
    t.run_until(fell + 1);
    assert!(!on_map(&t, CARRIER));
    let thrown: Vec<ObjectId> = (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::ThrownOut { unit, carrier } if carrier == CARRIER => Some((*tick, unit)),
            _ => None,
        })
        .map(|(tick, unit)| {
            assert_eq!(tick, fell);
            unit
        })
        .collect();
    let boarded: Vec<ObjectId> = (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Boarded { unit, carrier } if carrier == CARRIER => Some(unit),
            _ => None,
        })
        .collect();
    assert_eq!(thrown, boarded, "longest aboard first");
    for &unit in &talons {
        assert!(on_map(&t, unit), "{unit:?} alive");
        assert!(is_idle(&t, unit), "{unit:?} idle");
        assert!(
            t.sim().object(unit).unwrap().pos.distance(pos) < 64.0,
            "{unit:?} where it was"
        );
    }
    t.run(32);
    for (k, &a) in talons.iter().enumerate() {
        for &b in &talons[k + 1..] {
            assert!(
                distance(&t, a, b) > 8.0,
                "{a:?} and {b:?} apart: {}",
                distance(&t, a, b)
            );
        }
    }
}

/// The Carrier gone while a Talon follows it: the Enter ends and the Talon idles.
#[test]
fn a_talon_following_it_idles_when_it_is_gone() {
    let mut t = hangar(7);
    let talons = talons(7);
    let at = t.sim().tick() + 1;
    t.at(at, P1, order(&talons[..6], OrderKind::Enter(CARRIER)));
    step_until(&mut t, 1200, "six board", |t| aboard(t).len() == 6);
    let seventh = talons[6];
    let at = t.sim().tick() + 1;
    t.at(at, P1, order(&[seventh], OrderKind::Enter(CARRIER)));
    t.run(400);
    assert!(following(&t, seventh));
    let fell = t.sim().tick() + 1;
    t.debug_at(fell, DebugCommand::Remove { id: CARRIER });
    t.run_until(fell + 3);
    assert!(!following(&t, seventh));
    assert!(is_idle(&t, seventh));
}

/// With Talons aboard and one following the full Carrier as it moves, the game goes on alike after a save, tick by
/// tick, and its replay plays back to the same state.
#[test]
fn a_game_with_talons_aboard_and_one_following_goes_on_alike_after_a_save_and_in_a_replay() {
    let mut t = hangar(7);
    let talons = talons(7);
    let first = t.sim().tick() + 1;
    t.at(first, P1, order(&talons[..6], OrderKind::Enter(CARRIER)));
    t.at(first + 80, P1, order(&talons[6..], OrderKind::Enter(CARRIER)));
    t.at(
        first + 120,
        P1,
        order(&[CARRIER], OrderKind::Move(Target::Point(Vec2::new(3000.0, 1200.0)))),
    );
    let mut stages: Vec<Tick> = vec![first + 60];
    let mut saves: Vec<(Tick, Sim)> = Vec::new();
    let mut step = |t: &mut TestSim, stages: &[Tick]| {
        let tick = t.sim().tick();
        if stages.contains(&tick) && saves.iter().all(|&(at, _)| at != tick) {
            let saved = serde_json::to_string(t.sim()).unwrap();
            let loaded: Sim = serde_json::from_str(&saved).unwrap();
            assert_eq!(&loaded, t.sim(), "tick {tick}");
            saves.push((tick, loaded));
        }
        t.step();
        for (since, loaded) in &mut saves {
            loaded.step(t.replay().inputs.last().unwrap());
            assert_eq!(
                loaded.state_hash(),
                t.sim().state_hash(),
                "tick {}, saved in {since}",
                t.sim().tick()
            );
        }
    };
    while aboard(&t).len() < 6 {
        step(&mut t, &stages);
        assert!(t.sim().tick() < 1200, "six board");
    }
    stages.push(t.sim().tick() + 40);
    let end = t.sim().tick() + 160;
    while t.sim().tick() < end {
        step(&mut t, &stages);
    }
    assert!(following(&t, talons[6]), "the seventh follows");
    assert_eq!(saves.len(), stages.len(), "a save at each stage: {stages:?}");
    let replay: Replay = serde_json::from_str(&serde_json::to_string(t.replay()).unwrap()).unwrap();
    assert_eq!(replay.run().state_hash(), t.sim().state_hash());
}

/// Launch Talons on an enemy unit it sees: the six aboard leave longest aboard first, the first at once and then one
/// every half second, each at the Carrier with an Attack on it and a `TalonLaunched`; the Carrier stays put and the order
/// ends with the last.
#[test]
fn launch_talons_on_an_enemy_sends_one_every_8_frames_each_with_an_attack() {
    let (mut t, enemy) = facing_an_enemy(6);
    let at = t.sim().tick() + 1;
    let pos = t.sim().object(CARRIER).unwrap().pos;
    let mut launches = run_launches(&mut t, launch(&[CARRIER], Target::Object(enemy)), 1);
    assert_eq!(units_of(&launches), [id(2)], "the first at once");
    assert!(distance(&t, id(2), CARRIER) < 100.0, "at the Carrier");
    launches.extend(step_launches(&mut t, 119));
    assert_eq!(units_of(&launches), talons(6));
    assert_eq!(ticks_of(&launches), (0..6).map(|k| at + 16 * k).collect::<Vec<_>>());
    for &(_, unit, carrier, order) in &launches {
        assert_eq!((carrier, order), (CARRIER, Some(OrderKind::Attack(enemy))), "{unit:?}");
    }
    assert!(aboard(&t).is_empty());
    assert!(launch_over(&t, CARRIER));
    // It stands; only the air layer's separation from the Talons leaving round it nudges it.
    let moved = t.sim().object(CARRIER).unwrap().pos.distance(pos);
    assert!(moved < 120.0, "it stays where it is: {moved}");
}

/// On a point: each an Attack-move to it.
#[test]
fn launch_talons_on_a_point_attack_moves_each_to_it() {
    let mut t = loaded(3, |b| b);
    let to = Vec2::new(2400.0, 900.0);
    let launches = run_launches(&mut t, launch(&[CARRIER], Target::Point(to)), 60);
    assert_eq!(units_of(&launches), talons(3));
    assert!(
        launches.iter().all(|l| l.3 == Some(OrderKind::AttackMove(to))),
        "{launches:?}"
    );
}

/// Empty, it is refused (the unavailable-command feedback), Shift-queued too.
#[test]
fn launch_talons_is_refused_on_an_empty_carrier() {
    let t = hangar(0);
    let to = Target::Point(Vec2::new(2400.0, 900.0));
    assert_eq!(validate(&t, launch(&[CARRIER], to)), Err(Reject::NothingInside));
    let queued = Command::Order {
        units: vec![CARRIER],
        kind: OrderKind::LaunchTalons(to),
        queue: true,
    };
    assert_eq!(validate(&t, queued), Err(Reject::NothingInside));
}

/// Queued behind a Move, it launches once the Carrier has arrived.
#[test]
fn a_launch_queued_behind_a_move_starts_on_arrival() {
    let mut t = loaded(2, |b| b);
    let to = Vec2::new(1600.0, 640.0);
    let at = t.sim().tick() + 1;
    t.at(at, P1, order(&[CARRIER], OrderKind::Move(Target::Point(to))));
    let queued = Command::Order {
        units: vec![CARRIER],
        kind: OrderKind::LaunchTalons(Target::Point(Vec2::new(2400.0, 640.0))),
        queue: true,
    };
    let launches = run_launches(&mut t, queued, 600);
    assert_eq!(units_of(&launches), talons(2));
    assert!(launches[0].0 > at + 20, "not before it moves: {launches:?}");
    assert!(
        t.sim().object(CARRIER).unwrap().pos.distance(to) < 40.0,
        "it arrived first"
    );
}

/// Two Carriers in one command: each launches its own.
#[test]
fn two_carriers_in_one_command_each_launch_their_own() {
    let mut t = loaded(3, |b| {
        b.spawn(Carrier, Some(P1), point(1200.0, 1200.0))
            .spawn(Talon, Some(P1), point(1100.0, 1300.0))
            .spawn(Talon, Some(P1), point(1150.0, 1300.0))
    });
    let second = id(5);
    let at = t.sim().tick() + 1;
    t.at(at, P1, order(&[id(6), id(7)], OrderKind::Enter(second)));
    step_until(&mut t, 800, "two board the second", |t| {
        t.sim().passengers(second).len() == 2
    });
    let inside: Vec<ObjectId> = t.sim().passengers(second).iter().map(|held| held.object.id).collect();
    let both = launch(&[CARRIER, second], Target::Point(Vec2::new(2400.0, 900.0)));
    let launches = run_launches(&mut t, both, 80);
    let from =
        |carrier: ObjectId| -> Vec<ObjectId> { launches.iter().filter(|l| l.2 == carrier).map(|l| l.1).collect() };
    assert_eq!(from(CARRIER), talons(3));
    assert_eq!(from(second), inside);
    assert!(aboard(&t).is_empty() && t.sim().passengers(second).is_empty());
}

/// A new order mid-stream ends it: the rest stay aboard.
#[test]
fn a_new_order_mid_stream_leaves_the_rest_aboard() {
    let mut t = loaded(6, |b| b);
    let launches = run_launches(&mut t, launch(&[CARRIER], Target::Point(Vec2::new(2400.0, 900.0))), 20);
    assert_eq!(launches.len(), 2);
    let launches = run_launches(&mut t, order(&[CARRIER], OrderKind::Stop), 160);
    assert!(launches.is_empty(), "{launches:?}");
    assert_eq!(aboard(&t), talons(6)[2..]);
}

/// A stasis mid-stream drops the order, the rest staying aboard; in stasis it is refused.
#[test]
fn a_stasis_mid_stream_drops_it_and_is_refused_in_stasis() {
    let mut t = loaded(6, |b| b.spawn(ShieldBattery, Some(P1), point(1000.0, 900.0)));
    let battery = id(8);
    let now = t.sim().tick();
    t.grant_at(now + 1, P1, sc_sim::Tech::StasisShield);
    // 100 energy, from 50 at three quarters a second.
    t.run_until(2178);
    let to = Target::Point(Vec2::new(2400.0, 900.0));
    let cast = Command::Ability {
        units: vec![battery],
        ability: Ability::CastOn {
            spell: OnUnitEffect::Stasis,
            target: CARRIER,
        },
    };
    t.at(2202, P1, cast);
    let launches = run_launches(&mut t, launch(&[CARRIER], to), 80);
    assert!(stasis::holds(t.sim().object(CARRIER).unwrap()));
    assert_eq!(units_of(&launches), talons(2));
    assert!(launch_over(&t, CARRIER));
    assert_eq!(aboard(&t), talons(6)[2..]);
    assert_eq!(validate(&t, launch(&[CARRIER], to)), Err(Reject::InStasis));
}

/// Full with two Talons following it: the six aboard at the press come out; the two board the freed places and stay
/// aboard.
#[test]
fn only_the_talons_aboard_at_the_press_leave() {
    let mut t = loaded(6, |b| {
        b.spawn(Talon, Some(P1), point(1000.0, 400.0))
            .spawn(Talon, Some(P1), point(1000.0, 300.0))
    });
    let followers = [id(8), id(9)];
    let at = t.sim().tick() + 1;
    t.at(at, P1, order(&followers, OrderKind::Enter(CARRIER)));
    t.run(240);
    assert!(followers.iter().all(|&f| following(&t, f)));
    let launches = run_launches(&mut t, launch(&[CARRIER], Target::Point(Vec2::new(2400.0, 900.0))), 200);
    assert_eq!(units_of(&launches), talons(6));
    assert!(launch_over(&t, CARRIER));
    let mut inside = aboard(&t);
    inside.sort();
    assert_eq!(inside, followers);
}

/// The enemy dying after two are out stops it: four stay aboard.
#[test]
fn the_enemy_dying_mid_stream_stops_it() {
    let (mut t, enemy) = facing_an_enemy(6);
    let launches = run_launches(&mut t, launch(&[CARRIER], Target::Object(enemy)), 20);
    assert_eq!(launches.len(), 2);
    t.debug_at(t.sim().tick() + 1, DebugCommand::Remove { id: enemy });
    let launches = step_launches(&mut t, 160);
    assert!(launches.is_empty(), "{launches:?}");
    assert!(launch_over(&t, CARRIER));
    assert_eq!(aboard(&t), talons(6)[2..]);
}

/// The enemy leaving its owner's sight mid-stream stops it the same way, once it is out of sight: set far off, it stays
/// seen for the fog delay after its edge left the Carrier's sight (`core/vision.md > Visible > Objects seen by their
/// edge`), and the stream goes on through that delay's last tick, the teleport's tick and `FOG_DELAY_TICKS` more.
#[test]
fn the_enemy_leaving_sight_mid_stream_stops_it() {
    let (mut t, enemy) = facing_an_enemy(6);
    let launches = run_launches(&mut t, launch(&[CARRIER], Target::Object(enemy)), 20);
    assert_eq!(launches.len(), 2);
    let away = Vec2::new(3600.0, 1800.0);
    t.debug_at(t.sim().tick() + 1, DebugCommand::SetPosition { id: enemy, pos: away });
    let lingered = step_launches(&mut t, FOG_DELAY_TICKS + 1);
    assert!(!t.sim().is_visible(P1, t.sim().object(enemy).unwrap()), "out of sight");
    let launches = step_launches(&mut t, 160);
    assert!(launches.is_empty(), "{launches:?}");
    assert!(launch_over(&t, CARRIER));
    assert_eq!(aboard(&t), talons(6)[2 + lingered.len()..]);
}

/// A launch queued behind a move on an enemy Talon that then boards its own Carrier: the launch keeps naming it held off
/// the map, a reference that need not end with it (`testing::binding_references`), and is dropped when its turn comes.
#[test]
fn a_launch_queued_on_an_enemy_talon_that_boards_its_own_carrier_is_dropped_at_its_turn() {
    let mut t = loaded(2, |b| {
        b.spawn(Carrier, Some(P2), point(1700.0, 900.0))
            .spawn(Talon, Some(P2), point(1450.0, 640.0))
    });
    let (theirs, enemy) = (id(4), id(5));
    let to = Vec2::new(3000.0, 640.0);
    let at = t.sim().tick() + 1;
    t.at(at, P1, order(&[CARRIER], OrderKind::Move(Target::Point(to))));
    let queued = Command::Order {
        units: vec![CARRIER],
        kind: OrderKind::LaunchTalons(Target::Object(enemy)),
        queue: true,
    };
    t.at(at + 1, P1, queued);
    t.at(at + 1, P2, order(&[enemy], OrderKind::Enter(theirs)));
    step_until(&mut t, 1200, "the enemy Talon boards its Carrier", |t| {
        t.sim().passengers(theirs).iter().any(|held| held.object.id == enemy)
    });
    assert!(!on_map(&t, enemy));
    let carrier = t.sim().object(CARRIER).unwrap();
    assert_eq!(current(&t, CARRIER), Some(OrderKind::Move(Target::Point(to))));
    let queue = &carrier.orders.as_ref().unwrap().queue;
    assert_eq!(
        queue.front().map(|o| o.kind),
        Some(OrderKind::LaunchTalons(Target::Object(enemy)))
    );
    assert!(referenced_ids(carrier).contains(&enemy));
    assert!(!binding_references(t.sim(), carrier).contains(&enemy));
    assert_eq!(dangling_references(t.sim()), []);
    step_until(&mut t, 2400, "its orders end", |t| launch_over(t, CARRIER));
    let launched = (t.events().iter()).any(|(_, e)| matches!(e, SimEvent::TalonLaunched { .. }));
    assert!(!launched, "nothing launched");
    assert!(
        t.sim().object(CARRIER).unwrap().pos.distance(to) < 40.0,
        "it arrived first"
    );
    assert_eq!(aboard(&t), talons(2));
}

/// An enemy structure it remembers in the fog: each an Attack on it, and the stream runs to the end out of sight.
#[test]
fn a_launch_on_a_remembered_enemy_structure_attacks_it() {
    let mut t = loaded(3, |b| {
        b.spawn(Generator, Some(P2), SpawnAt::Tile(TilePos::new(52, 24))).spawn(
            Peacekeeper,
            Some(P1),
            point(3200.0, 1450.0),
        )
    });
    let (generator, spotter) = (id(5), id(6));
    t.debug_at(t.sim().tick() + 1, DebugCommand::Remove { id: spotter });
    step_until(&mut t, 400, "remembered", |t| {
        matches!(t.sim().target_view(P1, generator), TargetView::Remembered { .. })
    });
    let launches = run_launches(&mut t, launch(&[CARRIER], Target::Object(generator)), 60);
    assert_eq!(units_of(&launches), talons(3));
    assert!(
        launches.iter().all(|l| l.3 == Some(OrderKind::Attack(generator))),
        "{launches:?}"
    );
}

/// A remembered enemy structure destroyed mid-stream (`factions/colonists/units/carrier.md > Launch Talons`): the
/// stream stops once its owner learns of it, `seen_dead` first or only after scouting its spot (found gone), and the
/// Talons still aboard stay aboard.
fn remembered_structure_gone_mid_stream(seen_dead: bool) {
    // A second Generator far off keeps player 2 in the game when the first is gone.
    let mut t = loaded(6, |b| {
        b.spawn(Generator, Some(P2), SpawnAt::Tile(TilePos::new(52, 24)))
            .spawn(Peacekeeper, Some(P1), point(3200.0, 1450.0))
            .spawn(Generator, Some(P2), SpawnAt::Tile(TilePos::new(2, 2)))
    });
    let (generator, spotter) = (id(8), id(9));
    let near = Vec2::new(3200.0, 1450.0);
    let away = Vec2::new(200.0, 1800.0);
    t.debug_at(t.sim().tick() + 1, DebugCommand::SetPosition { id: spotter, pos: away });
    step_until(&mut t, 400, "remembered", |t| {
        matches!(t.sim().target_view(P1, generator), TargetView::Remembered { .. })
    });
    let launches = run_launches(&mut t, launch(&[CARRIER], Target::Object(generator)), 20);
    assert_eq!(launches.len(), 2);
    let place = |t: &mut TestSim, id, pos| {
        t.debug_at(t.sim().tick() + 1, DebugCommand::SetPosition { id, pos });
    };
    if seen_dead {
        place(&mut t, spotter, near);
        step_until(&mut t, 40, "seen again", |t| {
            !matches!(t.sim().target_view(P1, generator), TargetView::Remembered { .. })
        });
        t.debug_at(t.sim().tick() + 1, DebugCommand::Remove { id: generator });
    } else {
        t.debug_at(t.sim().tick() + 1, DebugCommand::Remove { id: generator });
        t.step();
        place(&mut t, spotter, near);
    }
    // Whichever the tick it takes the stream to learn of it, the Talons still aboard then stay aboard.
    step_launches(&mut t, 8);
    let kept = aboard(&t);
    assert!(!kept.is_empty() && kept.len() <= 4, "{kept:?}");
    let launches = step_launches(&mut t, 160);
    assert!(launches.is_empty(), "{launches:?}");
    assert!(launch_over(&t, CARRIER));
    assert_eq!(aboard(&t), kept);
}

#[test]
fn a_remembered_structure_destroyed_mid_stream_stops_it() {
    remembered_structure_gone_mid_stream(true);
}

#[test]
fn a_remembered_structure_found_gone_mid_stream_stops_it() {
    remembered_structure_gone_mid_stream(false);
}

/// Mid-stream, the game goes on alike after a save, tick by tick (the state hash), and its replay plays back to the
/// same state.
#[test]
fn a_game_mid_launch_goes_on_alike_after_a_save_and_in_a_replay() {
    let (mut t, enemy) = facing_an_enemy(6);
    let first = t.sim().tick() + 1;
    t.at(first, P1, launch(&[CARRIER], Target::Object(enemy)));
    let stages: Vec<Tick> = vec![first, first + 1, first + 24];
    let mut saves: Vec<(Tick, Sim)> = Vec::new();
    while t.sim().tick() < first + 120 {
        let tick = t.sim().tick();
        if stages.contains(&tick) {
            let saved = serde_json::to_string(t.sim()).unwrap();
            let loaded: Sim = serde_json::from_str(&saved).unwrap();
            assert_eq!(&loaded, t.sim(), "tick {tick}");
            saves.push((tick, loaded));
        }
        t.step();
        for (since, loaded) in &mut saves {
            loaded.step(t.replay().inputs.last().unwrap());
            assert_eq!(
                loaded.state_hash(),
                t.sim().state_hash(),
                "tick {}, saved in {since}",
                t.sim().tick()
            );
        }
    }
    assert!(aboard(&t).is_empty());
    assert_eq!(saves.len(), stages.len());
    let replay: Replay = serde_json::from_str(&serde_json::to_string(t.replay()).unwrap()).unwrap();
    assert_eq!(replay.run().state_hash(), t.sim().state_hash());
}

/// [`loaded`] with `n` Talons aboard, then player 1's `portal` (id 2 + `n`) at tile (2, 24), across the map from the
/// Carrier, five Egress Nodes along row 1 (Beacon Capacity for the Carrier and seven Talons) and what `extra` spawns
/// (ids from 8 + `n`): 2000 crystals banked and the portal's rally point set on the Carrier. Returns the portal.
fn rallied(n: u32, portal: ObjectKind, extra: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> (TestSim, ObjectId) {
    let mut t = loaded(n, |mut b| {
        b = b.spawn(portal, Some(P1), SpawnAt::Tile(TilePos::new(2, 24)));
        for k in 0..5 {
            b = b.spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1 + 4 * k, 1)));
        }
        extra(b)
    });
    let portal = id(2 + n);
    let at = t.sim().tick() + 1;
    t.debug_at(
        at,
        DebugCommand::SetResources {
            player: P1,
            crystals: 2000,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t.at(
        at,
        P1,
        production(portal.0, ProductionCommand::SetRally(Target::Object(CARRIER))),
    );
    t.run_until(at + 1);
    assert!(rally_on_carrier(&t, portal), "its rally point is on the Carrier");
    (t, portal)
}

fn rally_on_carrier(t: &TestSim, producer: ObjectId) -> bool {
    let rally = t.sim().object(producer).unwrap().production.as_ref().unwrap().rally;
    matches!(rally, Some(Rally::Object { id, .. }) if id == CARRIER)
}

/// Trains a `kind` at `producer` from the next tick, steps until it is produced, at most `ticks` ticks, and returns the
/// unit and the tick of its `UnitProduced`.
fn train(t: &mut TestSim, producer: ObjectId, kind: ObjectKind, ticks: Tick) -> (ObjectId, Tick) {
    let at = t.sim().tick() + 1;
    t.at(at, P1, production(producer.0, ProductionCommand::Train(kind)));
    let produced = |t: &TestSim| {
        (t.events().iter()).find_map(|(tick, e)| match *e {
            SimEvent::UnitProduced { producer: p, unit } if p == producer && *tick >= at => Some((unit, *tick)),
            _ => None,
        })
    };
    step_until(t, ticks, "it is produced", |t| produced(t).is_some());
    produced(t).unwrap()
}

fn boarded_at(t: &TestSim, unit: ObjectId) -> Option<Tick> {
    (t.events().iter())
        .find_map(|(tick, e)| matches!(*e, SimEvent::Boarded { unit: u, .. } if u == unit).then_some(*tick))
}

/// A Star Portal rallied on the Carrier across the map sends its Talon straight aboard: produced and boarded in one
/// tick, never on the map, and counted against Beacon Capacity as one on the map is.
#[test]
fn a_star_portal_rallied_on_the_carrier_sends_its_talon_aboard_from_across_the_map() {
    let (mut t, portal) = rallied(0, StarPortal, |b| b);
    assert!(distance(&t, portal, CARRIER) > 900.0, "across the map");
    let used = |t: &TestSim| t.sim().army_cap(P1).unwrap().used;
    let before = used(&t);
    let (talon, at) = train(&mut t, portal, Talon, 1000);
    assert_eq!(aboard(&t), [talon]);
    assert!(!on_map(&t, talon));
    assert_eq!(boarded_at(&t, talon), Some(at), "boarded as it is produced");
    assert_eq!(used(&t), before + 3, "its Beacon Capacity");
    assert!(rally_on_carrier(&t, portal), "the rally point stays");
}

/// The Carrier full: the Talon comes out of the portal with an Enter on it, flies to it and boards once a launch frees
/// a place.
#[test]
fn a_star_portal_rallied_on_the_full_carrier_sends_its_talon_out_to_follow_it() {
    let (mut t, portal) = rallied(6, StarPortal, |b| b);
    let (talon, _) = train(&mut t, portal, Talon, 1000);
    assert!(on_map(&t, talon), "out at the portal");
    assert!(distance(&t, talon, portal) < 200.0, "at the portal");
    assert!(following(&t, talon), "its rally gives it an Enter on the Carrier");
    step_until(&mut t, 1200, "it flies to the Carrier", |t| {
        distance(t, talon, CARRIER) < 400.0
    });
    t.run(200);
    assert!(following(&t, talon), "still its Enter, circling it");
    assert_eq!(aboard(&t).len(), 6);
    let at = t.sim().tick() + 1;
    t.at(at, P1, launch(&[CARRIER], Target::Point(Vec2::new(1800.0, 640.0))));
    step_until(&mut t, 400, "it boards a freed place", |t| aboard(t).contains(&talon));
}

/// The Carrier in stasis takes no one in: the Talon comes out at the portal as if it were full, and boards once the
/// stasis ends.
#[test]
fn a_star_portal_rallied_on_the_carrier_in_stasis_sends_its_talon_out() {
    let (mut t, portal) = rallied(0, StarPortal, |b| {
        b.spawn(ShieldBattery, Some(P1), point(1000.0, 900.0))
    });
    let battery = id(8);
    let now = t.sim().tick();
    t.grant_at(now + 1, P1, sc_sim::Tech::StasisShield);
    // Queued so that it is done some 120 ticks into the stasis cast at 2202 (100 energy, from 50 at three quarters a
    // second).
    t.run_until(1520);
    let cast = Command::Ability {
        units: vec![battery],
        ability: Ability::CastOn {
            spell: OnUnitEffect::Stasis,
            target: CARRIER,
        },
    };
    t.at(2202, P1, cast);
    let (talon, _) = train(&mut t, portal, Talon, 1000);
    assert!(
        stasis::holds(t.sim().object(CARRIER).unwrap()),
        "produced in the stasis"
    );
    assert!(aboard(&t).is_empty());
    assert!(on_map(&t, talon), "out at the portal");
    assert!(following(&t, talon), "its rally gives it an Enter on the Carrier");
    step_until(&mut t, 1200, "it boards after the stasis", |t| aboard(t) == [talon]);
}

/// A Bio Portal rallied on the Carrier: its unit can't board it, and gets its default right-click on it.
#[test]
fn a_bio_portal_rallied_on_the_carrier_gives_its_unit_its_default_right_click() {
    let (mut t, portal) = rallied(0, BioPortal, |b| b);
    let (unit, _) = train(&mut t, portal, SabreLegionnaire, 600);
    assert!(on_map(&t, unit));
    assert!(aboard(&t).is_empty());
    let default = t.sim().default_order(unit, Target::Object(CARRIER));
    assert_ne!(default, Some(OrderKind::Enter(CARRIER)));
    assert_eq!(first_order(&t, unit), default);
}

/// A Barracks rallied on a Supply Chopper: its infantry gets the normal rally, an Enter, and walks to it and boards; it
/// isn't put inside.
#[test]
fn a_barracks_rallied_on_a_supply_chopper_sends_its_infantry_to_walk_in() {
    let mut t = quiet(
        ScenarioBuilder::new(&vec![".".repeat(60); 30].join("\n"))
            .faction(P1, Faction::Gdo)
            .faction(P2, Faction::Cults)
            .spawn(SupplyChopper, Some(P1), point(1200.0, 640.0))
            .spawn(Barracks, Some(P1), SpawnAt::Tile(TilePos::new(2, 24)))
            .spawn(Generator, Some(P1), SpawnAt::Tile(TilePos::new(10, 24)))
            .spawn(Generator, Some(P1), SpawnAt::Tile(TilePos::new(14, 24)))
            .start(),
    );
    let (chopper, barracks) = (id(1), id(2));
    bank(&mut t, 1000);
    t.at(
        2,
        P1,
        production(barracks.0, ProductionCommand::SetRally(Target::Object(chopper))),
    );
    t.run_until(3);
    let (unit, at) = train(&mut t, barracks, Peacekeeper, 600);
    assert!(on_map(&t, unit), "out of the doorway");
    assert_eq!(first_order(&t, unit), Some(OrderKind::Enter(chopper)));
    let inside = |t: &TestSim| t.sim().passengers(chopper).iter().any(|held| held.object.id == unit);
    step_until(&mut t, 3000, "it walks in", inside);
    assert!(boarded_at(&t, unit).is_some_and(|tick| tick > at + 40), "not at once");
}

/// The Carrier gone: the rally points on it clear, as on any own object gone, and the next Talon comes out.
#[test]
fn the_carrier_gone_clears_the_rally_points_on_it() {
    let (mut t, portal) = rallied(0, StarPortal, |b| b);
    let at = t.sim().tick() + 1;
    t.debug_at(at, DebugCommand::Remove { id: CARRIER });
    t.run_until(at + 1);
    let production = t.sim().object(portal).unwrap().production.as_ref().unwrap();
    assert_eq!(production.rally, None);
    let (talon, _) = train(&mut t, portal, Talon, 1000);
    assert!(on_map(&t, talon));
    assert!(boarded_at(&t, talon).is_none());
}
