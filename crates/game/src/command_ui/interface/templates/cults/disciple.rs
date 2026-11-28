//! The Disciple's panel (`factions/cults/units/disciple.md > Placeholder stats`): the BasicCombatUnit template, whose
//! attack commands it has no weapon for are greyed (Attack: `super::super::super::Conditions`, as the Modes have it;
//! Attack Ground: `super::super::can_target_ground`), and its spells: in R, Shroud, and in F, Mirage (`> Mirage
//! numbers`). The grid puts each in its slot for a unit that casts it, as it does the units' other abilities
//! (`super::super::grid`, `crate::command_ui::interface::PanelCommand::Shroud`,
//! `crate::command_ui::interface::PanelCommand::Mirage`). The Disciple is Ungroupable, its type's data
//! (`sc_sim::defs::ObjectDef::groupable`), so that R and F go to the one Disciple of the ActiveGroup. An illusion
//! (`sc_sim::mirage`) is a Disciple and has its panel, R and F greyed (`sc_sim::Reject::IllusionsCantCast`).

use super::super::{InterfaceTemplate, PanelTemplate};

/// The Disciple's panel template: the BasicCombatUnit's, its R and F added by the grid.
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::BasicCombatUnit);
/// `systems/combat.md > AttackType > CanTargetGround`, derived from the AttackType: the sim's rule, which its gate
/// takes an Attack Ground by.
pub use sc_sim::combat::can_target_ground;
