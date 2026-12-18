use sc_sim::{
    BuildingOrientation, DebugCommand, ProductionCommand, Sim, Tech, TilePos, TunnelCommand, VisibilityState,
};
use serde_json::{Value, json};

use super::*;

/// Player 1's Tunnel, at Tier 3, on tiles (4, 8) to (7, 11).
const T1: ObjectId = ObjectId(1);
/// Player 1's Aerospace Assembly, which trains the Prism.
const AA: ObjectId = ObjectId(2);
/// Player 1's Orbital Command, which researches Reserve Boosters.
const OC: ObjectId = ObjectId(3);

fn spawn(kind: ObjectKind, x: i32, y: i32) -> DebugCommand {
    DebugCommand::Spawn {
        kind,
        owner: Some(P1),
        at: SpawnAt::Tile(TilePos::new(x, y)),
        orientation: BuildingOrientation::default(),
    }
}

/// Player 1's Tier 3 Tunnel, Aerospace Assembly and Orbital Command, with the means to train and research; tick 1
/// has run.
fn base() -> TestSim {
    let mut t = ScenarioBuilder::new(&flat(40, 20))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(4, 8)))
        .start();
    t.without_auto_targeting();
    t.debug_at(1, DebugCommand::SetTier { id: T1, tier: 3 });
    let bank = DebugCommand::SetResources {
        player: P1,
        crystals: 10_000,
        supplies: 100,
        alloys: 0,
        essence: 0,
        flux: 0,
    };
    t.debug_at(1, bank);
    t.debug_at(1, spawn(ObjectKind::AerospaceAssembly, 0, 6));
    t.debug_at(1, spawn(ObjectKind::OrbitalCommand, 6, 4));
    t.run_until(1);
    t
}

/// Gives player 1's `command` in the next tick, which runs; the gate takes it.
fn next(t: &mut TestSim, command: Command) {
    assert_eq!(gate(t, command.clone()), Ok(()));
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, command);
    t.run_until(tick);
}

fn train() -> Command {
    Command::Production {
        objects: vec![AA],
        command: ProductionCommand::Train(PRISM),
    }
}

/// The charges of each Prism held in player 1's network (`sc_sim::thrust::charges`), by id.
fn held(t: &TestSim) -> Vec<(ObjectId, u32)> {
    (t.sim().network(P1))
        .filter(|held| held.object.kind == PRISM)
        .map(|held| (held.object.id, sc_sim::thrust::charges(&held.object)))
        .collect()
}

fn boosted(t: &TestSim) -> bool {
    t.sim().player(P1).unwrap().has(Tech::ReserveBoosters)
}

/// `factions/syndicate/structures/orbital_command.md > Reserve Boosters`: a Prism made and launched before the
/// research completes keeps its 3 charges; one whose production was under way as it completed, and one trained after
/// it, finish with 5, which they keep out of the network. Their extra charges are saved and hashed; a Prism without
/// them saves and hashes as before.
#[test]
fn reserve_boosters_gives_5_charges_to_the_prisms_whose_production_completes_after_it() {
    let mut t = base();
    next(
        &mut t,
        Command::Production {
            objects: vec![OC],
            command: ProductionCommand::Research(Tech::ReserveBoosters),
        },
    );
    next(&mut t, train());
    step_until(&mut t, 1200, "the first Prism is trained", |t| !held(t).is_empty());
    let trained = held(&t);
    let [(first, 3)] = trained[..] else {
        panic!("one Prism of 3 charges: {trained:?}");
    };
    assert!(!boosted(&t));
    let eject = Command::Tunnel {
        tunnel: T1,
        command: TunnelCommand::Eject { kind: PRISM },
    };
    next(&mut t, eject);
    step_until(&mut t, 120, "the first Prism is out", |t| {
        t.sim().object(first).is_some()
    });
    // The second starts some 400 ticks before the research completes, and so is under way then.
    next(&mut t, train());
    step_until(&mut t, 1200, "Reserve Boosters completes", boosted);
    assert!(held(&t).is_empty(), "the second Prism is still in production");
    assert_eq!(sc_sim::thrust::charges(object(&t, first)), 3, "the first keeps its 3");
    next(&mut t, train());
    step_until(&mut t, 2400, "the second and the third Prisms are trained", |t| {
        held(t).len() == 2
    });
    assert!(held(&t).iter().all(|&(_, charges)| charges == 5), "{:?}", held(&t));
    let second = held(&t)[0].0;
    next(
        &mut t,
        Command::Tunnel {
            tunnel: T1,
            command: TunnelCommand::Eject { kind: PRISM },
        },
    );
    step_until(&mut t, 120, "the second Prism is out", |t| {
        t.sim().object(second).is_some()
    });
    assert_eq!(charges(&t, second), 5, "kept out of the network");
    assert_eq!(charges(&t, first), 3);

    let json = serde_json::to_value(t.sim()).unwrap();
    let thrust_of = |n: ObjectId| {
        let objects = json["objects"].as_array().unwrap();
        objects.iter().find(|o| o["id"] == n.0).expect("in the save")["thrust"].clone()
    };
    assert_eq!(thrust_of(first), json!({}), "saved as before Reserve Boosters existed");
    assert_eq!(thrust_of(second), json!({ "extra": 2 }));
    let loaded: Sim = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(&loaded, t.sim());
    let mut plain = json.clone();
    let objects = plain["objects"].as_array_mut().unwrap();
    let o = objects.iter_mut().find(|o| o["id"] == second.0).unwrap();
    o["thrust"] = Value::Object(Default::default());
    let plain: Sim = serde_json::from_value(plain).unwrap();
    assert_ne!(plain.state_hash(), t.sim().state_hash(), "the extra charges are hashed");
}

/// How many tiles east of `(x, y)` the farthest Visible tile on its row lies, within 15.
fn farthest_east(t: &TestSim, x: i32, y: i32) -> i32 {
    let visible = |k: i32| t.sim().visibility(P1, TilePos::new(x + k, y)) == VisibilityState::Visible;
    assert!(visible(0), "({x}, {y}) itself");
    (1..=15).rev().find(|&k| visible(k)).unwrap_or(0)
}

/// `factions/syndicate/structures/orbital_command.md > Wide-Field Optics` and `factions/syndicate/units/prism.md >
/// Detector`: a Prism already in the air, 8 su east of tile (10, 10)'s centre, sees 6 tiles east and not a mine of
/// player 2's whose edge is 7.5 grid units west of it; Wide-Field Optics completing, it sees 8 tiles east and reveals
/// the mine.
#[test]
fn after_wide_field_optics_a_prism_in_the_air_sees_and_detects_to_8_gu() {
    let at = Vec2::new(10.0 * 64.0 + 40.0, 10.0 * 64.0 + 32.0);
    let mut t = started(field().spawn(PRISM, Some(P1), SpawnAt::Point(at)).spawn(
        ObjectKind::Mine,
        Some(P2),
        point(at.x - 7.5 * 64.0 - 8.0, at.y),
    ));
    t.run_until(2);
    let mine = || id(2);
    let hidden = |t: &TestSim| t.sim().hidden_from(object(t, mine()), P1);
    assert_eq!(farthest_east(&t, 10, 10), 6);
    assert!(hidden(&t), "beyond its DetectionRadius of 6");
    t.grant_at(3, P1, Tech::WideFieldOptics);
    t.run_until(4);
    assert_eq!(farthest_east(&t, 10, 10), 8);
    assert!(!hidden(&t), "within its DetectionRadius of 8");
    assert!(t.sim().is_visible(P1, object(&t, mine())));
}
