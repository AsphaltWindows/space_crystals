//! Buildings that hold units, where a test needs the sim's inside: the mark Eject All leaves on a unit inside
//! (`Held::leaving`), and an Armory set to its last HP, so that it goes in the tick a unit goes in. (An Armory under
//! construction, which no Enter gets into, is `tests/holding/entering.rs`'s, on a site its Recruits build.)

use glam::Vec2;

use crate::command::{Command, HoldCommand, PlayerCommand};
use crate::defs::ObjectKind;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::orders::OrderKind;
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::{Tick, TilePos};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const ARMORY: ObjectId = ObjectId(1);
const RECRUIT: ObjectId = ObjectId(2);

/// Player 1's Armory (1) on tiles (12, 10) to (14, 11) of a 30 × 22 map, unturned: its entrance, B, faces east at
/// x = 960, its entry path's spot at (960, 704). A Recruit (2) of player 1's stands east of it.
fn base() -> TestSim {
    let mut t = ScenarioBuilder::new(&"..............................\n".repeat(22))
        .faction(P1, Faction::Cults)
        .spawn(ObjectKind::Armory, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Recruit, P1, Vec2::new(1100.0, 704.0));
    t.run_until(1);
    t
}

fn enter() -> PlayerCommand {
    let command = Command::Order {
        units: vec![RECRUIT],
        kind: OrderKind::Enter(ARMORY),
        queue: false,
    };
    PlayerCommand { player: P1, command }
}

/// The mark Eject All leaves on a unit inside (`Held::leaving`, the tick it is ready to leave from) is part of the
/// state, hashed and saved only while set: a game that never ejects hashes and saves as it did before the mark
/// existed.
#[test]
fn the_eject_mark_is_hashed_and_saved_only_while_set() {
    let mut t = base();
    t.at(2, P1, enter().command);
    t.run(120);
    assert_eq!(t.sim().held_in(ARMORY).len(), 1, "the Recruit is inside");
    assert_eq!((t.sim().room(ARMORY), t.sim().room(RECRUIT)), (9, 0));
    let unmarked = t.sim().state_hash();
    let json = serde_json::to_value(t.sim()).unwrap();
    assert!(json["held"][0].get("leaving").is_none(), "{}", json["held"][0]);
    let mut sim = t.sim().clone();
    sim.apply_holding(&[ARMORY], HoldCommand::EjectAll);
    assert_eq!(sim.held[&RECRUIT].leaving, Some(sim.tick()));
    assert_ne!(sim.state_hash(), unmarked);
    let json = serde_json::to_value(&sim).unwrap();
    assert_eq!(json["held"][0]["leaving"], sim.tick());
    let loaded: crate::sim::Sim = serde_json::from_value(json).unwrap();
    assert_eq!(loaded.state_hash(), sim.state_hash());
    sim.held.get_mut(&RECRUIT).unwrap().leaving = None;
    assert_eq!(sim.state_hash(), unmarked);
}

/// Player 2's Militant, in [`race`].
const RAIDER: ObjectId = ObjectId(3);

/// [`base`]'s Armory on its last HP, with player 2's Militant (3) south of it: the Recruit is ordered in at
/// `enter_at`, the Militant to attack the Armory at `attack_at`, and the game runs until the Armory is gone, its
/// invariants checked after every tick. At the end of tick `spend`, if one is given, the Recruit has a repath fewer
/// left, as one that met an obstacle on its way. Returns the game, the tick the Recruit went in, if it did, and the
/// tick the Armory went.
fn race(enter_at: Tick, attack_at: Tick, spend: Option<Tick>) -> (TestSim, Option<Tick>, Tick) {
    let mut t = ScenarioBuilder::new(&"..............................\n".repeat(22))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::Armory, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .start();
    t.without_auto_targeting()
        .spawn_unit_at(1, ObjectKind::Recruit, P1, Vec2::new(1100.0, 704.0))
        .spawn_unit_at(1, ObjectKind::Militant, P2, Vec2::new(864.0, 820.0));
    t.run_until(1);
    t.sim_mut().object_mut(ARMORY).expect("the Armory").hp = Some(0.5);
    // The checks start again from the Armory on its last HP.
    t.check_invariants(true);
    t.at(enter_at, P1, enter().command);
    t.order_at(attack_at, P2, &[RAIDER], OrderKind::Attack(ARMORY), false);
    while t.sim().object(ARMORY).is_some() {
        assert!(t.sim().tick() < 300, "the Militant destroys the Armory");
        if spend == Some(t.sim().tick()) {
            let recruit = t.sim_mut().object_mut(RECRUIT).expect("on the map");
            recruit.mover.as_mut().expect("a mover").repaths_left -= 1;
            t.check_invariants(true);
        }
        t.step();
    }
    let entered = (t.events().iter())
        .find_map(|&(at, ref e)| matches!(e, SimEvent::EnteredBuilding { unit: RECRUIT, .. }).then_some(at));
    let gone = t.sim().tick();
    (t, entered, gone)
}

/// A unit that goes into a building in the tick the building is destroyed (the Enter is taken right after 5a, the
/// destruction in 5e) is evacuated onto its footprint in that tick (`factions/cults/economy.md > Cults Building
/// Mechanics > Evacuation on Destruction`): on the map a tick earlier at the entrance, it is put on a tile of the
/// footprint without a step of the movement, its mover reset with every repath back, which the movement invariants
/// allow (`docs/movement.md > 8`, I5 and I6).
#[test]
fn a_unit_that_goes_in_as_its_building_is_destroyed_is_evacuated_in_the_same_tick() {
    // How long each takes from its order: the Recruit's walk in, alone, and the Militant's attack, alone.
    let walk = race(2, 150, None).1.expect("the Recruit goes in") - 2;
    let attack = race(250, 2, None).2 - 2;
    let (enter_at, attack_at) = if walk < attack {
        (2 + attack - walk, 2)
    } else {
        (2, 2 + walk - attack)
    };
    let (t, entered, gone) = race(enter_at, attack_at, Some(enter_at + walk - 1));
    assert_eq!(entered, Some(gone), "it went in in the tick the Armory went");
    let evacuated = (t.events().iter()).any(|&(at, ref e)| {
        at == gone
            && matches!(
                e,
                SimEvent::Evacuated {
                    unit: RECRUIT,
                    building: ARMORY
                }
            )
    });
    assert!(evacuated, "and came out in it");
    let pos = t.sim().object(RECRUIT).expect("on the map").pos;
    assert!(
        (768.0..=960.0).contains(&pos.x) && (640.0..=768.0).contains(&pos.y),
        "on the footprint: {pos}"
    );
}
