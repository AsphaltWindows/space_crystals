//! The Pilgrim as an entity (`factions/cults/units/pilgrim.md`): the Airstrip's W, and the Recruits' repair of it.
//! The runway, the Docked carrier and the Drop are in `airstrip/runway.rs`, `pilgrim_docked/` and `pilgrim_drop/`.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::units::secs;
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, ProductionCommand,
    RecruitKind, Reject, Sim, SimEvent, SpawnAt, TilePos, Vec2,
};

const P1: PlayerId = PlayerId(1);
const A1: ObjectId = ObjectId(1);
const BANK: u32 = 1000;

/// Player 1 (the Cults) has the Airstrip (1), a Storage (2), and, if `hangar`, a Scrap Hangar (3).
fn base(hangar: bool) -> ScenarioBuilder {
    let tile = |x, y| SpawnAt::Tile(TilePos::new(x, y));
    let map = vec![".".repeat(30); 22].join("\n");
    let scenario = ScenarioBuilder::new(&map)
        .faction(P1, Faction::Cults)
        .faction(PlayerId(2), Faction::Cults)
        .spawn(ObjectKind::Airstrip, Some(P1), tile(12, 10))
        .spawn(ObjectKind::Storage, Some(P1), tile(2, 2));
    if hangar {
        scenario.spawn(ObjectKind::ScrapHangar, Some(P1), tile(2, 8))
    } else {
        scenario
    }
}

fn w(from: RecruitKind) -> Command {
    Command::Production {
        objects: vec![A1],
        command: ProductionCommand::TrainFrom {
            kind: ObjectKind::Pilgrim,
            from,
        },
    }
}

fn gate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

fn crystals(t: &TestSim) -> u32 {
    t.sim().player(P1).expect("in the game").crystals
}

/// The Airstrip with `count` Recruits inside, with a Scrap Hangar or without.
fn filled(hangar: bool, count: u32) -> (TestSim, Vec<ObjectId>) {
    let mut scenario = base(hangar);
    for i in 0..count {
        scenario = scenario.spawn(
            ObjectKind::Recruit,
            Some(P1),
            SpawnAt::Point(Vec2::new(1150.0, 650.0 + 30.0 * i as f32)),
        );
    }
    let mut t = scenario.start();
    t.without_auto_targeting();
    let bank = DebugCommand::SetResources {
        player: P1,
        crystals: BANK,
        supplies: 0,
        alloys: 0,
        essence: 0,
        flux: 0,
    };
    t.debug_at(1, bank);
    t.run_until(1);
    let first = 3 + u32::from(hangar);
    let recruits: Vec<ObjectId> = (0..count).map(|i| ObjectId(first + i)).collect();
    let enter = Command::Order {
        units: recruits.clone(),
        kind: OrderKind::Enter(A1),
        queue: false,
    };
    t.at(2, P1, enter);
    t.run_until(2);
    while t.sim().held_in(A1).len() < count as usize {
        assert!(t.sim().tick() < 400, "they are in");
        t.run_until(t.sim().tick() + 1);
    }
    (t, recruits)
}

/// `factions/cults/units/pilgrim.md > TechPrerequisite`: W is refused without a Scrap Hangar.
#[test]
fn w_is_refused_without_a_scrap_hangar() {
    let (t, _) = filled(false, 2);
    assert_eq!(
        gate(&t, w(RecruitKind::Plain)),
        Err(Reject::Requires(ObjectKind::ScrapHangar))
    );
}

/// `> Produced at`, `> Placeholder stats`: with a Scrap Hangar, a Pilgrim takes 2 Recruits from the pool, 300 Space
/// Crystals, 1920 frames and Unit Control 2.
#[test]
fn a_pilgrim_takes_two_recruits_300_crystals_and_1920_frames() {
    let (mut t, _) = filled(true, 3);
    // The two longest inside, whichever of the three walked in first.
    let mut first_in: Vec<ObjectId> = t.sim().held_in(A1).iter().take(2).map(|held| held.object.id).collect();
    first_in.sort();
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, w(RecruitKind::Plain));
    t.run_until(tick);
    assert_eq!(crystals(&t), BANK - 300);
    let reserved = &t.sim().object(A1).unwrap().production.as_ref().unwrap().reserved;
    let mut held = reserved[0].clone();
    held.sort();
    assert_eq!((reserved.len(), held), (1, first_in), "two Recruits");
    assert_eq!(t.sim().pool_counts(A1), [1, 0, 0, 0]);
    assert_eq!(
        gate(&t, w(RecruitKind::Plain)),
        Err(Reject::NoRecruit(RecruitKind::Plain)),
        "one Recruit is left"
    );
    let made = loop {
        assert!(t.sim().tick() < tick + 2400, "it is built");
        t.run_until(t.sim().tick() + 1);
        let found = (t.events().iter()).find_map(|(at, e)| match *e {
            SimEvent::UnitProduced { unit, .. } => Some((*at, unit)),
            _ => None,
        });
        if let Some(found) = found {
            break found;
        }
    };
    let (at, pilgrim) = made;
    assert!(
        (at - tick).abs_diff(secs(60.0)) <= 2,
        "1920 frames, {} taken",
        at - tick
    );
    let o = t.sim().object(pilgrim).unwrap();
    assert_eq!(o.kind, ObjectKind::Pilgrim);
    assert!(sc_sim::landing::down(o), "it appears landed");
}

/// `> Landed`: repair by Recruits, landed and in the air.
#[test]
fn recruits_repair_a_damaged_pilgrim_landed_and_not_in_the_air() {
    let scenario = base(false)
        .spawn(ObjectKind::Pilgrim, Some(P1), SpawnAt::Point(Vec2::new(1400.0, 300.0)))
        .spawn(ObjectKind::Recruit, Some(P1), SpawnAt::Point(Vec2::new(1400.0, 800.0)));
    let mut t = scenario.start();
    t.without_auto_targeting();
    t.run_until(1);
    let (pilgrim, recruit) = (ObjectId(3), ObjectId(4));
    let hurt = |t: &TestSim| -> Sim {
        let mut state = serde_json::to_value(t.sim()).unwrap();
        let objects = state["objects"].as_array_mut().unwrap();
        let o = objects.iter_mut().find(|o| o["id"] == 3).unwrap();
        o["hp"] = serde_json::json!(100.0);
        serde_json::from_value(state).unwrap()
    };
    assert!(!hurt(&t).can_repair(recruit, pilgrim), "not in the air");
    let land = Command::Order {
        units: vec![pilgrim],
        kind: OrderKind::Land(A1),
        queue: false,
    };
    t.at(2, P1, land);
    t.run_until(2);
    while !t.sim().object(pilgrim).is_some_and(sc_sim::landing::down) {
        assert!(t.sim().tick() < 3000, "it lands");
        t.run_until(t.sim().tick() + 1);
    }
    assert!(hurt(&t).can_repair(recruit, pilgrim), "landed");
}
