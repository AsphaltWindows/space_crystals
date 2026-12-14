//! The Propulsion Labs' panel (`factions/gdo/structures/propulsion_labs.md > Panel`), built as Advanced Mechanics'
//! (`super::advanced_mechanics`):
//! - Q researches Reinforced Airframes' next level (`PanelCommand::Research`), shown as `In progress` while that level
//!   is queued or in progress at any of the player's structures, empty once Level 3 is completed, greyed by the gate
//!   while its player owns no structure it requires (`sc_sim::Reject::Requires`;
//!   `factions/gdo/structures/propulsion_labs.md > Level requirements`) or can't pay;
//! - W and E research its one-off technologies, Automated Rearming and Expanded Cargo Bay, each `In progress` while it
//!   is queued or in progress, its key empty once it is completed;
//! - X takes the last research off the queue with its full refund (`PanelCommand::CancelProduction`).
//!
//! No rally point: no unit leaves it.

use super::super::{InterfaceTemplate, PanelCommand, PanelTemplate};

/// The Propulsion Labs' panel template: the Structure base, its commands its def's parts' (`super::super::PARTS`); its
/// X is X: Cancel Upgrade, the research structures' standard slot (`core/tech_and_research.md > Research > Shared
/// Rules` 6).
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    names: &[(PanelCommand::CancelProduction, "Cancel Upgrade")],
    ..PanelTemplate::of(InterfaceTemplate::Structure)
};
