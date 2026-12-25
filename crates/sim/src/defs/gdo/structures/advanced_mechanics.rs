//! Advanced Mechanics (`factions/gdo/structures/advanced_mechanics.md`). The Deployment Center constructs it
//! ([`RECIPE`], in its `constructs`), behind a Factory; it is the TechPrerequisite of the Industrial Powerplant, and of
//! the Factory's Prospector and Artillery Rig, and the researcher of the GDO's two armour lines (`> Research`), its
//! queue (`production`) making no unit.

use crate::defs::structures::{ExitRule, ProductionDef, Recipe, ResearchDef, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, Tech};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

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
    armor: Armor { point: 1.0 },
    armor_upgrade: super::reinforced(),
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 2,
        power: -20,
        requires: &[ObjectKind::Factory],
        // Its research queue (one queue engine), which produces no unit: `research` says what it takes
        // (`> Research`; its length, `> Placeholder stats`). No unit leaves it: any of its four A sides would do.
        production: Some(ProductionDef {
            exits: ExitRule::Sides(SideLetter::A),
            recipes: &[],
            recruitment: None,
            augment: &[],
            default_rally: None,
            rally_aboard: false,
        }),
        research: Some(ResearchDef {
            techs: &[
                Tech::VehiclePlatingL1,
                Tech::VehiclePlatingL2,
                Tech::VehiclePlatingL3,
                Tech::ReinforcedStructuresL1,
                Tech::ReinforcedStructuresL2,
                Tech::ReinforcedStructuresL3,
                Tech::ReinforcedBarrels,
                Tech::AdvancedMinelaying,
            ],
            queue: 5,
        }),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/deployment_center.md > Constructs`: Advanced Mechanics, behind a Factory (its own
/// TechPrerequisite). In the Deployment Center's `constructs`.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::AdvancedMechanics,
    cost: 200,
    frames: secs(25.0),
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block, and its TechPrerequisite: a Factory. It researches the six technologies of its two
    /// lines and its two one-offs in a queue of 5, and produces and constructs nothing; its Deployment Center entry, 200 Space Crystals and
    /// 400 frames, is live.
    #[test]
    fn advanced_mechanics_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::AdvancedMechanics,
            (2, 2),
            SymmetryType::AAAA,
            350.0,
            1.0,
            4.0,
            true,
            2,
            -20,
        );
        assert_eq!(structure.requires, [ObjectKind::Factory]);
        assert!(structure.constructs.is_empty() && structure.attack.is_none());
        let production = structure.production.as_ref().expect("a queue");
        assert!(production.recipes.is_empty(), "it makes no unit");
        let research = structure.research.expect("it researches");
        assert_eq!((research.techs, research.queue), (&Tech::ALL[16..24], 5));
        let recipe = Recipe {
            kind: ObjectKind::AdvancedMechanics,
            cost: 200,
            frames: 800,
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
