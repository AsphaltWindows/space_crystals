//! The Extraction Facility — `factions/gdo/economy.md > ExtractionFacility`.

use crate::defs::structures::{Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::units::secs;

/// `factions/gdo/economy.md > ExtractionFacility`.
pub(crate) const EXTRACTION_FACILITY: ObjectDef = ObjectDef {
    kind: ObjectKind::ExtractionFacility,
    name: "Extraction Facility",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 3 },
    selectable: true,
    destructible: true,
    groupable: false,
    sight_range: 3.0,
    max_hp: Some(500.0),
    armor: Armor { point: 1.0 },
    armor_upgrade: super::reinforced(),
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 2,
        power: -15,
        // Constructs
        constructs: &[Recipe {
            kind: ObjectKind::ExtractionPlate,
            cost: 75,
            frames: secs(25.0),
            requires: &[],
            supplies: 0,
            flux: 0,
            alloys: 0,
            essence: 0,
        }],
        // No TechPrerequisite (`factions/gdo/structures/deployment_center.md > Constructs`: no "Requires")
        requires: &[],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The stat block, and `> Constructs`: the plate, with its cost and time.
    #[test]
    fn the_extraction_facility_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::ExtractionFacility,
            (3, 3),
            SymmetryType::AAAA,
            500.0,
            1.0,
            3.0,
            false,
            2,
            -15,
        );
        let plate = Recipe {
            kind: ObjectKind::ExtractionPlate,
            cost: 75,
            frames: 800,
            requires: &[],
            supplies: 0,
            flux: 0,
            alloys: 0,
            essence: 0,
        };
        assert_eq!(structure.constructs, [plate]);
    }
}
