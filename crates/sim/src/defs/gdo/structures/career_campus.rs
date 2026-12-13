//! The Career Campus — `factions/gdo/structures/career_campus.md`: the Field Engineer's Unit Prerequisite at the
//! Barracks (`factions/gdo/structures/barracks.md > Produces`), and the researcher of the GDO's three one-off
//! technologies for its personnel (`factions/gdo/structures/career_campus.md > Research`), its queue (`production`)
//! making no unit.

use crate::defs::structures::{ExitRule, ProductionDef, ResearchDef, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, Tech};
use crate::player::Faction;
use crate::sides::SideLetter;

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
    armor_upgrade: super::reinforced(2, 2),
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 2,
        power: -20,
        // TechPrerequisite - the player owns at least one Barracks (`factions/gdo/structures/deployment_center.md >
        // Constructs`), wherever it is constructed (`crate::tech`).
        requires: &[ObjectKind::Barracks],
        // Its research queue (one queue engine), which produces no unit: `research` says what it takes
        // (`factions/gdo/structures/career_campus.md > Research`; its length, `factions/gdo/structures/career_campus.md >
        // Placeholder stats`). No unit leaves it: any of its four A sides would do.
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
                Tech::ShieldTraining,
                Tech::MechanicalExpertise,
                Tech::ImprovedCommunications,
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

    /// The placeholder stat block, its TechPrerequisite (a Barracks), and its research: the three one-offs, in a
    /// queue of 5 that makes no unit.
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
        assert!(structure.constructs.is_empty() && structure.attack.is_none());
        let production = structure.production.as_ref().expect("a queue");
        assert!(production.recipes.is_empty(), "it makes no unit");
        let research = structure.research.expect("it researches");
        assert_eq!((research.techs, research.queue), (&Tech::ALL[13..16], 5));
    }
}
