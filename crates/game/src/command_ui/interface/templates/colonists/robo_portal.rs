//! The Robo Portal's panel (`factions/colonists/structures/robo_portal.md > Robo Portal ObjectInterfaceState`): the
//! Production template, with Q Drone, W Scout, X and C.

use super::super::{InterfaceTemplate, PanelTemplate};
use super::Planned;

/// The Robo Portal's panel template: its "\[W\] Scout", not in the game yet, in its slot.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    planned: &[(1, Planned::Scout)],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
