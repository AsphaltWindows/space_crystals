use sc_sim::testing::ScenarioBuilder;
use sc_sim::{
    Command, ConstructionCommand, DebugCommand, ObjectId, PlayerCommand, SimConfig, SpawnAt, TickInputs, TilePos,
};

use super::*;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

#[test]
fn seconds_round_up() {
    assert_eq!(seconds(sc_sim::units::secs(60.0)), "60 s");
    assert_eq!(seconds(1), "1 s");
    assert_eq!(seconds(0), "0 s");
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

/// Ids 1–3 patches; player 1's Barracks 4 and plate 5 (on patch 1); player 2's Generator 6 and plate 7 (on patch
/// 2); a neutral plate 8 on patch 3; a plate of player 1's on bare ground, 9, which only a debug spawn puts there
/// (map validation refuses it), in tick 1. All in plain sight of both players: the panel is about who owns what,
/// the fog's part is tested with the client.
fn sim() -> Sim {
    use ObjectKind::{Barracks, CrystalPatch, ExtractionPlate, Generator};
    let scenario = ScenarioBuilder::new(&vec![".".repeat(16); 8].join("\n"))
        .config(SimConfig::DEBUG)
        .spawn(CrystalPatch, None, tile(1, 5))
        .spawn(CrystalPatch, None, tile(3, 5))
        .spawn(CrystalPatch, None, tile(5, 5))
        .spawn(Barracks, Some(P1), tile(1, 1))
        .spawn(ExtractionPlate, Some(P1), tile(1, 5))
        .spawn(Generator, Some(P2), tile(6, 1))
        .spawn(ExtractionPlate, Some(P2), tile(3, 5))
        .spawn(ExtractionPlate, None, tile(5, 5))
        .build();
    let mut sim = Sim::new(&scenario);
    let spawn = DebugCommand::Spawn {
        kind: ExtractionPlate,
        owner: Some(P1),
        at: tile(9, 5),
        orientation: Default::default(),
    };
    let command = PlayerCommand {
        player: P1,
        command: Command::Debug(spawn),
    };
    sim.step(&TickInputs {
        commands: vec![command],
    });
    assert_eq!(sim.object(ObjectId(9)).map(|o| o.kind), Some(ExtractionPlate));
    sim
}

/// The panel of object `id` alone, as `viewer` sees it without the fog.
fn panel(sim: &Sim, viewer: PlayerId, id: u32) -> InfoContent {
    let kind = sim.object(ObjectId(id)).unwrap().kind;
    let selection = Selection::new([(ObjectId(id), kind)]);
    info_text(sim, &Sight::new(sim, viewer, false), &selection).unwrap()
}

fn content(title: &str, body: &[&str]) -> InfoContent {
    InfoContent {
        title: title.into(),
        body: body.iter().map(|line| line.to_string()).collect(),
        activity: Vec::new(),
    }
}

/// An own structure shows its name, HP and activity (none here: the Barracks is idle and has no rally
/// point; a busy one's is `activity`'s); another player's its name, owner and HP only, whichever player
/// looks.
#[test]
fn structures_show_their_owner_only_to_other_players() {
    let sim = sim();
    assert_eq!(panel(&sim, P1, 4), content("Barracks", &["HP 300 / 300"]));
    assert_eq!(panel(&sim, P2, 4), content("Barracks", &["Player 1", "HP 300 / 300"]));
    assert_eq!(panel(&sim, P2, 6), content("Generator", &["HP 350 / 350"]));
    assert_eq!(panel(&sim, P1, 6), content("Generator", &["Player 2", "HP 350 / 350"]));
}

/// `factions/gdo/economy.md > ExtractionPlate > InfoPanel`: a plate shows
/// the remaining crystals of the patch under it to its owner only; anyone else gets the reduced panel of another
/// player's structure, name, owner and HP, and so does everyone for a neutral plate, which nobody owns. One on
/// bare ground has none to show. An uncovered patch (10, a debug spawn) shows its count to everyone, as before
/// (`core/map.md > SpaceCrystalsPatch > InfoPanel`).
#[test]
fn only_its_owner_sees_the_crystals_left_under_a_plate() {
    let mut sim = sim();
    let spawn = DebugCommand::Spawn {
        kind: ObjectKind::CrystalPatch,
        owner: None,
        at: tile(12, 5),
        orientation: Default::default(),
    };
    sim.step(&TickInputs {
        commands: vec![PlayerCommand {
            player: P1,
            command: Command::Debug(spawn),
        }],
    });
    let plate = |body: &[&str]| content("Extraction Plate", body);
    assert_eq!(panel(&sim, P1, 5), plate(&["HP 85 / 85", "Space Crystals: 1500"]));
    assert_eq!(panel(&sim, P2, 5), plate(&["Player 1", "HP 85 / 85"]));
    assert_eq!(panel(&sim, P2, 7), plate(&["HP 85 / 85", "Space Crystals: 1500"]));
    assert_eq!(panel(&sim, P1, 7), plate(&["Player 2", "HP 85 / 85"]));
    assert_eq!(panel(&sim, P1, 8), plate(&["Neutral", "HP 85 / 85"]), "a neutral plate");
    assert_eq!(panel(&sim, P1, 9), plate(&["HP 85 / 85"]), "on bare ground");
    for viewer in [P1, P2] {
        assert_eq!(
            panel(&sim, viewer, 10),
            content("Space Crystals", &["Neutral", "Space Crystals: 1500"]),
            "uncovered"
        );
    }
}

/// One of the local player's own workers shows what it carries and its AssignedDropOff under its HP and
/// Shields (`factions/colonists/units/drone.md > Assigned Drop-off`); another player sees its owner, HP
/// and Shields only, as for a structure (placeholder reading of). Player 1's Drone (2), with nothing to
/// carry and no drop-off, then carrying 8 Space Crystals for its Egress Node (1) (a saved state edited).
#[test]
fn an_own_worker_shows_what_it_carries_and_where_it_delivers() {
    let t = ScenarioBuilder::new(&vec![".".repeat(16); 8].join("\n"))
        .faction(P1, sc_sim::Faction::Colonists)
        .spawn(ObjectKind::EgressNode, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Drone, Some(P1), SpawnAt::Point(Vec2::new(544.0, 160.0)))
        .start();
    let idle = panel(t.sim(), P1, 2);
    assert_eq!(idle.body, ["Player 1", "HP 30 / 30", "Shields 10 / 10"]);
    let mut state = serde_json::to_value(t.sim()).unwrap();
    let objects = state["objects"].as_array_mut().unwrap();
    let drone = objects.iter_mut().find(|o| o["id"] == 2).unwrap();
    drone["worker"] = serde_json::json!({ "load": 8, "drop_off": 1 });
    let sim: Sim = serde_json::from_value(state).unwrap();
    let loaded = [
        "Player 1",
        "HP 30 / 30",
        "Shields 10 / 10",
        "Carrying 8 Space Crystals",
        "Drop-off: Egress Node",
    ];
    assert_eq!(panel(&sim, P1, 2), content("Drone", &loaded));
    assert_eq!(panel(&sim, P2, 2).body, idle.body, "another player's");
}

/// An Overcharge raises the MaxShields the panel shows by its amount, while it lasts
/// (`factions/colonists/units/shield_battery.md > Overcharge`; `sc_sim::overcharge`): player 1's Drone (1), its 10
/// Shields Overcharged by 50 (a saved state edited: no built-in type casts it yet).
#[test]
fn an_overcharged_unit_shows_its_raised_shields() {
    let t = ScenarioBuilder::new(&vec![".".repeat(16); 8].join("\n"))
        .faction(P1, sc_sim::Faction::Colonists)
        .spawn(ObjectKind::Drone, Some(P1), SpawnAt::Point(Vec2::new(544.0, 160.0)))
        .start();
    assert_eq!(panel(t.sim(), P1, 1).body[2], "Shields 10 / 10");
    let mut state = serde_json::to_value(t.sim()).unwrap();
    let objects = state["objects"].as_array_mut().unwrap();
    let drone = objects.iter_mut().find(|o| o["id"] == 1).unwrap();
    drone["shields"] = serde_json::json!(60.0);
    drone["buffs"] = serde_json::json!([{ "ability": "Overcharge", "until": 640, "max_shields": 50.0 }]);
    let sim: Sim = serde_json::from_value(state).unwrap();
    assert_eq!(panel(&sim, P1, 1).body[2], "Shields 60 / 60");
}

/// `factions/colonists/units/psion.md > Placeholder stats`: a Psion shows its MaxHP of 90 and its MaxShields of 25
/// (player 1's Psion (1), at full health).
#[test]
fn a_psion_shows_90_hp_and_25_shields() {
    let t = ScenarioBuilder::new(&vec![".".repeat(16); 8].join("\n"))
        .faction(P1, sc_sim::Faction::Colonists)
        .spawn(ObjectKind::Psion, Some(P1), SpawnAt::Point(Vec2::new(544.0, 160.0)))
        .start();
    assert_eq!(
        panel(t.sim(), P1, 1).body[..3],
        ["Player 1", "HP 90 / 90", "Shields 25 / 25"][..]
    );
}

/// `factions/gdo/units/artillery_rig.md > Placeholder stats`: an Artillery Rig, mobile or deployed, shows its MaxHP of
/// 500 (player 1's Rig (1) at full health).
#[test]
fn an_artillery_rig_shows_500_hp() {
    for kind in [ObjectKind::ArtilleryRig, ObjectKind::ArtilleryRigDeployed] {
        let t = ScenarioBuilder::new(&vec![".".repeat(16); 8].join("\n"))
            .spawn(kind, Some(P1), SpawnAt::Point(Vec2::new(544.0, 320.0)))
            .start();
        assert_eq!(
            panel(t.sim(), P1, 1).body[..2],
            ["Player 1", "HP 500 / 500"][..],
            "{kind:?}"
        );
    }
}

/// An Agent carrying a Supply says so (`factions/syndicate/units/agent.md > Gathering > Supplies`).
/// Placeholder wording, as for crystals.
#[test]
fn an_own_agent_shows_the_supply_it_carries() {
    let t = ScenarioBuilder::new(&vec![".".repeat(16); 8].join("\n"))
        .faction(P1, sc_sim::Faction::Syndicate)
        .spawn(ObjectKind::Agent, Some(P1), SpawnAt::Point(Vec2::new(544.0, 160.0)))
        .start();
    let mut state = serde_json::to_value(t.sim()).unwrap();
    let objects = state["objects"].as_array_mut().unwrap();
    let agent = objects.iter_mut().find(|o| o["id"] == 1).unwrap();
    agent["worker"] = serde_json::json!({ "load": 1, "resource": "Supplies" });
    let sim: Sim = serde_json::from_value(state).unwrap();
    let body = panel(&sim, P1, 1).body;
    assert_eq!(body.last().map(String::as_str), Some("Carrying 1 Supply"), "{body:?}");
}

/// A Recruit carrying Space Crystals says so, as a Drone does (`factions/cults/units/recruit.md >
/// Gathering`), to its owner only. Placeholder wording.
#[test]
fn an_own_recruit_shows_the_crystals_it_carries() {
    let t = ScenarioBuilder::new(&vec![".".repeat(16); 8].join("\n"))
        .faction(P1, sc_sim::Faction::Cults)
        .spawn(ObjectKind::Recruit, Some(P1), SpawnAt::Point(Vec2::new(544.0, 160.0)))
        .start();
    let idle = panel(t.sim(), P1, 1).body;
    let mut state = serde_json::to_value(t.sim()).unwrap();
    let objects = state["objects"].as_array_mut().unwrap();
    let recruit = objects.iter_mut().find(|o| o["id"] == 1).unwrap();
    recruit["worker"] = serde_json::json!({ "load": 2 });
    let sim: Sim = serde_json::from_value(state).unwrap();
    let body = panel(&sim, P1, 1).body;
    assert_eq!(
        body.last().map(String::as_str),
        Some("Carrying 2 Space Crystals"),
        "{body:?}"
    );
    assert_eq!(body.len(), idle.len() + 1, "{idle:?}");
    let seen = panel(&sim, P2, 1).body;
    assert!(!seen.iter().any(|line| line.starts_with("Carrying")), "{seen:?}");
}

/// An object being warped in shows its new type, and its HP out of its MaxHP now, interpolated
/// (`factions/colonists/economy.md > Warp In > HP/Shields Interpolation`): player 1's Beacon (1) warping in a Robo
/// Portal, 288 of its 640 frames done, has 120 + (600 - 120) × 0.45 = 336 of 336, and Shields 10 + (20 - 10) ×
/// 0.45 = 14.5 of 14.5, shown rounded up. Its owner sees the Warp In in the activity area
/// ([`activity`]); player 2 sees its owner instead.
#[test]
fn a_warp_in_shows_its_new_type_and_its_maximum_so_far() {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(24); 16].join("\n"))
        .spawn(ObjectKind::Beacon, Some(P1), tile(8, 6))
        .start();
    let funds = DebugCommand::SetResources {
        player: P1,
        crystals: 1000,
        supplies: 0,
        alloys: 0,
        essence: 0,
        flux: 0,
    };
    let warp_in = ConstructionCommand::WarpIn {
        kind: ObjectKind::RoboPortal,
        orientation: Default::default(),
    };
    t.debug_at(1, funds);
    t.at(
        1,
        P1,
        Command::Construction {
            objects: vec![ObjectId(1)],
            command: warp_in,
        },
    );
    t.run_until(576);
    let mut own = content("Robo Portal", &["HP 336 / 336", "Shields 15 / 15"]);
    own.activity = vec!["Warping in: Robo Portal 45%".to_string()];
    assert_eq!(panel(t.sim(), P1, 1), own);
    assert_eq!(
        panel(t.sim(), P2, 1),
        content("Robo Portal", &["Player 1", "HP 336 / 336", "Shields 15 / 15"])
    );
}

/// `systems/combat.md > Shields > Display`: an object that has Shields shows them next to the HP line, rounded
/// up as the HP are; one without (a Peacekeeper) shows none. Player 1's Sabre Legionnaire (1), its
/// Shields at 2.25 of 10 (a saved state edited), and player 2's Peacekeeper (2).
#[test]
fn an_object_with_shields_shows_them_under_its_hp() {
    let t = ScenarioBuilder::new(&vec![".".repeat(16); 8].join("\n"))
        .spawn(
            ObjectKind::SabreLegionnaire,
            Some(P1),
            SpawnAt::Point(Vec2::new(160.0, 160.0)),
        )
        .spawn(
            ObjectKind::Peacekeeper,
            Some(P2),
            SpawnAt::Point(Vec2::new(544.0, 160.0)),
        )
        .start();
    let mut state = serde_json::to_value(t.sim()).unwrap();
    let objects = state["objects"].as_array_mut().unwrap();
    let sabre = objects.iter_mut().find(|o| o["id"] == 1).unwrap();
    sabre["shields"] = serde_json::json!(2.25);
    let sim: Sim = serde_json::from_value(state).unwrap();
    assert_eq!(panel(&sim, P1, 1).body, ["Player 1", "HP 80 / 80", "Shields 3 / 15"]);
    assert_eq!(panel(&sim, P1, 2).body, ["Player 2", "HP 75 / 75"]);
}

/// `factions/cults/units/disciple.md > Placeholder stats`. A unit with an energy pool shows it on the
/// line after its HP, rounded down, to every player who sees it (Placeholder, module docs); one without
/// (a Militant) shows none. Player 1's Disciple (1) comes into the game with 50, and after 42 ticks of its 3/128 has
/// 50.98, still "50"; the 43rd makes it 51.
#[test]
fn a_unit_with_an_energy_pool_shows_its_energy_under_its_hp() {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(16); 8].join("\n"))
        .spawn(ObjectKind::Disciple, Some(P1), SpawnAt::Point(Vec2::new(160.0, 160.0)))
        .spawn(ObjectKind::Militant, Some(P2), SpawnAt::Point(Vec2::new(544.0, 160.0)))
        .start();
    let energy = |sim: &Sim| (sim.object(ObjectId(1))).and_then(sc_sim::energy::of);
    assert_eq!(energy(t.sim()), Some((50.0, 200.0)));
    let disciple = ["Player 1", "HP 45 / 45", "Energy 50 / 200"];
    assert_eq!(panel(t.sim(), P1, 1).body, disciple);
    assert_eq!(panel(t.sim(), P2, 1).body, disciple);
    assert_eq!(panel(t.sim(), P1, 2).body, ["Player 2", "HP 45 / 45"]);
    t.run(42);
    assert_eq!(energy(t.sim()), Some((50.0 + 42.0 * 3.0 / 128.0, 200.0)));
    assert_eq!(panel(t.sim(), P1, 1).body[2], "Energy 50 / 200");
    t.run(1);
    assert_eq!(panel(t.sim(), P1, 1).body[2], "Energy 51 / 200");
}

/// A Laser Battery's energy pool is its battery charge (`factions/syndicate/units/laser_battery.md > Battery`):
/// its line reads `Battery 100 / 100`, the Disciple's still `Energy`.
#[test]
fn a_laser_batterys_energy_line_is_its_battery() {
    let t = ScenarioBuilder::new(&vec![".".repeat(16); 8].join("\n"))
        .spawn(
            ObjectKind::LaserBattery,
            Some(P1),
            SpawnAt::Point(Vec2::new(160.0, 160.0)),
        )
        .start();
    assert_eq!(panel(t.sim(), P1, 1).body[2], "Battery 100 / 100");
}

/// The light vehicles' HP shows in their panels (`systems/units.md > Light vehicle relationships`): a Raptor 125, a
/// Seeker 100, an Assault Bike 85, a Lancer 80 HP and 20 Shields, and a Warden 115 HP and 20 Shields.
#[test]
fn the_light_vehicles_show_their_hp_and_a_lancer_its_shields() {
    let t = ScenarioBuilder::new(&vec![".".repeat(16); 8].join("\n"))
        .faction(P1, sc_sim::Faction::Colonists)
        .spawn(ObjectKind::Raptor, Some(P1), SpawnAt::Point(Vec2::new(200.0, 160.0)))
        .spawn(ObjectKind::Seeker, Some(P1), SpawnAt::Point(Vec2::new(300.0, 160.0)))
        .spawn(
            ObjectKind::AssaultBike,
            Some(P1),
            SpawnAt::Point(Vec2::new(400.0, 160.0)),
        )
        .spawn(ObjectKind::Lancer, Some(P1), SpawnAt::Point(Vec2::new(500.0, 160.0)))
        .spawn(ObjectKind::Warden, Some(P1), SpawnAt::Point(Vec2::new(600.0, 160.0)))
        .start();
    let body = |id: u32| panel(t.sim(), P1, id).body;
    assert!(body(1).contains(&"HP 125 / 125".to_string()), "{:?}", body(1));
    assert!(body(2).contains(&"HP 100 / 100".to_string()), "{:?}", body(2));
    assert!(body(3).contains(&"HP 85 / 85".to_string()), "{:?}", body(3));
    let lancer = body(4);
    assert!(lancer.contains(&"HP 80 / 80".to_string()), "{lancer:?}");
    assert!(lancer.contains(&"Shields 20 / 20".to_string()), "{lancer:?}");
    let warden = body(5);
    assert!(warden.contains(&"HP 115 / 115".to_string()), "{warden:?}");
    assert!(warden.contains(&"Shields 20 / 20".to_string()), "{warden:?}");
}
