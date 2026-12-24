//! A unit's drain toggles and the tank they share (`crate::patches`; `systems/mechanics/energy_and_effects.md > Drain
//! toggle`), and the ground fields, a table by kind (`Ruleset::fields`;
//! `systems/mechanics/energy_and_effects.md > Ground fields`): the trails the Shadebringer's toggles lay
//! (`factions/syndicate/units/shadebringer.md > Charges and recharging`), and Shroud's cloud (`crate::shroud`).

use serde::{Deserialize, Serialize};

use super::UnitBase;
use crate::defs::PoolDef;

/// What a field on the ground is (`crate::patches`): one of the Shadebringer's two trails, in their hotkeys' order, R
/// then F (`factions/syndicate/units/shadebringer.md > Placeholder stats`). Its place in [`PatchKind::ALL`] is its
/// toggle's in a unit's `patches::Tank`; its field's row in `Ruleset::fields` is [`PatchKind::field`]'s.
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

    /// The kind of field it is (`Ruleset::fields`).
    pub const fn field(self) -> FieldKind {
        match self {
            PatchKind::Sludge => FieldKind::Sludge,
            PatchKind::Smoke => FieldKind::Smoke,
        }
    }

    /// Its field def in the current rules (`Ruleset::fields`).
    #[inline]
    pub fn def(self) -> &'static FieldDef {
        self.field().def()
    }
}

impl crate::ruleset::Key for PatchKind {
    const ALL: &'static [Self] = &PatchKind::ALL;

    fn index(self) -> usize {
        PatchKind::index(self)
    }
}

/// A kind of ground field (`systems/mechanics/energy_and_effects.md > Ground fields`), its row in `Ruleset::fields`:
/// the trails a tank lays ([`PatchKind::field`]), and Shroud's cloud (`crate::shroud`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FieldKind {
    /// The sludge trail ([`PatchKind::Sludge`]).
    Sludge,
    /// The smoke trail ([`PatchKind::Smoke`]).
    Smoke,
    /// Shroud's cloud (`factions/cults/units/disciple.md > Spells > Shroud`): a circle round each unit that
    /// channels it.
    Cloud,
}

impl FieldKind {
    /// Every kind, in the table's order.
    pub const ALL: [FieldKind; 3] = [FieldKind::Sludge, FieldKind::Smoke, FieldKind::Cloud];

    /// How many kinds there are.
    pub const COUNT: usize = FieldKind::ALL.len();

    /// Its place in [`FieldKind::ALL`].
    pub const fn index(self) -> usize {
        match self {
            FieldKind::Sludge => 0,
            FieldKind::Smoke => 1,
            FieldKind::Cloud => 2,
        }
    }

    /// Every kind's field def, in [`FieldKind::ALL`]'s order: the built-in rules' (`Ruleset::fields`).
    pub const BUILTIN_DEFS: [FieldDef; FieldKind::COUNT] = [
        crate::defs::syndicate::units::shadebringer::SLUDGE,
        crate::defs::syndicate::units::shadebringer::SMOKE,
        crate::defs::cults::units::disciple::CLOUD,
    ];

    /// Its field def in the current rules (`Ruleset::fields`).
    #[inline]
    pub fn def(self) -> &'static FieldDef {
        &crate::ruleset::rules().fields[self]
    }
}

impl crate::ruleset::Key for FieldKind {
    const ALL: &'static [Self] = &FieldKind::ALL;

    fn index(self) -> usize {
        FieldKind::index(self)
    }
}

/// A kind of field on the ground (`Ruleset::fields`; `systems/mechanics/energy_and_effects.md > Ground fields`): how
/// big each of its pieces is, how long it lasts, and what it does to the units in it.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldDef {
    /// Each piece's radius, space units: a disc of it.
    pub radius: f32,
    /// How long each piece lasts on the ground, seconds; 0 for one whose pieces have no life of their own, lasting
    /// while their source holds them: the cloud's, a circle while its channel goes on (`crate::shroud`).
    pub life: f32,
    /// How long it stays after its source stops, seconds, for a field that lingers: the cloud's circle after its
    /// channel ends (`shroud::linger`); `None` for one whose pieces each last their life alone, a trail's.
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
    /// Its charge: its capacity (`PoolDef::max`), whether it starts full or empty, the Vault's refill a second in its
    /// owner's Tunnel Network (`Refill::Service`, `network::services`) and the least charge a toggle switches on with.
    pub pool: PoolDef,
    /// Its toggles, at most one of each kind ([`ToggleDef::lays`]), in [`PatchKind::ALL`]'s order.
    #[serde(deserialize_with = "crate::defs::leak::slice")]
    pub toggles: &'static [ToggleDef],
}

/// One of a tank's toggles (`TankDef::toggles`): the field it lays while on, and what it drains.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToggleDef {
    /// What it lays: sludge (R), or smoke (F).
    pub lays: PatchKind,
    /// How much it drains a second while on and parked, laying a grid unit's worth of its trail a tick, the spot it
    /// stands on; moving, a tick drains as much again for each grid unit moved (`crate::patches::drain`).
    pub drain: f32,
}
