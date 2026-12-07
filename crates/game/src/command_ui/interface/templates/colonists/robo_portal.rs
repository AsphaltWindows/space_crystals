//! The Robo Portal's panel (`factions/colonists/structures/robo_portal.md > Robo Portal ObjectInterfaceState`): the
//! Production template, with Q Drone, W Observer, E Transporter (not in the game yet), X and C.

use super::super::{InterfaceTemplate, PanelTemplate};
use super::Planned;

/// The Robo Portal's panel template: its grid is its `ProductionDef`'s, and its E Transporter
/// is a planned entry.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    planned: &[(2, Planned::Transporter)],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
