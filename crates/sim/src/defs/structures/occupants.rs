//! Structures whose occupants fire from inside (`StructureDef::occupants_fire`): the Garrison's
//! (`factions/cults/structures/garrison.md > Garrisoning`). How they fire is `combat::occupants`'.

use serde::{Deserialize, Serialize};

use crate::defs::ObjectKind;

/// How the units a structure holds fire from it (`StructureDef::occupants_fire`): which kinds fire another kind's
/// attack, and which get a Range bonus. Every unit inside fires (`combat::occupants`), with the attack
/// [`OccupantFire::weapon_kind`] names and [`OccupantFire::range_bonus`] added to its Range.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OccupantFire {
    /// The kinds inside that fire another kind's attack, each with that kind (`factions/cults/structures/garrison.md >
    /// Garrisoning`). It is that kind's attack as its def has it: augmentations don't change the borrowed attack. A
    /// kind without a stand-in or a weapon of its own fires nothing.
    #[serde(deserialize_with = "crate::defs::leak::slice")]
    pub stand_in: &'static [(ObjectKind, ObjectKind)],
    /// The Range bonus of the kinds inside that have their own, grid units.
    #[serde(deserialize_with = "crate::defs::leak::slice")]
    pub bonuses: &'static [(ObjectKind, f32)],
    /// The Range bonus of any other kind inside, grid units.
    pub other_bonus_gu: f32,
}

impl OccupantFire {
    /// The kind whose attack a unit of `kind` inside fires: its stand-in's ([`OccupantFire::stand_in`]), else its own.
    pub fn weapon_kind(&self, kind: ObjectKind) -> ObjectKind {
        (self.stand_in.iter())
            .find(|&&(unit, _)| unit == kind)
            .map_or(kind, |&(_, stand_in)| stand_in)
    }

    /// The Range bonus a unit of `kind` inside gets, grid units: its entry of [`OccupantFire::bonuses`], else
    /// [`OccupantFire::other_bonus_gu`].
    pub fn range_bonus(&self, kind: ObjectKind) -> f32 {
        (self.bonuses.iter())
            .find(|&&(unit, _)| unit == kind)
            .map_or(self.other_bonus_gu, |&(_, bonus)| bonus)
    }

    /// Whether a unit of `kind` inside fires its own attack ([`OccupantFire::weapon_kind`] is its kind): the one its
    /// augmentation may change, while a stand-in's is the stand-in type's own (`combat::occupants`).
    pub fn fires_own(&self, kind: ObjectKind) -> bool {
        self.weapon_kind(kind) == kind
    }
}
