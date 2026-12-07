//! The Bio Portal's panel (`factions/colonists/structures/bio_portal.md > Bio Portal ObjectInterfaceState`): the
//! Production template, with Q Legionnaire (Sabre), W Slinger (Missile), E a psionic unit, X and C.

use super::super::{InterfaceTemplate, PanelTemplate};
use super::Planned;

/// The Bio Portal's panel template: its E Psionic unit (TBD), not in the game yet, in its slot.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    planned: &[(2, Planned::PsionicUnit)],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
