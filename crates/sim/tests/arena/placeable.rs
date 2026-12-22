//! What may be placed (`core/arena.md > Setup`, What can be placed): a unit, a structure that fights, or a Tunnel and
//! the expansions that serve its Network. Each faction's structures are listed by kind, so that a new structure must be
//! placed in or out on purpose.

use super::*;
use sc_sim::Category;
use std::collections::BTreeSet;

/// The structures that may be placed: a weapon of their own, occupants that fire from inside, a healing area, an
/// energy structure that acts on units in a fight, or the Tunnel with its Network's Null Chamber and Vault.
const IN: &[&str] = &[
    // GDO
    "Bunker",
    "FirstAidTent",
    "MissileTurret",
    // Syndicate
    "LaserTurret",
    "NullChamber",
    "Tunnel",
    "Vault",
    // Cults
    "Garrison",
    "Shrine",
    // Colonists
    "PlasmaTurret",
    "Skysling",
];

/// The structures that may not.
const OUT: &[&str] = &[
    // GDO
    "AdvancedMechanics",
    "Airfield",
    "Arsenal",
    "Barracks",
    "CareerCampus",
    "DefenseSystem",
    "DeploymentCenter",
    "ExtractionFacility",
    "ExtractionPlate",
    "Factory",
    "Generator",
    "IndustrialPowerplant",
    "Outpost",
    "PropulsionLabs",
    "RadarStation",
    "SupplyTower",
    // Syndicate
    "AerospaceAssembly",
    "ChemicalPlant",
    "Forge",
    "Hideout",
    "OpticsLab",
    "OrbitalCommand",
    "VehicleAssembly",
    // Cults
    "Airstrip",
    "Altar",
    "Armory",
    "Cathedral",
    "GreasePit",
    "Gunworks",
    "Junkyard",
    "RecruitmentHall",
    "ScrapHangar",
    "Storage",
    "Temple",
    // Colonists
    "Beacon",
    "BioPortal",
    "EgressNode",
    "ExophysicsEngine",
    "FusionCore",
    "HeavyPortal",
    "NavigationSpire",
    "PsionicAmplifier",
    "RelayArray",
    "RoboPortal",
    "StarPortal",
    "StructuralAnalyzer",
];

#[test]
fn each_factions_structures_are_placed_in_or_out_on_purpose() {
    let listed: BTreeSet<&str> = IN.iter().chain(OUT).copied().collect();
    assert_eq!(listed.len(), IN.len() + OUT.len(), "a kind listed twice");
    let mut missing = Vec::new();
    for &kind in ObjectKind::ALL {
        let def = kind.def();
        if def.category != Category::Structure || def.faction.is_none() {
            continue;
        }
        let name = format!("{kind:?}");
        if !listed.contains(name.as_str()) {
            missing.push(format!(
                "{:?} {name} placeable={}",
                def.faction.unwrap(),
                arena::placeable(kind)
            ));
            continue;
        }
        assert_eq!(arena::placeable(kind), IN.contains(&name.as_str()), "{name}");
    }
    assert!(missing.is_empty(), "not listed:\n{}", missing.join("\n"));
}

/// Every unit may be placed but a drone on its operator's leash, and every mine; a resource may not.
#[test]
fn every_unit_but_a_leashed_drone_and_every_mine_may_be_placed_and_a_resource_may_not() {
    for &kind in ObjectKind::ALL {
        let def = kind.def();
        match def.category {
            Category::Unit => {
                let leashed = def.unit.as_ref().is_some_and(|unit| unit.tether.is_some());
                assert_eq!(arena::placeable(kind), !leashed, "{kind:?}");
            }
            Category::Mine => assert!(arena::placeable(kind), "{kind:?}"),
            Category::Resource => assert!(!arena::placeable(kind), "{kind:?}"),
            _ => {}
        }
    }
    assert!(!arena::placeable(ObjectKind::OperatorDrone));
    assert!(arena::placeable(ObjectKind::DroneOperator));
    assert!(arena::placeable(ObjectKind::Mine));
}

/// `core/arena.md > Setup`, What can be placed: a First Aid Tent heals infantry in a fight: a wounded Peacekeeper
/// within 3 grid units of it regains HP once its enemy is gone.
#[test]
fn a_wounded_peacekeeper_beside_a_first_aid_tent_regains_hp() {
    let mut t = started(fight(
        side(
            Faction::Gdo,
            vec![
                structure(ObjectKind::FirstAidTent, 20, 20),
                unit(ObjectKind::Peacekeeper, 23.0 * 64.0, 21.0 * 64.0),
            ],
        ),
        side(
            Faction::Gdo,
            vec![unit(ObjectKind::Peacekeeper, 21.0 * 64.0 + 32.0, 24.0 * 64.0)],
        ),
    ));
    let own = |t: &TestSim| {
        let o = t
            .sim()
            .objects()
            .find(|o| o.kind == ObjectKind::Peacekeeper && o.owner == Some(P1));
        o.unwrap().hp.unwrap()
    };
    let enemy = t.sim().objects().find(|o| o.owner == Some(P2)).unwrap().id;
    let full = own(&t);
    t.debug_at(40, sc_sim::DebugCommand::Remove { id: enemy });
    t.run_until(40);
    let wounded = own(&t);
    assert!(wounded < full, "the enemy hurt it: {wounded} of {full}");
    t.run(160);
    assert!(own(&t) > wounded, "healed from {wounded} to {}", own(&t));
}

/// `core/arena.md > Vision and energy`: a mine placed alone stays hidden from the other side with full vision, and is
/// seen with a detector of that side beside it.
#[test]
fn a_mine_placed_alone_is_hidden_from_the_other_side_without_detection_and_seen_with_it() {
    let hidden = |extra: Vec<ArenaObject>| {
        let t = started(fight(
            side(Faction::Gdo, extra),
            side(Faction::Gdo, vec![unit(ObjectKind::Mine, 3500.0, 3500.0)]),
        ));
        let mine = of_kind(t.sim(), ObjectKind::Mine);
        t.sim().hidden_from(mine, P1)
    };
    assert!(hidden(vec![unit(ObjectKind::Peacekeeper, 500.0, 500.0)]), "no detector");
    assert!(
        !hidden(vec![structure(ObjectKind::MissileTurret, 50, 50)]),
        "a Missile Turret beside it"
    );
}
