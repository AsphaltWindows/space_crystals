//! The Career Campus — `factions/gdo/structures/career_campus.md`: the Field Engineer's Unit Prerequisite at the
//! Barracks (`factions/gdo/structures/barracks.md > Produces`). It has no panel yet (its ability research is not
//! designed).

use crate::defs::structures::{StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/gdo/structures/career_campus.md`: its placeholder stats.
pub(crate) const CAREER_CAMPUS: ObjectDef = ObjectDef {
    kind: ObjectKind::CareerCampus,
    name: "Career Campus",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 4.0,
    max_hp: Some(300.0),
    armor: Armor { point: 1.0, full: 4.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 2,
        power: -20,
        // TechPrerequisite - the player owns at least one Barracks (`factions/gdo/structures/deployment_center.md >
        // Constructs`), wherever it is constructed (`crate::tech`).
        requires: &[ObjectKind::Barracks],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block, and its TechPrerequisite: a Barracks.
    #[test]
    fn the_career_campus_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::CareerCampus,
            (2, 2),
            SymmetryType::AAAA,
            300.0,
            (1.0, 4.0),
            4.0,
            true,
            2,
            -20,
        );
        assert_eq!(structure.requires, [ObjectKind::Barracks]);
        assert!(structure.production.is_none() && structure.constructs.is_empty());
    }
}
