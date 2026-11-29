//! Advanced Mechanics (`factions/gdo/structures/advanced_mechanics.md`). The Deployment Center constructs it
//! ([`RECIPE`], in its `constructs`), behind a Factory; it is the TechPrerequisite of the Industrial Powerplant, and of
//! the Factory's Prospector and Artillery Rig (`crate::defs::PLANNED_RECIPES`). It has no panel.

use crate::defs::structures::{Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/gdo/structures/advanced_mechanics.md`: its placeholder stats.
pub(crate) const ADVANCED_MECHANICS: ObjectDef = ObjectDef {
    kind: ObjectKind::AdvancedMechanics,
    name: "Advanced Mechanics",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 4.0,
    max_hp: Some(350.0),
    armor: Armor { point: 1.0, full: 4.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 2,
        power: -20,
        requires: &[ObjectKind::Factory],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/deployment_center.md > Constructs`: Advanced Mechanics, behind a Factory (its own
/// TechPrerequisite). In the Deployment Center's `constructs`.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::AdvancedMechanics,
    cost: 200,
    frames: 400,
    requires: &[],
    supplies: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block, and its TechPrerequisite: a Factory. It produces, constructs and researches nothing;
    /// its Deployment Center entry, 200 Space Crystals and 400 frames, is live.
    #[test]
    fn advanced_mechanics_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::AdvancedMechanics,
            (2, 2),
            SymmetryType::AAAA,
            350.0,
            (1.0, 4.0),
            4.0,
            true,
            2,
            -20,
        );
        assert_eq!(structure.requires, [ObjectKind::Factory]);
        assert!(structure.production.is_none() && structure.research.is_none() && structure.constructs.is_empty());
        let recipe = Recipe {
            kind: ObjectKind::AdvancedMechanics,
            cost: 200,
            frames: 400,
            requires: &[],
            supplies: 0,
        };
        assert_eq!(RECIPE, recipe);
        let dc = ObjectKind::DeploymentCenter.def().structure.as_ref().unwrap();
        assert!(dc.constructs.contains(&RECIPE), "the Deployment Center constructs it");
    }
}
