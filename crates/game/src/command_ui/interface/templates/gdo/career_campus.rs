//! The Career Campus's panel (`factions/gdo/structures/career_campus.md > Panel`), built as the Arsenal's
//! (`super::arsenal`):
//! - Q, W and E research its one-off technologies (`PanelCommand::Research`): Shield Training, Mechanical Expertise and
//!   Improved Communications, at once, paid as it is queued, its Supplies with its Space Crystals. A key is empty once
//!   its technology is queued or in progress at any of the player's structures, and once it is completed; cancelling it
//!   brings it back (`super::super::super::Conditions::key`; `core/tech_and_research.md > Research > Research
//!   buttons`).
//! - X takes the last research off the queue with its full refund (`PanelCommand::CancelProduction`;
//!   `core/tech_and_research.md > Research > Shared Rules`).
//!
//! No rally point: no unit leaves it.

use super::super::{InterfaceTemplate, PanelCommand, PanelTemplate};

/// The Career Campus's panel template: the Structure base, its commands its def's parts' (`super::super::PARTS`); its X is
/// X: Cancel Upgrade, the research structures' standard slot (`core/tech_and_research.md > Research > Shared Rules` 6).
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    names: &[(PanelCommand::CancelProduction, "Cancel Upgrade")],
    ..PanelTemplate::of(InterfaceTemplate::Structure)
};
