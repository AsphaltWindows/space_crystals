//! The Bio Portal's panel (`factions/colonists/structures/bio_portal.md > Bio Portal ObjectInterfaceState`): the
//! Production template, with Q Sabre, W Slinger, E a psionic unit, X and C.

use super::super::{InterfaceTemplate, PanelTemplate};
use super::Planned;

/// The Bio Portal's panel template: its W Slinger and E Psionic unit (TBD), not in the game yet, in their slots.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    planned: &[(1, Planned::Slinger), (2, Planned::PsionicUnit)],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
