//! The Field Engineer's panel (`factions/gdo/units/field_engineer.md > Placeholder stats`). Q and X are in their
//! BasicCombatUnitInterfaceState slots, as the Recruit's and the Agent's; D awaits its target as theirs does
//! (`PanelCommand::Repair`); W opens its Construct menu, a build menu of its own ([`BuildMenu::Construct`], opened in
//! `InterfaceState::BuildMenu` as the Recruit's two are): Q the Bunker, W the First Aid Tent, each its
//! `PanelCommand::Build`, which places the building's ghost as the Agent's Tunnel's does. Its
//! button reads `Constr`, the six letters a label has room for, and its hint W: Construct (`PanelCommand::label`,
//! `PanelCommand::name`). It carries no weapon, so its A is empty: the panel shows Attack there only while another
//! selected unit can attack (`systems/controls/interface.md > CommandPanel > Standard Slot Assignments`;
//! `super::super::attack_slot`). Its right-click is the sim's one rule, as every unit's
//! (`crate::command_ui::resolution::unit_right_click`).

use sc_sim::ObjectKind;

use super::super::{BuildMenu, InterfaceTemplate, PanelCommand, PanelTemplate};

/// Its W, the Construct menu.
const CONSTRUCT: PanelCommand = PanelCommand::BuildMenu(BuildMenu::Construct);

/// The Field Engineer's panel template.
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    slots: &[(1, CONSTRUCT)],
    // E: a unit with several builds gets the Advanced menu there (`parts::builds`), which its panel hasn't
    // (`factions/gdo/units/field_engineer.md > Placeholder stats`).
    without: &[2],
    menus: Some(menu),
    ..PanelTemplate::of(InterfaceTemplate::Unit)
};

/// Its Construct menu, slot by slot; Z is Back (`crate::command_ui::interface::panel`).
#[rustfmt::skip]
pub const CONSTRUCT_MENU: [Option<PanelCommand>; 12] = {
    use PanelCommand::Build as B;
    [
        Some(B(ObjectKind::Bunker)), Some(B(ObjectKind::FirstAidTent)), None, None,
        None,                        None,                              None, None,
        None,                        None,                              None, None,
    ]
};

/// The entries of its build menu `menu`, slot by slot: its Construct menu, the one its W opens; none for the others,
/// which it hasn't.
pub fn menu(menu: BuildMenu) -> [Option<PanelCommand>; 12] {
    match menu {
        BuildMenu::Construct => CONSTRUCT_MENU,
        BuildMenu::Basic | BuildMenu::Advanced => [None; 12],
    }
}
