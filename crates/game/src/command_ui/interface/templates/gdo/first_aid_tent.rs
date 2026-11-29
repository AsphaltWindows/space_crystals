//! The First Aid Tent's panel (`factions/gdo/structures/first_aid_tent.md > Placeholder stats`): the Structure base,
//! with no command once it is built; while it is being built, its site's panel has X, Cancel Construction
//! (`super::super::site`).

use super::super::{InterfaceTemplate, PanelTemplate};

/// The First Aid Tent's panel template.
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::Structure);
