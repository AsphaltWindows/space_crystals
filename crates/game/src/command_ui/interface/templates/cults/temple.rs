//! The Temple's panel (`factions/cults/structures/temple.md > Placeholder stats`), also the Gunworks', the Grease
//! Pit's and the Scrap Hangar's (their keys come from their defs' parts, `factions/cults/structures/gunworks.md >
//! Research`, `factions/cults/structures/grease_pit.md > Research`, `factions/cults/structures/scrap_hangar.md >
//! Panel`):
//! - Q and W research their line's next level (`PanelCommand::Research`), at once, paid as it is queued: the grid holds
//!   each line's Level 1, which the panel shows as the line's next level, and as `In progress` while that level is
//!   queued or in progress at any of the player's structures (`PanelCommand::Researching`,
//!   `super::super::super::Conditions::key`). A line with both levels completed leaves its key empty
//!   (`core/tech_and_research.md > Research > Shared Rules`). Level 2 is greyed by the gate while its player owns no
//!   Cathedral (`sc_sim::Reject::Requires`), and both while the bank can't pay.
//! - A/S/D/F each send one Recruit of their kind out of the exit at once (`PanelCommand::ReleaseOne`;
//!   `factions/cults/structures/README.md > Choosing Recruits, Release and Eject All`), in the kind buttons' order
//!   (Plain, Constitution, Metabolism, Both), each with its count inside and greyed while there are none.
//! - V lets the staff out one at a time (`PanelCommand::EjectAll`), X takes the last research off the queue with its
//!   full refund (`PanelCommand::CancelProduction`; `core/tech_and_research.md > Research > Shared Rules`).
//!
//! No rally point, so no C and no right-click (`crate::command_ui::resolution::object_right_click`): **Placeholder (not
//! in the design: the Temple's panel has no C)**. It is Groupable: its commands go to every Temple of the ActiveGroup,
//! a Research to one of them, the one with the least work queued (`sc_sim::ProductionCommand::Research`), as a Train to
//! the Barracks.

use super::super::{InterfaceTemplate, PanelCommand, PanelTemplate};

/// The Temple's panel template: the Structure base, its commands its def's parts' (`super::super::PARTS`); its X is
/// X: Cancel Upgrade, the research structures' standard slot (`core/tech_and_research.md > Research > Shared Rules` 6).
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    names: &[(PanelCommand::CancelProduction, "Cancel Upgrade")],
    ..PanelTemplate::of(InterfaceTemplate::Structure)
};
