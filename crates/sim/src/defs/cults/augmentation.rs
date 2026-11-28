//! The Cults' augmentation numbers — `factions/cults/augmentation.md`: what one increment of each kind does to a unit
//! ([`IncrementEffects`]), and each Augmentation's increments at each Temple research level ([`AugmentationTable`]).
//! Data only: `crate::augmentation` derives a unit's increments from them and its owner's levels, and its accessors
//! apply them. Which kinds take them is each kind's own (`UnitDef::augmentable`).

use serde::{Deserialize, Serialize};

use crate::augmentation::Increments;

/// `factions/cults/augmentation.md > Increments`: what one increment does. Increments can be negative; a negative
/// increment applies the opposite effect.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IncrementEffects {
    /// The Constitution increment: MaxHP, every augmentable unit's.
    pub max_hp: f32,
    /// Melee Damage (unarmed units only).
    pub melee_damage: f32,
    /// The Metabolism increment: MaxSpeed (a placeholder), every augmentable unit's, before its mode's
    /// `Mover::speed_factor`.
    pub max_speed: f32,
    /// For unarmed units, frames taken off FiringDuration per increment (a placeholder; a negative increment adds
    /// frames).
    pub firing_ticks: u32,
    /// FiringDuration never goes below this, frames.
    pub min_firing_ticks: u32,
}

/// The two Augmentations' increments by research level (`factions/cults/augmentation.md > Augmentation Effects`), each
/// row's three columns: no research, Level 1 researched and Level 2 researched, in that order
/// (`crate::augmentation::Level`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AugmentationTable {
    pub increments: IncrementEffects,
    /// Enhanced Constitution's increments at each level.
    pub enhanced_constitution: [Increments; 3],
    /// Improved Metabolism's increments at each level.
    pub improved_metabolism: [Increments; 3],
}

/// The Cults' augmentation numbers (module docs), the built-in rules' (`CultsRules::augmentation`).
pub const AUGMENTATION: AugmentationTable = AugmentationTable {
    increments: IncrementEffects {
        max_hp: 10.0,
        melee_damage: 1.0,
        max_speed: 0.5,
        firing_ticks: 1,
        min_firing_ticks: 2,
    },
    enhanced_constitution: [Increments::new(2, -1), Increments::new(4, -2), Increments::new(6, -3)],
    improved_metabolism: [Increments::new(-1, 2), Increments::new(-2, 4), Increments::new(-3, 6)],
};
