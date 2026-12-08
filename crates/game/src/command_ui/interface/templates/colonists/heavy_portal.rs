//! The Heavy Portal's panel (`factions/colonists/structures/heavy_portal.md > ObjectInterfaceState`): the Production
//! template, with its four vehicles in Q, W, E and R, one of them not in the game yet, its upgrade to the Star
//! Portal in V, X and C.

use sc_sim::ObjectKind;

use super::super::{InterfaceTemplate, PanelTemplate};
use super::Planned;

/// The Heavy Portal's panel template: the Warden's Train in E and the Demolisher's in R, its Shield Battery, not in the
/// game yet, held in its slot.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    trains: &[(2, ObjectKind::Warden), (3, ObjectKind::Demolisher)],
    planned: &[(1, Planned::ShieldBattery)],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
