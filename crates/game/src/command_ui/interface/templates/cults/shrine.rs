//! The Shrine's panel (`factions/cults/structures/shrine.md > Placeholder stats`): Health regeneration on Q, Energy
//! regeneration on W, a release of one Recruit of a kind on A, S, D and F, and Eject All on V.
//! - Q and W await their point (`PanelCommand::Cast`), where a left-click on a point the player sees now casts the
//!   ability there from this Shrine (`sc_sim::Command::Cast`); a click out of vision is an invalid target
//!   (`crate::command_ui::resolution::target_resolution`). Each is greyed while the Shrine hasn't the energy it costs
//!   (`sc_sim::Sim::can_cast`), its cost in the InfoPanel's hint.
//! - A/S/D/F each send one participant of their kind out of the exit at once (`PanelCommand::ReleaseOne`;
//!   `factions/cults/structures/README.md > Choosing Recruits, Release and Eject All`), in the kind buttons' order
//!   (Plain, Constitution, Metabolism, Both), each with its count inside and greyed while there are none, as the
//!   Temple's (`super::temple`).
//! - V lets the participants out one at a time (`PanelCommand::EjectAll`).
//!
//! No rally point, so no C and no right-click (`crate::command_ui::resolution::object_right_click`): **Placeholder (not
//! in the design: the Shrine's panel has no C)**, as the Temple's. It is Ungroupable: the ActiveGroup is the one Shrine
//! Tabbed to, whose energy a cast spends.

use super::super::{InterfaceTemplate, PanelTemplate};

/// The Shrine's panel template: the Structure base, its commands its def's parts' (`super::super::PARTS`).
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::Structure);
