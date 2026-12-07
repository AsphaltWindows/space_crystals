//! The Structural Analyzer — `factions/colonists/structures/structural_analyzer.md`.

use crate::defs::structures::{StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/colonists/structures/structural_analyzer.md > Placeholder stats`: a tech building with no commands yet (its research is
/// not designed), warped in from the Beacon (`factions/colonists/economy.md > Warp In > Constructs List`).
pub(crate) const STRUCTURAL_ANALYZER: ObjectDef = ObjectDef {
    kind: ObjectKind::StructuralAnalyzer,
    name: "Structural Analyzer",
    faction: Some(Faction::Colonists),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 3 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 4.0,
    max_hp: Some(450.0),
    max_shields: Some(50.0),
    armor: Armor { point: 1.0, full: 9.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: 0,
        // `factions/colonists/structures/README.md > Tech Model`: the buildings have no TechPrerequisites.
        requires: &[],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_structural_analyzer_follows_the_design() {
        let structure = crate::defs::colonists::tests::assert_structure(
            ObjectKind::StructuralAnalyzer,
            (3, 3),
            SymmetryType::AAAA,
            450.0,
            50.0,
            (1.0, 9.0),
            4.0,
            true,
        );
        assert_eq!((structure.production, structure.warp_in), (None, &[][..]));
    }
}
