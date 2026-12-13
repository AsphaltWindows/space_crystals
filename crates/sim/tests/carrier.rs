//! The Carrier (`factions/colonists/units/carrier.md`), a Hangar carrier (`systems/mechanics/carrying.md > Hangar
//! carrier`): trained at the Star Portal with a Navigation Spire; Talons only, boarding it in the air from any
//! distance, following it while it is full or in stasis; no Unload All; thrown out alive when it is destroyed.
//!
//! Player 1 is the Colonists, player 2 the Cults. Units are spawned directly, with auto-targeting off.

use sc_sim::defs::OnUnitEffect;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId,
    ProductionCommand, Reject, Replay, Sim, SimEvent, SpawnAt, Target, Tick, TilePos, Vec2, carry, stasis,
};

use ObjectKind::{Carrier, EgressNode, NavigationSpire, ShieldBattery, StarPortal, Talon};

const P1: PlayerId = PlayerId(1);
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
    t.run_until(at + 950);
    assert_eq!(carriers(&t), 0, "not yet");
    t.run_until(at + 960 + 20);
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
}

/// No Unload All on it: Launch is its only way out.
#[test]
fn unload_all_is_refused() {
    let mut t = hangar(1);
    let at = t.sim().tick() + 1;
    t.at(at, P1, order(&talons(1), OrderKind::Enter(CARRIER)));
    step_until(&mut t, 400, "it boards", |t| aboard(t).len() == 1);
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
    // 100 energy, from 50 at three quarters a second.
    t.run_until(1100);
    let cast = Command::Ability {
        units: vec![battery],
        ability: Ability::CastOn {
            spell: OnUnitEffect::Stasis,
            target: CARRIER,
        },
    };
    t.at(1101, P1, cast);
    t.run_until(1103);
    assert!(stasis::holds(t.sim().object(CARRIER).unwrap()));
    let talon = id(2);
    t.at(1104, P1, order(&[talon], OrderKind::Enter(CARRIER)));
    t.run_until(1101 + 120);
    assert!(stasis::holds(t.sim().object(CARRIER).unwrap()), "still in stasis");
    assert!(aboard(&t).is_empty(), "nothing boards it in stasis");
    assert!(following(&t, talon), "still its Enter");
    assert!(
        distance(&t, talon, CARRIER) < 400.0,
        "circling it: {}",
        distance(&t, talon, CARRIER)
    );
    step_until(&mut t, 200, "it boards after the stasis", |t| aboard(t) == [talon]);
}

/// Destroyed with six aboard: the six come out alive where it was, idle in the air, each with a `ThrownOut`, and
/// spread apart within a few ticks.
#[test]
fn destroyed_it_throws_its_talons_out_alive() {
    let mut t = hangar(6);
    let talons = talons(6);
    let at = t.sim().tick() + 1;
    t.at(at, P1, order(&talons, OrderKind::Enter(CARRIER)));
    step_until(&mut t, 600, "six board", |t| aboard(t).len() == 6);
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
    t.run(16);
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
    step_until(&mut t, 600, "six board", |t| aboard(t).len() == 6);
    let seventh = talons[6];
    let at = t.sim().tick() + 1;
    t.at(at, P1, order(&[seventh], OrderKind::Enter(CARRIER)));
    t.run(200);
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
    t.at(first + 40, P1, order(&talons[6..], OrderKind::Enter(CARRIER)));
    t.at(
        first + 60,
        P1,
        order(&[CARRIER], OrderKind::Move(Target::Point(Vec2::new(3000.0, 1200.0)))),
    );
    let mut stages: Vec<Tick> = vec![first + 30];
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
        assert!(t.sim().tick() < 600, "six board");
    }
    stages.push(t.sim().tick() + 20);
    let end = t.sim().tick() + 80;
    while t.sim().tick() < end {
        step(&mut t, &stages);
    }
    assert!(following(&t, talons[6]), "the seventh follows");
    assert_eq!(saves.len(), stages.len(), "a save at each stage: {stages:?}");
    let replay: Replay = serde_json::from_str(&serde_json::to_string(t.replay()).unwrap()).unwrap();
    assert_eq!(replay.run().state_hash(), t.sim().state_hash());
}
