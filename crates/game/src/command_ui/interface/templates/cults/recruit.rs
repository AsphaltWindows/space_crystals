//! The Recruit's panel (`factions/cults/units/recruit.md > Recruit ObjectInterfaceState`): **Q** Move and **X** Stop,
//! as in BasicCombatUnitInterfaceState (their slots there); **W** Basic Construct and **E** Advanced Construct, which
//! enter the two Construct menus ([`super::construct_menu`]: `PanelCommand::BuildMenu`, opened in
//! `InterfaceState::BuildMenu`), whose buildings enter their placement, the Recruits' group Build
//! (`crate::command_ui::interface::Builder::Recruits`); **A** Attack, as BasicCombatUnitInterfaceState's Attack; **S**
//! Assist Construction, which awaits an own site (`PanelCommand::Assist`); and **D** Repair, which awaits a damaged own
//! building or vehicle (`PanelCommand::Repair`). The section's Unit Commands still name other letters for Construct,
//! older than the letters above them, which this follows. Its right-click (`> Right-Click Resolution`: Gather, Drop
//! Off, Enter, Assist, Repair, Attack, Move) is the sim's one rule, as every unit's
//! (`crate::command_ui::resolution::unit_right_click`). Recruits are Groupable: all the selected Recruits are the one
//! ActiveGroup that every command goes to.

use super::super::{BuildMenu, InterfaceTemplate, PanelCommand, PanelTemplate};

/// The Recruit's panel template, with the names the design gives its menus (`PanelCommand::name_on`), as the Deployment
/// Center's are: `Basic Construction` and `Advanced Construction`.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    names: &[
        (PanelCommand::BuildMenu(BuildMenu::Basic), "Basic Construct"),
        (PanelCommand::BuildMenu(BuildMenu::Advanced), "Advanced Construct"),
    ],
    menus: Some(super::construct_menu::grid),
    ..PanelTemplate::of(InterfaceTemplate::Unit)
};
