//! The Cults' augmentation numbers — `factions/cults/augmentation.md`: what one increment of each kind does to a unit
//! ([`IncrementEffects`]), and each Augmentation's increments at each Temple research level ([`AugmentationTable`]).
//! Data only: `crate::augmentation` derives a unit's increments from them and its owner's levels, and its accessors
//! apply them. Which kinds take them is each kind's own (`UnitDef::augmentable`).

use serde::{Deserialize, Serialize};

use crate::augmentation::Increments;

/// What one increment does (`factions/cults/augmentation.md > Increments`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IncrementEffects {
    /// The Constitution increment: MaxHP, every augmentable unit's.
    pub max_hp: f32,
    /// Melee Damage (unarmed units only).
    pub melee_damage: f32,
    /// The Metabolism increment, percent (a placeholder): movement speed, every augmentable unit's, and for unarmed
    /// units attack speed too (`systems/combat.md > AttackSpeed`); a negative increment slows.
    pub speed_percent: i32,
}

/// The two Augmentations' increments by research level (`factions/cults/augmentation.md > Augmentation Effects`), each
/// row's four columns: no research and Levels 1, 2 and 3 researched, in that order
/// (`crate::augmentation::Level`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AugmentationTable {
    pub increments: IncrementEffects,
    /// Enhanced Constitution's increments at each level.
    pub enhanced_constitution: [Increments; 4],
    /// Improved Metabolism's increments at each level.
    pub improved_metabolism: [Increments; 4],
}

/// The Cults' augmentation numbers (module docs), the built-in rules' (`CultsRules::augmentation`).
pub const AUGMENTATION: AugmentationTable = AugmentationTable {
    increments: IncrementEffects {
        max_hp: 10.0,
        melee_damage: 1.0,
        speed_percent: 15,
    },
    enhanced_constitution: [
        Increments::new(2, -1),
        Increments::new(4, -2),
        Increments::new(6, -3),
        Increments::new(8, -4),
    ],
    improved_metabolism: [
        Increments::new(-1, 2),
        Increments::new(-2, 4),
        Increments::new(-3, 6),
        Increments::new(-4, 8),
    ],
};
