//! The Robo Portal's panel (`factions/colonists/structures/robo_portal.md > Robo Portal ObjectInterfaceState`): the
//! Production template, with Q Drone, W Observer, E Transporter, X and C.

use super::super::{InterfaceTemplate, PanelTemplate};

/// The Robo Portal's panel template: its grid is its `ProductionDef`'s.
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::Production);
