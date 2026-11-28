//! The Syndicate — `factions/syndicate/`: its own rules, and one module per unit (`units/`,
//! `factions/syndicate/units/*.md`) and per structure (`structures/`: the Tunnel, `factions/syndicate/tunnels.md >
//! Tunnel`, and the expansions, `factions/syndicate/structures/*.md`).

pub(crate) mod structures;
pub(crate) mod units;

use super::ObjectKind;

crate::tuning::tunables! {
    /// The Syndicate's own rules (`crate::ruleset::Ruleset::factions`).
    SyndicateRules;

    /// `factions/syndicate/tunnel_area_and_space.md > Tunnel Space`: the hard maximum (`factions/syndicate/overview.md
    /// >
    /// DisplayHud`; `economy::army`).
    tunnel_space_cap: u32 = 200,

    /// `factions/syndicate/tunnel_area_and_space.md > Tunnel Space`: the unused tunnel-region cells that make one
    /// Tunnel
    /// Space, rounded down to a whole number (`economy::army`).
    cells_per_tunnel_space: u32 = 4,
}

/// `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`: the EjectMenu's unit types, in the order they
/// take the grid's slots, that is Agent Q, Guard W, Grenadier E. That is `factions/syndicate/units/README.md > Files`,
/// the order used by the Tunnel's EjectMenu: Agent, Guard, Grenadier, then the vehicles and aircraft in
/// production-building order, the Assault Bike, the Shadebringer, the Laser Battery and the Subterranean Transport,
/// then the Phantom, the Specter and the Prism, Q to C. Each Syndicate unit joins the list with its kind, so that the
/// client's menu needs no edit, and each keeps its tile greyed with a count of 0 while none is inside. A test checks
/// that it lists every Syndicate unit once, but a unit's second type, the Laser Battery (Deployed) and the
/// Subterranean Transport (Burrowed), which never enter the network: a deployed Battery can't move
/// (`factions/syndicate/units/laser_battery.md > Deploy (ability)`), and a burrowed Transport surfaces before it
/// drives in (`factions/syndicate/units/subterranean_transport.md > Entering the Tunnel Network loaded`).
pub const EJECT_MENU_ORDER: &[ObjectKind] = &[
    ObjectKind::Agent,
    ObjectKind::Guard,
    ObjectKind::Grenadier,
    ObjectKind::AssaultBike,
    ObjectKind::Shadebringer,
    ObjectKind::LaserBattery,
    ObjectKind::SubterraneanTransport,
    ObjectKind::Phantom,
    ObjectKind::Specter,
    ObjectKind::Prism,
];

/// An entry of the Tunnel's ExpandMenu ([`EXPAND_MENU`]): an expansion a Tunnel builds, or an entry not in the game
/// yet, which holds its slot.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ExpandEntry {
    /// A type a Tunnel builds (its `StructureDef::expansion`).
    Kind(ObjectKind),
    /// An entry no Tunnel builds yet, by its name in the design: an expansion of
    /// `factions/syndicate/structures/README.md > Tech Tree Overview` not in the game. It holds its slot, greyed. The
    /// entry turns into its `Kind` once a Tunnel builds it.
    Planned(&'static str),
}

impl ExpandEntry {
    /// Its name: its type's, or the design's.
    pub fn name(self) -> &'static str {
        match self {
            ExpandEntry::Kind(kind) => kind.def().name,
            ExpandEntry::Planned(name) => name,
        }
    }

    /// The type it builds, if it is in the game.
    pub fn kind(self) -> Option<ObjectKind> {
        match self {
            ExpandEntry::Kind(kind) => Some(kind),
            ExpandEntry::Planned(_) => None,
        }
    }
}

/// `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`: the ExpandMenu's entries, in the order they
/// take the grid's slots (the Tech Tree table's order), the one table of its slots (the client's menu reads it).
/// `factions/syndicate/tunnel_menus.md > ExpandMenu`: every expansion is always listed, each holding its slot, so no
/// hotkey ever moves; ones not available (tier, prerequisite, or not yet in the build) are greyed. The Laser Turret is
/// always the tenth slot. Those no Tunnel builds yet are [`ExpandEntry::Planned`]. Tests check it against the table,
/// and that it lists every type a Tunnel builds, once.
pub const EXPAND_MENU: &[ExpandEntry] = &[
    ExpandEntry::Kind(ObjectKind::Hideout),
    ExpandEntry::Kind(ObjectKind::OpticsLab),
    ExpandEntry::Kind(ObjectKind::ChemicalPlant),
    ExpandEntry::Kind(ObjectKind::Vault),
    ExpandEntry::Kind(ObjectKind::VehicleAssembly),
    ExpandEntry::Kind(ObjectKind::Forge),
    ExpandEntry::Kind(ObjectKind::NullChamber),
    ExpandEntry::Kind(ObjectKind::AerospaceAssembly),
    ExpandEntry::Kind(ObjectKind::OrbitalCommand),
    ExpandEntry::Kind(ObjectKind::LaserTurret),
];

#[cfg(test)]
mod tests;
