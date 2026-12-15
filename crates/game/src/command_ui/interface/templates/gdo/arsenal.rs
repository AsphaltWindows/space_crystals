//! The Arsenal's panel (`factions/gdo/structures/arsenal.md > Panel`), built as the Temple's research keys are
//! (`super::super::cults::temple`):
//! - Q, W and E research their line's next level (`PanelCommand::Research`): Missile Weapons, Barrel Weapons and Field
//!   Armor, at once, paid as it is queued, its Supplies with its Space Crystals. The grid holds each line's Level 1,
//!   which the panel shows as the line's next level, after the one queued or in progress at any of the player's
//!   structures, greyed meanwhile by the gate's reason (`super::super::super::Conditions::key`). A line whose Level 3
//!   is completed or queued leaves its key empty (`core/tech_and_research.md > Research > Research buttons`). A level
//!   is greyed by the gate while its player owns no structure it requires (`sc_sim::Reject::Requires`;
//!   `factions/gdo/structures/arsenal.md > Level requirements`) or can't pay.
//! - X takes the last research off the queue with its full refund (`PanelCommand::CancelProduction`;
//!   `core/tech_and_research.md > Research > Shared Rules`).
//!
//! No rally point: no unit leaves it.

use super::super::{InterfaceTemplate, PanelCommand, PanelTemplate};

/// The Arsenal's panel template: the Structure base, its commands its def's parts' (`super::super::PARTS`); its X is
/// X: Cancel Upgrade, the research structures' standard slot (`core/tech_and_research.md > Research > Shared Rules` 6).
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    names: &[(PanelCommand::CancelProduction, "Cancel Upgrade")],
    ..PanelTemplate::of(InterfaceTemplate::Structure)
};
