//! What may be placed (`core/arena.md > Setup`, What can be placed): a unit, or a structure that fights. Each faction's
//! structures are listed by kind, so that a new structure must be placed in or out on purpose.

use super::*;
use sc_sim::Category;
use std::collections::BTreeSet;

/// The structures that may be placed: a weapon of their own, occupants that fire from inside, or an energy structure
/// that acts on units in a fight.
const IN: &[&str] = &[
    // GDO
    "Bunker",
    "MissileTurret",
    // Syndicate
    "LaserTurret",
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
    // Placeholder (Q0302): it heals infantry in a fight but is none of the design's three kinds of defensive structure.
    "FirstAidTent",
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
    "NullChamber",
    "OpticsLab",
    "OrbitalCommand",
    "Tunnel",
    "Vault",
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

#[test]
fn every_unit_may_be_placed_and_a_resource_may_not() {
    for &kind in ObjectKind::ALL {
        match kind.def().category {
            Category::Unit => assert!(arena::placeable(kind), "{kind:?}"),
            Category::Resource => assert!(!arena::placeable(kind), "{kind:?}"),
            _ => {}
        }
    }
}
