//! The Aerospace Assembly's panel (`factions/syndicate/structures/aerospace_assembly.md > Placeholder stats`): the
//! Production template, as the Hideout's ([`super::hideout`]); its right-click sets the rally point. Its recipes, in
//! Q, W and E, train the Phantom, the Specter and the Prism into the Tunnel Network, each greyed by the gate without
//! its prerequisites.

use super::super::{InterfaceTemplate, PanelTemplate};

/// The Aerospace Assembly's panel template: the Production template, its recipes in Q, W and E.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
