//! The Factory's panel (`factions/gdo/structures/factory.md > Placeholder stats`): the Production template, as the
//! Barracks' ([`super::barracks`]); its right-click sets the rally point. Q and W are its first recipes, in its
//! `Produces` order: the Raptor's, and the Twister's, greyed while the bank holds less than its Supply. R is the
//! Artillery Rig's, greyed while its owner has no Advanced Mechanics (the gate's `sc_sim::Reject::Requires`) and while
//! the bank holds less than its 5 Supplies. E is the Prospector's, greyed as R is, while its owner has no Advanced Mechanics
//! and while the bank holds less than its 8 Supplies.

use sc_sim::ObjectKind;

use super::super::{InterfaceTemplate, PanelTemplate};

/// The Factory's panel template: the Production template, the Prospector's Train in E and the Artillery Rig's in R,
/// the Raptor and the Twister taking Q and W, the first slots left.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    trains: &[(2, ObjectKind::Prospector), (3, ObjectKind::ArtilleryRig)],
    ..PanelTemplate::of(InterfaceTemplate::Production)
};
