//! The Heavy Portal's panel (`factions/colonists/structures/heavy_portal.md > ObjectInterfaceState`): the Production
//! template, with its four vehicles in Q, W, E and R and its upgrade to the Star Portal in V, none in the game yet, X
//! and C.

use super::super::{InterfaceTemplate, PanelTemplate};
use super::Planned;

/// The Heavy Portal's panel template: its vehicles and its V held in their slots.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    planned: &[
        (0, Planned::Lancer),
        (1, Planned::ShieldBattery),
        (2, Planned::Warden),
        (3, Planned::Demolisher),
        (11, Planned::StarPortal),
    ],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
