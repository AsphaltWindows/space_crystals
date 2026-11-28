//! A unit's tanks (`crate::patches`): what a Shadebringer lays behind it while one of its toggles is on, and how much
//! of it it carries (`factions/syndicate/units/shadebringer.md > Charges and recharging`): each charge is a tank that
//! drains while its toggle is on.

use serde::{Deserialize, Serialize};

use super::UnitBase;

/// What a patch of the ground is (`crate::patches`): one of the Shadebringer's two effects, each laid from a tank of
/// its own (`factions/syndicate/units/shadebringer.md`), in their hotkeys' order, R then F (`> Placeholder stats`). Its
/// place in [`PatchKind::ALL`] is its tank's in a unit's `patches::Tanks`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PatchKind {
    /// `> Sludge (toggle)`: a trail of sludge on the ground in its wake, which slows the units that step into it
    /// ([`SlowDef`]).
    Sludge,
    /// `> Cover (toggle)`: a stack or wall of smoke in its wake, which blocks sight; not built yet.
    Smoke,
}

impl PatchKind {
    /// Every kind, in its tanks' order.
    pub const ALL: [PatchKind; 2] = [PatchKind::Sludge, PatchKind::Smoke];

    /// Its tank's place in a unit's tanks (`patches::Tanks`): its place in [`PatchKind::ALL`].
    pub const fn index(self) -> usize {
        match self {
            PatchKind::Sludge => 0,
            PatchKind::Smoke => 1,
        }
    }
}

/// One of a unit's tanks (`UnitDef::tanks`): what it lays while its toggle is on, how much it holds, and the patches it
/// lays (`factions/syndicate/units/shadebringer.md > Placeholder stats`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TankDef {
    /// What it lays: sludge (R), or smoke (F). A unit has one tank of each kind at most.
    pub lays: PatchKind,
    /// How much it holds, full.
    pub capacity: f32,
    /// How much it drains a second while its toggle is on, moving or not.
    pub drain: f32,
    /// How much a Vault refills it a second in its owner's Tunnel Network (`network::services`).
    pub refill: f32,
    /// How long each patch lasts on the ground, seconds.
    pub life: f32,
    /// The trail's width, space units: each patch a disc that wide.
    pub width: f32,
    /// What a patch does to a unit whose centre is in it, if it slows it: sludge's ([`SlowDef`]). `None` for a patch
    /// that slows no one: smoke's.
    pub slow: Option<SlowDef>,
}

/// A patch's slow (`TankDef::slow`, `crate::patches`): `factions/syndicate/units/shadebringer.md > Sludge (toggle)` and
/// `> Placeholder stats`: units are slowed after leaving the patch, and the slow refreshes while they stay in it.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SlowDef {
    /// The share of its top speeds a slowed unit loses.
    pub by: f32,
    /// How long it stays slowed after it leaves the patch, seconds.
    pub after: f32,
    /// The bases it slows, while on the ground: infantry and non-hover vehicles, Mechs like vehicles, Drill Units while
    /// on
    /// the surface and unaffected while underground; not hover units (HoverVehicle, HoverCraft) and air units.
    #[serde(deserialize_with = "crate::defs::leak::slice")]
    pub bases: &'static [UnitBase],
}
