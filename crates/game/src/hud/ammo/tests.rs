//! The ammo line and the portrait pips: the owner's, for units with ammo only.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Command, Faction, ObjectId, OrderKind, SpawnAt};

use super::*;
use crate::fog::Sight;
use crate::selection::{GroupType, Selection};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const SPECTER: ObjectId = ObjectId(1);
const HORNET: ObjectId = ObjectId(2);
const ENEMY_HORNET: ObjectId = ObjectId(3);
const PEACEKEEPER: ObjectId = ObjectId(4);

/// Player 1's Specter, Hornet and Peacekeeper and player 2's Hornet, side by side in plain sight.
fn scenario() -> sc_sim::Scenario {
    let at = |x: f32| SpawnAt::Point(Vec2::new(x, 200.0));
    ScenarioBuilder::new(&vec![".".repeat(16); 8].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::Specter, Some(P1), at(100.0))
        .spawn(ObjectKind::Hornet, Some(P1), at(160.0))
        .spawn(ObjectKind::Hornet, Some(P2), at(220.0))
        .spawn(ObjectKind::Peacekeeper, Some(P1), at(280.0))
        .build()
}

fn sim() -> Sim {
    Sim::new(&scenario())
}

/// The same game run to the tick the Specter has dropped its bomb on the ground.
fn bombed() -> Sim {
    let mut t = TestSim::new(scenario());
    let order = Command::Order {
        units: vec![SPECTER],
        kind: OrderKind::AttackGround(Vec2::new(300.0, 300.0)),
        queue: false,
    };
    t.at(2, P1, order);
    while t
        .sim()
        .object(SPECTER)
        .and_then(|o| o.aircraft)
        .is_some_and(|a| a.ammo > 0)
    {
        assert!(t.sim().tick() < 1000, "it drops its bomb");
        t.step();
    }
    t.sim().clone()
}

fn body(sim: &Sim, id: ObjectId, kind: ObjectKind) -> Vec<String> {
    let selection = Selection::new([(id, GroupType::from(kind))]);
    let sight = Sight::new(sim, P1, true);
    super::super::info_panel::info_text(sim, &sight, &selection)
        .unwrap()
        .body
}

/// A full Specter reads `Bomb: 1/1`, and `Unarmed` once its bomb is gone; an enemy's Hornet shows no ammo line, nor
/// does a Peacekeeper, which carries none.
#[test]
fn the_ammo_line_is_the_owners_and_reads_unarmed_when_empty() {
    let sim = sim();
    assert!(body(&sim, SPECTER, ObjectKind::Specter).contains(&"Bomb: 1/1".to_string()));
    assert!(body(&sim, HORNET, ObjectKind::Hornet).contains(&"Missiles: 5/5".to_string()));
    let sim = bombed();
    assert!(body(&sim, SPECTER, ObjectKind::Specter).contains(&"Unarmed".to_string()));
    let ammo_free = |lines: Vec<String>| lines.iter().all(|l| !l.contains('/') || l.starts_with("HP"));
    assert!(ammo_free(body(&sim, ENEMY_HORNET, ObjectKind::Hornet)), "an enemy's");
    assert!(ammo_free(body(&sim, PEACEKEEPER, ObjectKind::Peacekeeper)), "no ammo");
}

/// On a multi-selection's squares, each of the owner's units with ammo has its rounds, the others none.
#[test]
fn the_portraits_of_a_multi_selection_carry_the_owners_ammo() {
    let sim = bombed();
    let selection = Selection::new([
        (SPECTER, GroupType::from(ObjectKind::Specter)),
        (HORNET, GroupType::from(ObjectKind::Hornet)),
        (ENEMY_HORNET, GroupType::from(ObjectKind::Hornet)),
        (PEACEKEEPER, GroupType::from(ObjectKind::Peacekeeper)),
    ]);
    let cells = super::super::selection_panel::portraits(&selection, 10);
    let ammo = portrait_ammo(&cells, &sim, P1);
    let of = |id: ObjectId| {
        let at = cells
            .iter()
            .position(|c| matches!(c, PortraitCell::Object { id: i, .. } if *i == id));
        ammo[at.unwrap()]
    };
    assert_eq!(of(SPECTER), Some((0, 1)));
    assert_eq!(of(HORNET), Some((5, 5)));
    assert_eq!(of(ENEMY_HORNET), None);
    assert_eq!(of(PEACEKEEPER), None);
}
