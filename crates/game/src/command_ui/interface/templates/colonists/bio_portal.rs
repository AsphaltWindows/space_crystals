//! The Bio Portal's panel (`factions/colonists/structures/bio_portal.md > Bio Portal ObjectInterfaceState`): the
//! Production template, with Q Legionnaire (Sabre), W Slinger (Missile), E the Psion, X and C.

use sc_sim::ObjectKind;

use super::super::{InterfaceTemplate, PanelTemplate};

/// The Bio Portal's panel template: the Psion's Train in E.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    trains: &[(2, ObjectKind::Psion)],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
