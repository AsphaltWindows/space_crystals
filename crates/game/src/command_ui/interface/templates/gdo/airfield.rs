//! The Airfield's panel: the Production template, its right-click the rally point. Q is its recipe, the Hornet's, for
//! 150 Space Crystals and 2 Supplies: greyed while the bank holds less (`sc_sim::Reject::InsufficientSupplies`; the GDO
//! starts with 1) and while the Airfield is full, its assignments and the aircraft in its queue at 4
//! (`factions/gdo/structures/airfield.md > Aircraft Support`; `sc_sim::Reject::AirfieldFull`). W is its second recipe,
//! the Dragonfly's, for 175 Space Crystals and 4 Supplies, greyed so too, and while the player owns no Propulsion Labs,
//! its Unit Prerequisite (`sc_sim::Reject::Requires`, worded by `crate::command_ui::feedback::requires_text` as for
//! every one).

use super::super::{InterfaceTemplate, PanelTemplate};

/// The Airfield's panel template: the Production template, its recipes in Q and W.
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::Production);
