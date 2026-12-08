//! The Heavy Portal's panel (`factions/colonists/structures/heavy_portal.md > ObjectInterfaceState`): the Production
//! template, with its four vehicles in Q, W, E and R, two of them not in the game yet, its upgrade to the Star
//! Portal in V, X and C.

use sc_sim::ObjectKind;

use super::super::{InterfaceTemplate, PanelTemplate};
use super::Planned;

/// The Heavy Portal's panel template: the Demolisher's Train in R, its two vehicles not in the game yet held in their
/// slots.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    trains: &[(3, ObjectKind::Demolisher)],
    planned: &[(1, Planned::ShieldBattery), (2, Planned::Warden)],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
