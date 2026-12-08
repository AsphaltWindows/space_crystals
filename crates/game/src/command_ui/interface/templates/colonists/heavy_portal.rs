//! The Heavy Portal's panel (`factions/colonists/structures/heavy_portal.md > ObjectInterfaceState`): the Production
//! template, with its four vehicles in Q, W, E and R, its upgrade to the Star
//! Portal in V, X and C.

use sc_sim::ObjectKind;

use super::super::{InterfaceTemplate, PanelTemplate};

/// The Heavy Portal's panel template: the Shield Battery's Train in W, the Warden's in E and the Demolisher's in R.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    trains: &[
        (1, ObjectKind::ShieldBattery),
        (2, ObjectKind::Warden),
        (3, ObjectKind::Demolisher),
    ],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
