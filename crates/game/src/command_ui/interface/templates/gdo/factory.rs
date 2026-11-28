//! The Factory's panel (`factions/gdo/structures/factory.md > Placeholder stats`): the Production template, as the
//! Barracks' ([`super::barracks`]); its right-click sets the rally point. Q and W are its first recipes, in its
//! `Produces` order: the Raptor's, and the Twister's, greyed while the bank holds less than its Supply. R is the
//! Artillery Rig's, greyed while its owner has no Advanced Mechanics (the gate's `sc_sim::Reject::Requires`) and while
//! the bank holds less than its 5 Supplies. E holds the Prospector, which it doesn't train yet, not available
//! ([`Planned`]); its recipe, behind Advanced Mechanics, takes its slot when it goes in.

use sc_sim::ObjectKind;

use super::super::{InterfaceTemplate, PanelTemplate, Planned};

/// The Factory's panel template: the Production template, the Artillery Rig's Train in R, the Raptor and the Twister
/// taking Q and W, the first slots left, and the Prospector, not in the game yet, in E.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    trains: &[(3, ObjectKind::ArtilleryRig)],
    planned: &[(2, Planned::Prospector)],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
