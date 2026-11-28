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
    ..PanelTemplate::of(InterfaceTemplate::Recruit)
};

/// `> DefaultState commands`, slot by slot: Q Move, W Basic Construct, E Advanced Construct; A Attack, S Assist
/// Construction, D Repair; X Stop.
#[rustfmt::skip]
pub const GRID: [Option<PanelCommand>; 12] = {
    use PanelCommand::{Assist, Attack, Move, Repair, Stop};
    const BASIC: PanelCommand = PanelCommand::BuildMenu(BuildMenu::Basic);
    const ADVANCED: PanelCommand = PanelCommand::BuildMenu(BuildMenu::Advanced);
    [
        Some(Move),   Some(BASIC),  Some(ADVANCED), None,
        Some(Attack), Some(Assist), Some(Repair),   None,
        None,         Some(Stop),   None,           None,
    ]
};
