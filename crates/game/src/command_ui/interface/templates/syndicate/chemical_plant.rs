//! The Chemical Plant's panel (`factions/syndicate/structures/chemical_plant.md > Research > Panel`), built as the Propulsion Labs'
//! (`super::super::gdo::propulsion_labs`):
//! - Q researches Explosive Weapons' next level, W and E its one-offs, Pressurized Tanks and Concussive Charges (`PanelCommand::Research`, its keys in its research's order, `sc_sim::defs::structures::ResearchDef::techs`),
//!   each `In progress` while queued or in progress, empty once completed, greyed by the gate while a requirement is
//!   missing (`sc_sim::Reject::Requires`, `sc_sim::Reject::RequiresTunnelTier`) or its player can't pay;
//! - X takes the last research off the queue with its full refund (`PanelCommand::CancelProduction`).
//!
//! No rally point: no unit leaves it.

use super::super::{InterfaceTemplate, PanelCommand, PanelTemplate};

/// The Chemical Plant's panel template: the Structure base, its commands its def's parts' (`super::super::PARTS`); its X is
/// X: Cancel Upgrade, the research structures' standard slot (`core/tech_and_research.md > Research > Shared Rules` 6).
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    names: &[(PanelCommand::CancelProduction, "Cancel Upgrade")],
    ..PanelTemplate::of(InterfaceTemplate::Structure)
};
