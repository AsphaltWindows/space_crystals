//! The Generator — `factions/gdo/economy.md > Generator`.

use crate::defs::structures::{StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/gdo/economy.md > Generator`.
pub(crate) const GENERATOR: ObjectDef = ObjectDef {
    kind: ObjectKind::Generator,
    name: "Generator",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 3.0,
    max_hp: Some(350.0),
    armor: Armor { point: 1.0, full: 4.0 },
    armor_upgrade: super::reinforced(2, 2),
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 1,
        power: 20,
        // No TechPrerequisite (`factions/gdo/structures/deployment_center.md > Constructs`: no "Requires")
        requires: &[],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_generator_follows_the_design() {
        super::super::assert_stat_block(
            ObjectKind::Generator,
            (2, 2),
            SymmetryType::AAAA,
            350.0,
            (1.0, 4.0),
            3.0,
            true,
            1,
            20,
        );
    }
}
