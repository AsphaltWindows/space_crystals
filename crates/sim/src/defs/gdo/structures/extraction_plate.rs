//! The Extraction Plate — `factions/gdo/economy.md > ExtractionPlate`.

use crate::defs::structures::{MiningDef, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::units::secs;

/// `factions/gdo/economy.md > ExtractionPlate` (`StructureDef::onto`), which it
/// shares its tile with (`ObjectKind::may_overlap`).
pub(crate) const EXTRACTION_PLATE: ObjectDef = ObjectDef {
    kind: ObjectKind::ExtractionPlate,
    name: "Extraction Plate",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 1, h: 1 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 0.0,
    max_hp: Some(85.0),
    armor: Armor { point: 2.0, full: 2.0 },
    armor_upgrade: super::reinforced(1, 1),
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: -3,
        mining: Some(MiningDef {
            load: 10,
            residual: 1,
            cycle_ticks: secs(3.0),
        }),
        // Placed exactly over the patch (`placement::onto`).
        onto: Some(ObjectKind::CrystalPatch),
        requires: &[],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The stat block, and `> MiningRate - 10 Space Crystals per 48 frames`, `> ResidualMiningRate - 1 Space Crystal
    /// per 48 frames`: the plate is the one structure that mines.
    #[test]
    fn the_extraction_plate_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::ExtractionPlate,
            (1, 1),
            SymmetryType::AAAA,
            85.0,
            (2.0, 2.0),
            0.0,
            true,
            0,
            -3,
        );
        let mining = MiningDef {
            load: 10,
            residual: 1,
            cycle_ticks: 96,
        };
        assert_eq!(structure.mining, Some(mining));
        for &kind in ObjectKind::ALL {
            let mines = kind.def().structure.as_ref().is_some_and(|s| s.mining.is_some());
            assert_eq!(mines, kind == ObjectKind::ExtractionPlate, "{kind:?}");
        }
    }
}
