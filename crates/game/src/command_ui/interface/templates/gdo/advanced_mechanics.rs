//! Advanced Mechanics' panel (`factions/gdo/structures/advanced_mechanics.md > Panel`), built as the Arsenal's
//! (`super::arsenal`):
//! - Q and W research their line's next level (`PanelCommand::Research`): Vehicle Plating and Reinforced Structures,
//!   at once, paid as it is queued, its Supplies with its Space Crystals. The grid holds each line's Level 1, which the
//!   panel shows as the line's next level, and as `In progress` while that level is queued or in progress at any of
//!   the player's structures. A line with its Level 3 completed leaves its key empty. A level is greyed by the gate
//!   while its player owns no structure it requires (`sc_sim::Reject::Requires`;
//!   `factions/gdo/structures/advanced_mechanics.md > Level requirements`) or can't pay.
//! - E and R research its one-off technologies, Reinforced Barrels and Advanced Minelaying, as the Career Campus's
//!   (`super::career_campus`): each shows `In progress` while it is queued or in progress at any of the player's
//!   structures, and its key is empty once it is completed.
//! - X takes the last research off the queue with its full refund (`PanelCommand::CancelProduction`).
//!
//! No rally point: no unit leaves it.

use super::super::{InterfaceTemplate, PanelCommand, PanelTemplate};

/// Advanced Mechanics' panel template: the Structure base, its commands its def's parts' (`super::super::PARTS`); its X
/// is X: Cancel Upgrade, the research structures' standard slot (`core/tech_and_research.md > Research > Shared Rules`
/// 6).
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    names: &[(PanelCommand::CancelProduction, "Cancel Upgrade")],
    ..PanelTemplate::of(InterfaceTemplate::Structure)
};
