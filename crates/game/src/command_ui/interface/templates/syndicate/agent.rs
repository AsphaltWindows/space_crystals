//! The Agent's panel (`factions/syndicate/units/agent.md > Agent ObjectInterfaceState`). Its panel letters follow the
//! units' (the Unit Commands still name Build Tunnel on A, older than the letters). W enters the Tunnel's placement
//! (`PanelCommand::Build`), A awaits the target of an Attack, as BasicCombatUnitInterfaceState's does, and S awaits its
//! drop-off (`PanelCommand::DropOff`). D (`> DefaultState commands`) awaits its target as the Recruit's does
//! (`PanelCommand::Repair`): the panel's way to repair a Tunnel, which a right-click enters. A turret is ordered from a
//! Tunnel's ExpandMenu alone (`super::tunnel`). Its right-click (`> Right-Click Resolution`: Gather, Drop Off, Enter,
//! Repair, Attack, Move) is the sim's one rule, as every unit's (`crate::command_ui::resolution::unit_right_click`).

use super::super::{InterfaceTemplate, PanelCommand, PanelTemplate};

/// The Agent's panel template.
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::Agent);

/// `> Panel letters`, slot by slot: Q Move, A Attack and X Stop, as in BasicCombatUnitInterfaceState (their slots
/// there), W Build Tunnel, S Drop Off and D Repair, the Recruit's slots (`super::super::cults::recruit::GRID`).
#[rustfmt::skip]
pub const GRID: [Option<PanelCommand>; 12] = {
    use PanelCommand::{Attack, Build, DropOff, Move, Repair, Stop};
    use sc_sim::ObjectKind::Tunnel;
    [
        Some(Move),   Some(Build(Tunnel)), None,         None,
        Some(Attack), Some(DropOff),       Some(Repair), None,
        None,         Some(Stop),          None,         None,
    ]
};
