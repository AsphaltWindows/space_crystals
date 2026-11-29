//! The Arsenal (`factions/gdo/structures/arsenal.md`): the Rocketman's Unit Prerequisite at the Barracks. It has no
//! panel yet.

use crate::defs::structures::{StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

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
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 2,
        power: -20,
        // TechPrerequisite - player owns at least one Barracks (`factions/gdo/structures/deployment_center.md >
        // Constructs`), wherever it is constructed (`crate::tech`).
        requires: &[ObjectKind::Barracks],
        // Attack and weapon upgrade research: none is designed yet.
        research: None,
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
        assert!(structure.production.is_none() && structure.constructs.is_empty());
        assert!(structure.research.is_none() && structure.attack.is_none());
    }
}
