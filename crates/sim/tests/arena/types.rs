//! The types: a start through JSON and back, and a scenario from before.

use super::*;
use sc_sim::augmentation::Augmentation;
use sc_sim::object::Rotation;
use sc_sim::{ArenaOccupant, BuildingOrientation, Tech, scenarios};

fn full_start() -> ArenaStart {
    let mut bunker = structure(ObjectKind::Bunker, 10, 12);
    bunker.orientation = BuildingOrientation::default();
    bunker.occupants = vec![ArenaOccupant {
        kind: ObjectKind::Peacekeeper,
        energy: Some(5),
        augmentation: Augmentation {
            constitution: true,
            metabolism: true,
        },
    }];
    let mut caster = unit(ObjectKind::Disciple, 200.0, 300.0);
    caster.facing = Rotation::R270;
    caster.energy = Some(200);
    caster.augmentation = Augmentation {
        constitution: true,
        metabolism: false,
    };
    let mut one = side(Faction::Cults, vec![caster, bunker]);
    one.techs = [Tech::EnhancedConstitutionL1, Tech::MissileWeaponsL1].into();
    let mut tunnel = structure(ObjectKind::Tunnel, 30, 12);
    tunnel.tier = Some(2);
    tunnel.occupants = vec![ArenaOccupant {
        kind: ObjectKind::AssaultBike,
        energy: None,
        augmentation: Augmentation::default(),
    }];
    ArenaStart {
        sides: vec![one, side(Faction::Syndicate, vec![tunnel])],
    }
}

#[test]
fn a_start_with_every_field_set_survives_json() {
    let start = full_start();
    let json = serde_json::to_string(&start).unwrap();
    let back: ArenaStart = serde_json::from_str(&json).unwrap();
    assert_eq!(back, start);

    let scenario = Scenario::arena(arena::ground(), start);
    let json = serde_json::to_string(&scenario).unwrap();
    let back: Scenario = serde_json::from_str(&json).unwrap();
    assert_eq!(back, scenario);
}

#[test]
fn defaults_are_left_out_and_unknown_fields_refused() {
    let json = serde_json::to_value(unit(ObjectKind::Rocketman, 1.0, 2.0)).unwrap();
    let keys: Vec<&String> = json.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["at", "kind"], "{json}");

    let mut bad = serde_json::to_value(full_start()).unwrap();
    bad["sides"][0]["extra"] = true.into();
    assert!(serde_json::from_value::<ArenaStart>(bad).is_err());
}

/// An old scenario file has no `arena`, and loads as a game without one; a game without one writes none.
#[test]
fn a_scenario_from_before_still_loads() {
    let scenario = scenarios::dev_skirmish();
    assert_eq!(scenario.arena, None);
    let mut json = serde_json::to_value(&scenario).unwrap();
    assert!(json.get("arena").is_none(), "left out while None");
    json.as_object_mut().unwrap().remove("arena");
    let back: Scenario = serde_json::from_value(json).unwrap();
    assert_eq!(back, scenario);
}
