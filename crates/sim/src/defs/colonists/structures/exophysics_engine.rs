//! The Exophysics Engine — `factions/colonists/structures/exophysics_engine.md`.

use crate::defs::structures::{ExitRule, ProductionDef, ResearchDef, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, Tech};
use crate::player::Faction;
use crate::sides::SideLetter;

/// `factions/colonists/structures/exophysics_engine.md > Placeholder stats`: a tech building that researches (`>
/// Research`), warped in from the Beacon (`factions/colonists/economy.md > Warp In > Constructs List`).
pub(crate) const EXOPHYSICS_ENGINE: ObjectDef = ObjectDef {
    kind: ObjectKind::ExophysicsEngine,
    name: "Exophysics Engine",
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
        // `factions/colonists/structures/README.md > Tech Model`: the buildings have no TechPrerequisites. Its research
        // queue (one queue engine), which produces no unit: `research` says what it takes, in its panel's key order
        // (`factions/colonists/structures/exophysics_engine.md > Placeholder stats`); a queue of 5 is a placeholder.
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
                Tech::AntimatterGeneratorsL1,
                Tech::AntimatterGeneratorsL2,
                Tech::AntimatterGeneratorsL3,
                Tech::FieldCatalysts,
            ],
            queue: 5,
        }),
        requires: &[],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_exophysics_engine_follows_the_design() {
        let structure = crate::defs::colonists::tests::assert_structure(
            ObjectKind::ExophysicsEngine,
            (3, 3),
            SymmetryType::AAAA,
            450.0,
            50.0,
            (1.0, 9.0),
            4.0,
            true,
        );
        // `> Research`: its technologies, in its panel's key order, a queue of 5, and no unit to produce.
        let research = structure.research.as_ref().unwrap();
        assert_eq!(
            (
                research.techs,
                research.queue,
                structure.production.as_ref().unwrap().recipes
            ),
            (
                &[
                    Tech::AntimatterGeneratorsL1,
                    Tech::AntimatterGeneratorsL2,
                    Tech::AntimatterGeneratorsL3,
                    Tech::FieldCatalysts,
                ][..],
                5,
                &[][..]
            )
        );
        assert_eq!(structure.warp_in, &[][..]);
    }
}
