//! The Industrial Powerplant (`factions/gdo/structures/industrial_powerplant.md`). The Deployment Center constructs it
//! ([`RECIPE`], in its `constructs`), behind Advanced Mechanics, and its power counts in its owner's Power summary as a
//! Generator's does (`crate::economy::power`).

use crate::defs::structures::{Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::units::secs;

/// `factions/gdo/structures/industrial_powerplant.md`: its placeholder stats.
pub(crate) const INDUSTRIAL_POWERPLANT: ObjectDef = ObjectDef {
    kind: ObjectKind::IndustrialPowerplant,
    name: "Industrial Powerplant",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 3 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 4.0,
    max_hp: Some(600.0),
    armor: Armor { point: 1.0 },
    armor_upgrade: super::reinforced(),
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 2,
        power: 60,
        // Counted by `crate::tech`, wherever the Advanced Mechanics is constructed.
        requires: &[ObjectKind::AdvancedMechanics],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/deployment_center.md > Constructs`: the Industrial Powerplant, behind Advanced Mechanics
/// (its own TechPrerequisite). In the Deployment Center's `constructs`.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::IndustrialPowerplant,
    cost: 250,
    frames: secs(30.0),
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block, a producer of Power (+60, three Generators'), and its TechPrerequisite: Advanced
    /// Mechanics. Its Deployment Center entry, 250 Space Crystals and 480 frames, is live.
    #[test]
    fn the_industrial_powerplant_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::IndustrialPowerplant,
            (3, 3),
            SymmetryType::AAAA,
            600.0,
            1.0,
            4.0,
            true,
            2,
            60,
        );
        let generator = ObjectKind::Generator.def().structure.as_ref().unwrap();
        assert_eq!(structure.power, 3 * generator.power, "three Generators' worth");
        assert_eq!(structure.requires, [ObjectKind::AdvancedMechanics]);
        assert!(structure.production.is_none() && structure.constructs.is_empty());
        let recipe = Recipe {
            kind: ObjectKind::IndustrialPowerplant,
            cost: 250,
            frames: 960,
            requires: &[],
            supplies: 0,
            flux: 0,
            alloys: 0,
            essence: 0,
        };
        assert_eq!(RECIPE, recipe);
        let dc = ObjectKind::DeploymentCenter.def().structure.as_ref().unwrap();
        assert!(dc.constructs.contains(&RECIPE), "the Deployment Center constructs it");
    }
}
