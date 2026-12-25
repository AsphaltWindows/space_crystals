//! Propulsion Labs — `factions/gdo/structures/propulsion_labs.md`: the GDO's advanced aircraft structure, which
//! unlocks the Dragonfly at the Airfield. Its numbers are the design's "Placeholder stats". The Deployment Center
//! constructs it ([`RECIPE`]), behind an Airfield; it is the Dragonfly's Unit Prerequisite at the Airfield
//! (`super::super::units::dragonfly::RECIPE`), and the researcher of the GDO's aircraft technologies (`> Research`), its
//! queue (`production`) making no unit.

use crate::defs::structures::{ExitRule, ProductionDef, Recipe, ResearchDef, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, Tech};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

/// `factions/gdo/structures/propulsion_labs.md`: its placeholder stats.
pub(crate) const PROPULSION_LABS: ObjectDef = ObjectDef {
    kind: ObjectKind::PropulsionLabs,
    name: "Propulsion Labs",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 4.0,
    max_hp: Some(350.0),
    armor: Armor { point: 1.0 },
    armor_upgrade: super::reinforced(),
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 2,
        power: -20,
        requires: &[ObjectKind::Airfield],
        // Its research queue (one queue engine), which produces no unit: `research` says what it takes
        // (`> Research`; its length, `> Placeholder stats`). No unit leaves it: any of its four A sides would do.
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
                Tech::ReinforcedAirframesL1,
                Tech::ReinforcedAirframesL2,
                Tech::ReinforcedAirframesL3,
                Tech::AutomatedRearming,
                Tech::ExpandedCargoBay,
            ],
            queue: 5,
        }),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/deployment_center.md > Constructs`: Propulsion Labs, behind an Airfield (its own
/// TechPrerequisite). The Deployment Center's (`super::deployment_center`).
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::PropulsionLabs,
    cost: 200,
    frames: secs(25.0),
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block, and its TechPrerequisite: an Airfield. It trains no unit and constructs nothing; its
    /// Deployment Center entry costs 200 Space Crystals and takes 400 frames, with no Requires or Supplies of its own.
    #[test]
    fn propulsion_labs_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::PropulsionLabs,
            (2, 2),
            SymmetryType::AAAA,
            350.0,
            1.0,
            4.0,
            true,
            2,
            -20,
        );
        assert_eq!(structure.requires, [ObjectKind::Airfield]);
        assert!(structure.constructs.is_empty());
        assert!(
            structure.production.as_ref().expect("a queue").recipes.is_empty(),
            "it makes no unit"
        );
        assert_eq!(RECIPE, super::super::held(ObjectKind::PropulsionLabs, 200, 800));
    }
}
