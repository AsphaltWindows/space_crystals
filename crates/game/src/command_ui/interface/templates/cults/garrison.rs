//! The Garrison's panel (`factions/cults/structures/garrison.md > Placeholder stats > Panel`). A lets everyone inside
//! out at once through its door (`sc_sim::HoldCommand::EjectAll`), greyed by the gate's refusal while it is empty
//! (`sc_sim::Reject::NothingInside`); X is its site's, as every site's (`super::super::SITE_GRID`). It is Groupable
//! (its placeholder stats), so an Eject All goes to every Garrison of the selection, a common command
//! (`super::super::super::is_common`), unlike a pool building's.

use super::super::{InterfaceTemplate, PanelTemplate};

/// The Garrison's panel template: the Structure base, its commands its def's parts' (`super::super::PARTS`).
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::Structure);
