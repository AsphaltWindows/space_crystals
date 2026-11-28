//! The Drone's panel (`factions/colonists/units/drone.md > Drone ObjectInterfaceState`): Q Move, W Deploy, S Set
//! Drop-off, X Stop. It is unarmed, so its A is empty: the panel shows Attack there only while another selected unit
//! can attack (`systems/controls/interface.md > CommandPanel > Standard Slot Assignments`;
//! `super::super::attack_slot`). Its right-click (`factions/colonists/units/drone.md > Drone ObjectInterfaceState >
//! Right-Click Resolution`: Gather, Drop Off, Move, Follow) is the sim's one rule, as every unit's
//! (`crate::command_ui::resolution::unit_right_click`).

use super::super::{InterfaceTemplate, PanelCommand, PanelTemplate};

/// The Drone's panel template.
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::Drone);

/// `factions/colonists/units/drone.md > Drone ObjectInterfaceState > DefaultState commands`: Q Move and X Stop, as in
/// BasicCombatUnitInterfaceState, W Deploy, and S Set Drop-off, which awaits its drop-off
/// (AwaitingTarget\[SetDropOffLocation\]). The section's grid and Unit Commands still put Deploy on A, older than the
/// letters beside them, which this follows.
#[rustfmt::skip]
pub const GRID: [Option<PanelCommand>; 12] = {
    use PanelCommand::{Deploy, Move, SetDropOff, Stop};
    [
        Some(Move), Some(Deploy),     None, None,
        None,       Some(SetDropOff), None, None,
        None,       Some(Stop),       None, None,
    ]
};
