//! The Aerospace Assembly's panel (`factions/syndicate/structures/aerospace_assembly.md > Placeholder stats`): the
//! Production template, as the Hideout's ([`super::hideout`]); its right-click sets the rally point. Q is its recipe,
//! the Phantom's, trained into the Tunnel Network behind an Optics Lab, which the gate greys it for; E trains the
//! Prism, greyed by the gate without an Orbital Command; W holds the unit it doesn't train yet, not available
//! ([`Planned`]): the Specter, whose recipe takes its slot when it goes in.

use sc_sim::ObjectKind;

use super::super::{InterfaceTemplate, PanelTemplate, Planned};

/// The Aerospace Assembly's panel template: the Production template, its recipes in Q and E (the Prism's Train in E,
/// past W), its unit not in the game yet in W.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    planned: &[(1, Planned::Specter)],
    trains: &[(2, ObjectKind::Prism)],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
