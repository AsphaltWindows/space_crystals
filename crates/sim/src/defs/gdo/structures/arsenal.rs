//! The Arsenal (`factions/gdo/structures/arsenal.md`): the Rocketman's Unit Prerequisite at the Barracks, and the
//! researcher of the GDO's three level lines (`> Research`), its queue (`production`) making no unit.

use crate::defs::structures::{ExitRule, ProductionDef, ResearchDef, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, Tech};
use crate::player::Faction;
use crate::sides::SideLetter;

/// `factions/gdo/structures/arsenal.md`: its placeholder stats.
pub(crate) const ARSENAL: ObjectDef = ObjectDef {
    kind: ObjectKind::Arsenal,
    name: "Arsenal",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 4.0,
    max_hp: Some(350.0),
    armor: Armor { point: 1.0, full: 4.0 },
    armor_upgrade: super::reinforced(2, 2),
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 2,
        power: -20,
        // TechPrerequisite - player owns at least one Barracks (`factions/gdo/structures/deployment_center.md >
        // Constructs`), wherever it is constructed (`crate::tech`).
        requires: &[ObjectKind::Barracks],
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
                Tech::MissileWeaponsL1,
                Tech::MissileWeaponsL2,
                Tech::MissileWeaponsL3,
                Tech::BarrelWeaponsL1,
                Tech::BarrelWeaponsL2,
                Tech::BarrelWeaponsL3,
                Tech::FieldArmorL1,
                Tech::FieldArmorL2,
                Tech::FieldArmorL3,
            ],
            queue: 5,
        }),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block, and its TechPrerequisite: a Barracks. It produces and constructs nothing.
    #[test]
    fn the_arsenal_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::Arsenal,
            (2, 2),
            SymmetryType::AAAA,
            350.0,
            (1.0, 4.0),
            4.0,
            true,
            2,
            -20,
        );
        assert_eq!(structure.requires, [ObjectKind::Barracks]);
        assert!(structure.constructs.is_empty() && structure.attack.is_none());
        let production = structure.production.as_ref().expect("a queue");
        assert!(production.recipes.is_empty(), "it makes no unit");
        let research = structure.research.expect("it researches");
        assert_eq!((research.techs, research.queue), (&Tech::ALL[4..13], 5));
    }
}
