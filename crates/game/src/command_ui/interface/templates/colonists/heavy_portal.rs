//! The Heavy Portal's panel (`factions/colonists/structures/heavy_portal.md > ObjectInterfaceState`): the Production
//! template, with its four vehicles in Q, W, E and R, three of them not in the game yet, its upgrade to the Star
//! Portal in V, X and C.

use super::super::{InterfaceTemplate, PanelTemplate};
use super::Planned;

/// The Heavy Portal's panel template: its three vehicles not in the game yet held in their slots.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    planned: &[
        (1, Planned::ShieldBattery),
        (2, Planned::Warden),
        (3, Planned::Demolisher),
    ],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
