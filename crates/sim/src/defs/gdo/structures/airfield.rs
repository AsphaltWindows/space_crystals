//! The Airfield — `factions/gdo/structures/airfield.md`: the GDO's aircraft production structure, which constructs
//! aircraft and provides a landing/reloading zone for them. Its numbers are the design's "Placeholder stats". It trains
//! the Hornet (`> Produces (so far)`), and supports at most 4 aircraft (`> Aircraft Support`, `AirfieldDef`;
//! `crate::aircraft`). Its aircraft land on its 4 landing slots and rearm there, a new one appearing landed on a free
//! slot (`ExitRule::Pad`, `crate::landing`), and the Deployment Center constructs it ([`RECIPE`], behind Advanced
//! Mechanics). It trains the Dragonfly too, behind Propulsion Labs, which lands on its slots and takes off from them
//! vertically.

use crate::defs::gdo::units::{dragonfly, hornet};
use crate::defs::structures::{AirfieldDef, ExitRule, ProductionDef, Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/gdo/structures/airfield.md`: its placeholder stats.
pub(crate) const AIRFIELD: ObjectDef = ObjectDef {
    kind: ObjectKind::Airfield,
    name: "Airfield",
    faction: Some(Faction::Gdo), // Faction - GlobalDefenseOrganization
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 3 }, // Size 3x3
    selectable: true,                           // `core/entities.md > Object Type > Selectable - true`
    destructible: true,
    groupable: true,     // Groupable true
    sight_range: 5.0,    // SightRange 5 grid units
    max_hp: Some(500.0), // MaxHP 500
    armor: Armor {
        point: 1.0, // PointArmor 1
        full: 9.0,  // FullArmor 9
    },
    needs_flat_ground: true, // `core/map.md > Elevation > Structures only on flat terrain`
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA, // SymmetryType AAAA
        build_radius_extension: 2,    // BuildRadiusExtension 2 grid units
        power: -30,                   // Power -30
        // TechPrerequisite - player owns at least one Advanced Mechanics, wherever it is constructed (`crate::tech`).
        requires: &[ObjectKind::AdvancedMechanics],
        // `> Produces (so far)`: the Hornet, and the Dragonfly (behind Propulsion Labs, its Unit Prerequisite), in the
        // design's order.
        production: Some(ProductionDef {
            exits: ExitRule::Pad,
            recipes: &[hornet::RECIPE, dragonfly::RECIPE],
            recruitment: None,
            augment: &[],
            default_rally: None,
        }),
        // `> Aircraft Support`: the capacity, the landing slots, and the landing and take-off time; the slots' layout
        // the
        // designer's placeholder, the quarters' centres.
        airfield: Some(AIRFIELD_SUPPORT),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// Its support of its aircraft (`AirfieldDef`; `factions/gdo/structures/airfield.md > Aircraft Support`,
/// `systems/mechanics/aircraft_landing.md > Assigned base`): the capacity, the landing slots, and the landing and
/// take-off time, the slots 48 su from its centre along both axes (**Placeholder (Q0189 point 4)**, the designer's).
pub(crate) const AIRFIELD_SUPPORT: AirfieldDef = AirfieldDef {
    capacity: 4,
    landing_ticks: 16,
    slot_offset_su: 48.0,
};

/// `factions/gdo/structures/deployment_center.md > Constructs`: the Airfield, behind Advanced Mechanics (its own
/// TechPrerequisite). The Deployment Center's, which lands its aircraft (`super::deployment_center`).
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Airfield,
    cost: 250,
    frames: 480,
    requires: &[],
    supplies: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block, and its TechPrerequisite: Advanced Mechanics. It trains the Hornet,
    /// then the Dragonfly, and supports at most 4 aircraft; it holds and constructs nothing. Its aircraft land
    /// on its 4 slots in 16 frames, and appear landed on them (`ExitRule::Pad`); its slots lie 48 su from its centre
    /// along both axes, each a Hornet's Silhouette inside its footprint. Its Deployment Center entry: 250 Space
    /// Crystals and 480 frames.
    #[test]
    fn the_airfield_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::Airfield,
            (3, 3),
            SymmetryType::AAAA,
            500.0,
            (1.0, 9.0),
            5.0,
            true,
            2,
            -30,
        );
        assert_eq!(structure.requires, [ObjectKind::AdvancedMechanics]);
        let production = structure.production.expect("it trains aircraft");
        assert_eq!(production.exits, ExitRule::Pad);
        assert_eq!(production.recipes, [hornet::RECIPE, dragonfly::RECIPE]);
        let support = AirfieldDef {
            capacity: 4,
            landing_ticks: 16,
            slot_offset_su: 48.0,
        };
        assert_eq!(structure.airfield, Some(support));
        let half_footprint = 3.0 * crate::units::SU_PER_GU / 2.0;
        let hornet = ObjectKind::Hornet.def().half_extents().expect("a Silhouette");
        assert!(
            support.slot_offset_su + hornet.max_element() <= half_footprint,
            "inside the footprint"
        );
        assert!(
            2.0 * support.slot_offset_su >= 2.0 * hornet.max_element(),
            "apart from the next"
        );
        assert!(structure.holds.is_none() && structure.constructs.is_empty());
        assert_eq!(RECIPE, super::super::held(ObjectKind::Airfield, 250, 480));
    }
}
