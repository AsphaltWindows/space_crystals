//! The Vehicle Assembly's panel (`factions/syndicate/structures/vehicle_assembly.md > Placeholder stats`): the
//! Production template, as the Hideout's ([`super::hideout`]); its right-click sets the rally point. Q, W, E and R are
//! its recipes, the Assault Bike's, the Shadebringer's, the Laser Battery's and the Subterranean Transport's, trained
//! into the Tunnel Network, W greyed while the player owns no Vault (`sc_sim::Reject::Requires`), and R while it owns
//! no Forge (`factions/syndicate/units/subterranean_transport.md > TechPrerequisite`); E is the Laser Battery's, behind
//! an Optics Lab.

use sc_sim::ObjectKind;

use super::super::{InterfaceTemplate, PanelTemplate};

/// The Vehicle Assembly's panel template: the Production template, its recipes in Q, W and E (the Laser Battery's Train
/// in E and the Transport's in R, past the Production template's three).
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    trains: &[(2, ObjectKind::LaserBattery), (3, ObjectKind::SubterraneanTransport)],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
