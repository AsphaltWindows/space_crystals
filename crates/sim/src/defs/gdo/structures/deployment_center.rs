//! The Deployment Center — `factions/gdo/structures/deployment_center.md`.

use super::{
    advanced_mechanics, airfield, defense_system, factory, industrial_powerplant, propulsion_labs, radar_station,
    supply_tower,
};
use crate::defs::structures::{Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::units::secs;

/// `factions/gdo/structures/deployment_center.md`.
pub(crate) const DEPLOYMENT_CENTER: ObjectDef = ObjectDef {
    kind: ObjectKind::DeploymentCenter,
    name: "Deployment Center",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 4, h: 4 },
    selectable: true,
    destructible: true,
    groupable: false,
    sight_range: 6.0,
    max_hp: Some(1000.0),
    armor: Armor { point: 1.0 },
    armor_upgrade: super::reinforced(),
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 12,
        power: 30,
        // `factions/gdo/structures/README.md > GDOBuildArea`.
        seeds_build_area: true,
        constructs: &[
            Recipe {
                kind: ObjectKind::Generator,
                cost: 100,
                frames: secs(15.0),
                requires: &[],
                supplies: 0,
                flux: 0,
                alloys: 0,
                essence: 0,
            },
            Recipe {
                kind: ObjectKind::Barracks,
                cost: 200,
                frames: secs(10.0),
                requires: &[],
                supplies: 0,
                flux: 0,
                alloys: 0,
                essence: 0,
            },
            Recipe {
                kind: ObjectKind::ExtractionFacility,
                cost: 200,
                frames: secs(20.0),
                requires: &[],
                supplies: 0,
                flux: 0,
                alloys: 0,
                essence: 0,
            },
            supply_tower::RECIPE,
            Recipe {
                kind: ObjectKind::Arsenal,
                cost: 150,
                frames: secs(20.0),
                requires: &[],
                supplies: 0,
                flux: 0,
                alloys: 0,
                essence: 0,
            },
            Recipe {
                kind: ObjectKind::CareerCampus,
                cost: 150,
                frames: secs(20.0),
                requires: &[],
                supplies: 0,
                flux: 0,
                alloys: 0,
                essence: 0,
            },
            factory::RECIPE,
            radar_station::RECIPE,
            advanced_mechanics::RECIPE,
            airfield::RECIPE,
            propulsion_labs::RECIPE,
            industrial_powerplant::RECIPE,
            defense_system::RECIPE,
        ],
        requires: &[],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The stat block, and `> Constructs`: the twelve buildings in the game with each one's cost and time, in the
    /// design's order, the Arsenal and the Career Campus requiring a Barracks (each its own TechPrerequisite, which
    /// `tech::recipe_requires` adds to its entry's), the Radar Station a Generator, the Defense System a Radar
    /// Station and an Arsenal, the Factory a Barracks, Advanced Mechanics a Factory and the Industrial
    /// Powerplant Advanced Mechanics, the Airfield Advanced Mechanics, Propulsion Labs an
    /// Airfield, and the Supply Tower a Radar Station. It, the Extraction Facility
    /// (`factions/gdo/economy.md > ExtractionFacility > Constructs`) and the Defense System are the three
    /// constructors.
    #[test]
    fn the_deployment_center_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::DeploymentCenter,
            (4, 4),
            SymmetryType::AAAA,
            1000.0,
            1.0,
            6.0,
            false,
            12,
            30,
        );
        let recipe = |kind, cost, frames| Recipe {
            kind,
            cost,
            frames,
            requires: &[],
            supplies: 0,
            flux: 0,
            alloys: 0,
            essence: 0,
        };
        assert_eq!(
            structure.constructs,
            [
                recipe(ObjectKind::Generator, 100, 480),
                recipe(ObjectKind::Barracks, 200, 320),
                recipe(ObjectKind::ExtractionFacility, 200, 640),
                recipe(ObjectKind::SupplyTower, 150, 640),
                recipe(ObjectKind::Arsenal, 150, 640),
                recipe(ObjectKind::CareerCampus, 150, 640),
                recipe(ObjectKind::Factory, 250, 960),
                recipe(ObjectKind::RadarStation, 150, 640),
                recipe(ObjectKind::AdvancedMechanics, 200, 800),
                recipe(ObjectKind::Airfield, 250, 960),
                recipe(ObjectKind::PropulsionLabs, 200, 800),
                recipe(ObjectKind::IndustrialPowerplant, 250, 960),
                recipe(ObjectKind::DefenseSystem, 150, 640),
            ]
        );
        let requires = |i: usize| crate::tech::recipe_requires(&structure.constructs[i]).collect::<Vec<_>>();
        assert_eq!(requires(3), [ObjectKind::RadarStation]);
        for needs_barracks in 4..7 {
            assert_eq!(requires(needs_barracks), [ObjectKind::Barracks]);
        }
        assert_eq!(requires(7), [ObjectKind::Generator]);
        assert_eq!(requires(8), [ObjectKind::Factory]);
        assert_eq!(requires(9), [ObjectKind::AdvancedMechanics]);
        assert_eq!(requires(10), [ObjectKind::Airfield]);
        assert_eq!(requires(11), [ObjectKind::AdvancedMechanics]);
        assert_eq!(requires(12), [ObjectKind::RadarStation, ObjectKind::Arsenal]);
        for &kind in ObjectKind::ALL {
            let constructs = kind.def().structure.as_ref().is_some_and(|s| !s.constructs.is_empty());
            let constructor = matches!(
                kind,
                ObjectKind::DeploymentCenter | ObjectKind::ExtractionFacility | ObjectKind::DefenseSystem
            );
            assert_eq!(constructs, constructor, "{kind:?}");
        }
    }
}
