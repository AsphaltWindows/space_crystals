//! The Egress Node's panel (`factions/colonists/economy.md > Egress Node > Egress Node ObjectInterfaceState`): F Select
//! Returning Drones, its one command. No right-click.

use super::super::{InterfaceTemplate, PanelTemplate};

/// The Egress Node's panel template: the Structure base, its commands its def's parts' (`super::super::PARTS`).
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::Structure);
