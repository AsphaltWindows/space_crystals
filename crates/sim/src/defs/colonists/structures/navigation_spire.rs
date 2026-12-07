//! The Navigation Spire — `factions/colonists/structures/navigation_spire.md`.

use crate::defs::structures::{StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/colonists/structures/navigation_spire.md > Placeholder stats`: a tech building with no commands yet (its research is
/// not designed), warped in from the Beacon (`factions/colonists/economy.md > Warp In > Constructs List`).
pub(crate) const NAVIGATION_SPIRE: ObjectDef = ObjectDef {
    kind: ObjectKind::NavigationSpire,
    name: "Navigation Spire",
    faction: Some(Faction::Colonists),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(300.0),
    max_shields: Some(50.0),
    armor: Armor { point: 1.0, full: 4.0 },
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
    fn the_navigation_spire_follows_the_design() {
        let structure = crate::defs::colonists::tests::assert_structure(
            ObjectKind::NavigationSpire,
            (2, 2),
            SymmetryType::AAAA,
            300.0,
            50.0,
            (1.0, 4.0),
            6.0,
            true,
        );
        assert_eq!((structure.production, structure.warp_in), (None, &[][..]));
    }
}
