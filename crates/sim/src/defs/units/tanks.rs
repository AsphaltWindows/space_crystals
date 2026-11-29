//! A unit's drain toggles and the tank they share (`crate::patches`; `systems/mechanics/energy_and_effects.md > Drain
//! toggle`), and the ground fields they lay, a table by kind (`Ruleset::fields`;
//! `systems/mechanics/energy_and_effects.md > Ground fields`): the Shadebringer's
//! (`factions/syndicate/units/shadebringer.md > Charges and recharging`).

use serde::{Deserialize, Serialize};

use super::UnitBase;

/// What a field on the ground is (`crate::patches`): one of the Shadebringer's two trails, in their hotkeys' order, R
/// then F (`factions/syndicate/units/shadebringer.md > Placeholder stats`). Its place in [`PatchKind::ALL`] is its
/// toggle's in a unit's `patches::Tank` and its row's in `Ruleset::fields`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PatchKind {
    /// `factions/syndicate/units/shadebringer.md > Sludge (toggle)`: the trail slows the units that step into it
    /// ([`SlowDef`]).
    Sludge,
    /// `factions/syndicate/units/shadebringer.md > Cover (toggle)`: a stack or wall of smoke in its wake, which blocks
    /// sight (`FieldDef::blocks_sight`).
    Smoke,
}

impl PatchKind {
    /// Every kind, in its toggles' order.
    pub const ALL: [PatchKind; 2] = [PatchKind::Sludge, PatchKind::Smoke];

    /// How many kinds there are.
    pub const COUNT: usize = PatchKind::ALL.len();

    /// Its place in [`PatchKind::ALL`].
    pub const fn index(self) -> usize {
        match self {
            PatchKind::Sludge => 0,
            PatchKind::Smoke => 1,
        }
    }

    /// Every kind's field def, in [`PatchKind::ALL`]'s order: the built-in rules' (`Ruleset::fields`).
    pub const BUILTIN_DEFS: [FieldDef; PatchKind::COUNT] = [
        crate::defs::syndicate::units::shadebringer::SLUDGE,
        crate::defs::syndicate::units::shadebringer::SMOKE,
    ];

    /// Its field def in the current rules (`Ruleset::fields`).
    #[inline]
    pub fn def(self) -> &'static FieldDef {
        &crate::ruleset::rules().fields[self]
    }
}

impl crate::ruleset::Key for PatchKind {
    const ALL: &'static [Self] = &PatchKind::ALL;

    fn index(self) -> usize {
        PatchKind::index(self)
    }
}

/// A kind of field on the ground (`Ruleset::fields`; `systems/mechanics/energy_and_effects.md > Ground fields`): how
/// big each of its pieces is, how long it lasts, and what it does to the units in it.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldDef {
    /// Each piece's radius, space units: a disc of it.
    pub radius: f32,
    /// How long each piece lasts on the ground, seconds.
    pub life: f32,
    /// How long it stays after its source stops, seconds, for a field that lingers; `None` for one whose pieces each
    /// last their life alone, a trail's.
    pub linger: Option<f32>,
    /// What it does to a unit whose centre is in it, if it slows it: sludge's ([`SlowDef`]). `None` for a field that
    /// slows no one.
    pub slow: Option<SlowDef>,
    /// Whether it blocks sight into it and past it, for every eye but a satellite's (`UnitDef::satellite`,
    /// `crate::vision`): smoke's (`factions/syndicate/units/shadebringer.md > Cover (toggle)`).
    pub blocks_sight: bool,
}

/// A field's slow (`FieldDef::slow`, `crate::patches`): `factions/syndicate/units/shadebringer.md > Sludge (toggle)`
/// and `factions/syndicate/units/shadebringer.md > Placeholder stats`.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SlowDef {
    /// The share of its top speeds a slowed unit loses.
    pub by: f32,
    /// How long it stays slowed after it leaves the field, seconds.
    pub after: f32,
    /// The bases it slows, while on the ground (`factions/syndicate/units/shadebringer.md > Sludge (toggle)`).
    #[serde(deserialize_with = "crate::defs::leak::slice")]
    pub bases: &'static [UnitBase],
}

/// A unit's tank (`UnitDef::tank`; `systems/mechanics/energy_and_effects.md > Drain toggle`): the charge its toggles
/// share, and the toggles.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TankDef {
    /// How much it holds, full.
    pub capacity: f32,
    /// Whether a new unit's is full; else empty.
    pub starts_full: bool,
    /// How much a Vault refills it a second in its owner's Tunnel Network (`network::services`).
    pub refill: f32,
    /// The least charge a toggle switches on with: 0 for any charge at all.
    pub min: f32,
    /// Its toggles, at most one of each kind ([`ToggleDef::lays`]), in [`PatchKind::ALL`]'s order.
    #[serde(deserialize_with = "crate::defs::leak::slice")]
    pub toggles: &'static [ToggleDef],
}

/// One of a tank's toggles (`TankDef::toggles`): the field it lays while on, and what it drains.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToggleDef {
    /// What it lays: sludge (R), or smoke (F).
    pub lays: PatchKind,
    /// How much it drains a second while on, moving or not.
    pub drain: f32,
}
