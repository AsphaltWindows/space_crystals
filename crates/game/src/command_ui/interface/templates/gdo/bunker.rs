//! The Bunker's panel (`factions/gdo/structures/bunker.md > Placeholder stats`): the Structure base, its commands its
//! def's parts' (`super::super::PARTS`): its one door lets everyone out at once, so A is Eject All. While it is being
//! built, its site's panel has X, Cancel Construction (`super::super::site`).

use super::super::{InterfaceTemplate, PanelTemplate};

/// The Bunker's panel template.
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::Structure);
