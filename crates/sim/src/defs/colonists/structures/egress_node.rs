//! The Egress Node — `factions/colonists/economy.md > Egress Node`.

use crate::defs::structures::{DropOff, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/colonists/economy.md > Egress Node`: where Drones drop off what they gather (`> Drop Off`).
pub(crate) const EGRESS_NODE: ObjectDef = ObjectDef {
    kind: ObjectKind::EgressNode,
    name: "Egress Node",
    faction: Some(Faction::Colonists),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    destructible: true,
    groupable: false,
    sight_range: 3.0,
    max_hp: Some(200.0),
    max_shields: Some(10.0),
    armor: Armor { point: 0.0, full: 0.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: 0,
        drop_off: Some(DropOff::Anywhere), // `factions/colonists/economy.md > Egress Node > Drop Off`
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
    fn the_egress_node_follows_the_design() {
        let structure = crate::defs::colonists::tests::assert_structure(
            ObjectKind::EgressNode,
            (2, 2),
            SymmetryType::AAAA,
            200.0,
            10.0,
            (0.0, 0.0),
            3.0,
            false,
        );
        assert_eq!((structure.production, structure.warp_in), (None, &[][..]));
    }
}
