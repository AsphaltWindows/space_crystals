//! A Tunnel's one operation: `TunnelState::operation`, which the gate reads before a Tunnel starts another
//! (`sim/expansions.rs`, `sim/upgrades.rs`) and which the Tunnel's X cancels.
//!
//! - **Expansions** ([`Operation::Building`]): the site the Tunnel builds in its Tunnel Area, whose builder is the
//!   Tunnel (`construction::site::Builder::Tunnel`). Its progress is the site's, the shared `Progress`
//!   (`Construction::progress`), never a copy. A Laser Turret a Tunnel builds takes the slot through `Building` too
//!   (`factions/syndicate/structures/laser_turret.md > Construction`).
//! - **Upgrades** ([`Operation::Upgrading`], `sim/upgrades.rs`): the Tunnel upgrades to the tier above its own, and the
//!   operation keeps the upgrade's progress, a `Progress` of the tier's upgrade frames (`defs::UpgradeDef::frames`).
//!   While it upgrades the Tunnel can't construct expansions
//!   (`factions/syndicate/tunnels.md > Construction and Upgrade Rules`): the slot is taken.
//! - **Eject** is none: it isn't an operation (`factions/syndicate/tunnel_menus.md > Expansions under construction`).
//!
//! The slot ends with what it does: completed, cancelled, or its site gone from the game (`Sim::remove_objects`, the
//! reference cleanup); an upgrade goes with its Tunnel. Hashed only while set, and left out of files while `None`.

use serde::{Deserialize, Serialize};

use crate::hash::{StateHash, StateHasher};
use crate::ids::ObjectId;
use crate::progress::Progress;

/// What a Tunnel is doing as its one operation (module docs).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Operation {
    /// Building the expansion that is this site, in its Tunnel Area: its progress is the site's.
    Building(ObjectId),
    /// Upgrading to tier `to`, the one above the Tunnel's own: `progress` counts the frames of that
    /// tier's upgrade. Until it completes the Tunnel is at its tier, but for its Tunnel Area, of which it reserves the
    /// one of `to` ([`super::TunnelState::reserved_tier`]).
    Upgrading { progress: Progress, to: u8 },
}

impl Operation {
    /// The site it builds, if it builds one.
    pub fn site(self) -> Option<ObjectId> {
        match self {
            Operation::Building(site) => Some(site),
            Operation::Upgrading { .. } => None,
        }
    }

    /// The tier it upgrades to, if it is an upgrade.
    pub fn upgrade_to(self) -> Option<u8> {
        match self {
            Operation::Building(_) => None,
            Operation::Upgrading { to, .. } => Some(to),
        }
    }
}

impl StateHash for Operation {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            Operation::Building(site) => {
                h.tag(0);
                site.hash(h);
            }
            // Its own tag, then its progress and its tier.
            Operation::Upgrading { progress, to } => {
                h.tag(1);
                progress.hash(h);
                to.hash(h);
            }
        }
    }
}
