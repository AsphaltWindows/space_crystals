//! The Pilgrim's panel (`factions/cults/units/pilgrim.md > Carrying`, `> Placeholder stats`): **R: Drop**, **F: Unload
//! All**, and a glider's usual commands.
//! **Placeholder (the letters, not in the design)**, as the Supply Chopper's: Q Move, E Hold Position and X Stop, the
//! BasicCombatUnitInterfaceState's slots; its A is the selection's ([`super::super::attack_slot`]; it is unarmed).
//! - **R, Drop** ([`PanelCommand::Drop`]) awaits a point, anywhere on the map, queueable; greyed only for a unit with
//!   no
//!   Paradrop (`sc_sim::Reject::LacksAbility`): an empty Pilgrim may Drop.
//! - **F, Unload All** ([`PanelCommand::UnloadAll`]), at once, queueable; greyed while the gate refuses it: no one
//!   aboard (`sc_sim::Reject::NothingInside`) or not docked (`sc_sim::Reject::NotDocked`).
//!
//! Its right-click is the sim's one rule, as every unit's: Land on an own Airstrip (`Rule::Land`), Enter for the Cults'
//! infantry (`Rule::Enter`: the gate refuses it unless the Pilgrim is docked, "Not docked"). The passengers show as
//! pips
//! over its HP bar, to its owner (`crate::combat_effects::HpBar::passengers`).

use super::super::{InterfaceTemplate, PanelCommand, PanelTemplate};

/// The Pilgrim's panel template.
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::Pilgrim);

/// Its DefaultState commands, slot by slot: Q Move, E Hold Position, R Drop; F Unload All; X Stop.
#[rustfmt::skip]
pub const GRID: [Option<PanelCommand>; 12] = {
    use PanelCommand::{Drop, HoldPosition, Move, Stop, UnloadAll};
    [
        Some(Move), None,       Some(HoldPosition), Some(Drop),
        None,       None,       None,               Some(UnloadAll),
        None,       Some(Stop), None,               None,
    ]
};
