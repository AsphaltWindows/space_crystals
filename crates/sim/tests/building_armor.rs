//! Every faction's buildings at their design's PointArmor (FullArmor follows from it and the shape's area:
//! `systems/units.md > FullArmor`). The Syndicate's expansions have a placeholder of their own
//! (`factions/syndicate/structures/README.md > Tunnel Expansions > High armor underground`). It reads the defs only
//! (`ObjectKind::ALL`, `ObjectKind::def`); a map resource (`Category::Resource`) is no building.

use sc_sim::{Category, Footprint, ObjectKind};

/// The PointArmor n that expansions have, the placeholder of `factions/syndicate/structures/README.md > High armor
/// underground`.
const EXPANSION_POINT_ARMOR: f32 = 6.0;

/// Every building: its kind, its size in grid squares, and whether it is an underground expansion.
fn buildings() -> Vec<(ObjectKind, u32, bool)> {
    let structures = ObjectKind::ALL
        .iter()
        .copied()
        .filter(|k| k.def().category == Category::Structure);
    structures
        .map(|kind| {
            let def = kind.def();
            let Footprint::Tiles { w, h } = def.footprint else {
                panic!("{kind:?}: a structure has a tile footprint");
            };
            let underground = def.structure.as_ref().is_some_and(|s| s.underground);
            (kind, w * h, underground)
        })
        .collect()
}

/// The registry's buildings are the 57 of the design: the GDO's nineteen, the Colonists', the Syndicate's and the
/// Cults' thirteen.
#[test]
fn the_registry_has_the_57_buildings() {
    let all = buildings();
    let mut kinds: Vec<ObjectKind> = all.iter().map(|b| b.0).collect();
    kinds.sort_by_key(|k| k.def().name);
    let expected = [
        ObjectKind::AdvancedMechanics,
        ObjectKind::AerospaceAssembly,
        ObjectKind::Airfield,
        ObjectKind::Airstrip,
        ObjectKind::Altar,
        ObjectKind::Armory,
        ObjectKind::Arsenal,
        ObjectKind::Barracks,
        ObjectKind::Beacon,
        ObjectKind::BioPortal,
        ObjectKind::Bunker,
        ObjectKind::CareerCampus,
        ObjectKind::Cathedral,
        ObjectKind::ChemicalPlant,
        ObjectKind::DefenseSystem,
        ObjectKind::DeploymentCenter,
        ObjectKind::EgressNode,
        ObjectKind::ExophysicsEngine,
        ObjectKind::ExtractionFacility,
        ObjectKind::ExtractionPlate,
        ObjectKind::Factory,
        ObjectKind::FirstAidTent,
        ObjectKind::Forge,
        ObjectKind::FusionCore,
        ObjectKind::Garrison,
        ObjectKind::Generator,
        ObjectKind::GreasePit,
        ObjectKind::Gunworks,
        ObjectKind::HeavyPortal,
        ObjectKind::Hideout,
        ObjectKind::IndustrialPowerplant,
        ObjectKind::Junkyard,
        ObjectKind::LaserTurret,
        ObjectKind::MissileTurret,
        ObjectKind::NavigationSpire,
        ObjectKind::NullChamber,
        ObjectKind::OpticsLab,
        ObjectKind::OrbitalCommand,
        ObjectKind::Outpost,
        ObjectKind::PlasmaTurret,
        ObjectKind::PropulsionLabs,
        ObjectKind::PsionicAmplifier,
        ObjectKind::RadarStation,
        ObjectKind::RecruitmentHall,
        ObjectKind::RelayArray,
        ObjectKind::RoboPortal,
        ObjectKind::ScrapHangar,
        ObjectKind::Shrine,
        ObjectKind::Skysling,
        ObjectKind::StarPortal,
        ObjectKind::Storage,
        ObjectKind::StructuralAnalyzer,
        ObjectKind::SupplyTower,
        ObjectKind::Temple,
        ObjectKind::Tunnel,
        ObjectKind::Vault,
        ObjectKind::VehicleAssembly,
    ];
    assert_eq!(kinds, expected, "the 57 buildings");
}

/// Each of the GDO's nineteen buildings has its design's PointArmor, in the registry's order: 1 but the Extraction
/// Plate (`factions/gdo/economy.md`), the Missile Turret (`factions/gdo/structures/missile_turret.md`), the Outpost
/// (`factions/gdo/structures/outpost.md`) and the Bunker (`factions/gdo/structures/bunker.md`), 2.
#[test]
fn the_gdo_buildings_have_their_point_armor() {
    let rows = [
        (ObjectKind::DeploymentCenter, 1.0),
        (ObjectKind::Generator, 1.0),
        (ObjectKind::Barracks, 1.0),
        (ObjectKind::ExtractionFacility, 1.0),
        (ObjectKind::ExtractionPlate, 2.0),
        (ObjectKind::CareerCampus, 1.0),
        (ObjectKind::Arsenal, 1.0),
        (ObjectKind::Factory, 1.0),
        (ObjectKind::Airfield, 1.0),
        (ObjectKind::AdvancedMechanics, 1.0),
        (ObjectKind::PropulsionLabs, 1.0),
        (ObjectKind::IndustrialPowerplant, 1.0),
        (ObjectKind::RadarStation, 1.0),
        (ObjectKind::DefenseSystem, 1.0),
        (ObjectKind::MissileTurret, 2.0),
        (ObjectKind::Outpost, 2.0),
        (ObjectKind::Bunker, 2.0),
        (ObjectKind::FirstAidTent, 1.0),
        (ObjectKind::SupplyTower, 1.0),
    ];
    let gdo: Vec<(ObjectKind, f32)> = (buildings().into_iter())
        .filter(|&(kind, _, _)| kind.def().faction == Some(sc_sim::Faction::Gdo))
        .map(|(kind, _, _)| (kind, kind.def().armor.point))
        .collect();
    assert_eq!(gdo, rows, "every GDO building, in the registry's order");
}

/// Each of the Cults' thirteen buildings has its design file's PointArmor, in the registry's order: 1 but the Garrison
/// (`factions/cults/structures/garrison.md`), 2.
#[test]
fn the_cults_buildings_have_their_point_armor() {
    let rows = [
        (ObjectKind::RecruitmentHall, 1.0),
        (ObjectKind::Storage, 1.0),
        (ObjectKind::Armory, 1.0),
        (ObjectKind::Gunworks, 1.0),
        (ObjectKind::Garrison, 2.0),
        (ObjectKind::Junkyard, 1.0),
        (ObjectKind::GreasePit, 1.0),
        (ObjectKind::Airstrip, 1.0),
        (ObjectKind::ScrapHangar, 1.0),
        (ObjectKind::Altar, 1.0),
        (ObjectKind::Temple, 1.0),
        (ObjectKind::Cathedral, 1.0),
        (ObjectKind::Shrine, 1.0),
    ];
    let cults: Vec<(ObjectKind, f32)> = (buildings().into_iter())
        .filter(|&(kind, _, _)| kind.def().faction == Some(sc_sim::Faction::Cults))
        .map(|(kind, _, _)| (kind, kind.def().armor.point))
        .collect();
    assert_eq!(cults, rows, "every Cults building, in the registry's order");
}

/// A structure with a pop-up form has two PointArmors (`factions/syndicate/structures/laser_turret.md`), the
/// underground one the expansions' placeholder. The Laser Turret alone has one.
#[test]
fn a_popup_has_a_point_armor_in_both_forms() {
    let popups: Vec<(ObjectKind, u32, sc_sim::defs::Armor)> = (buildings().into_iter())
        .filter_map(|(kind, squares, _)| Some((kind, squares, sc_sim::popup::def_of(kind)?.lowered_armor)))
        .collect();
    for &(kind, _, lowered) in &popups {
        assert_eq!(lowered.point, EXPANSION_POINT_ARMOR, "{kind:?} underground");
    }
    let kinds: Vec<ObjectKind> = popups.iter().map(|p| p.0).collect();
    assert_eq!(kinds, [ObjectKind::LaserTurret]);
    assert_eq!(ObjectKind::LaserTurret.def().armor.point, 1.0);
}

/// `factions/syndicate/structures/README.md > High armor underground`: every underground expansion has the
/// placeholder's PointArmor 6: the Hideout, the Optics Lab, the Chemical Plant, the Vault, the Vehicle Assembly, the
/// Forge, the Null Chamber, the Aerospace Assembly and the Orbital Command.
#[test]
fn every_expansion_has_point_armor_six() {
    let expansions: Vec<(ObjectKind, f32)> = (buildings().into_iter())
        .filter(|&(_, _, underground)| underground)
        .map(|(kind, _, _)| (kind, kind.def().armor.point))
        .collect();
    assert!(!expansions.is_empty());
    for &(kind, point) in &expansions {
        assert_eq!(point, EXPANSION_POINT_ARMOR, "{kind:?}");
    }
    let expected = [
        (ObjectKind::Hideout, 6.0),
        (ObjectKind::OpticsLab, 6.0),
        (ObjectKind::ChemicalPlant, 6.0),
        (ObjectKind::Vault, 6.0),
        (ObjectKind::VehicleAssembly, 6.0),
        (ObjectKind::Forge, 6.0),
        (ObjectKind::NullChamber, 6.0),
        (ObjectKind::AerospaceAssembly, 6.0),
        (ObjectKind::OrbitalCommand, 6.0),
    ];
    assert_eq!(expansions, expected);
}
