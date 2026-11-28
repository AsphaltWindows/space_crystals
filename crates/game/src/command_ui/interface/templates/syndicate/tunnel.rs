//! The Tunnel's panel (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`). Its panel letters. Q
//! upgrades the Tunnel at once, W opens the ExpandMenu (`super::expand_menu`), E the EjectMenu (`super::eject_menu`),
//! and X cancels the Tunnel's operation, an upgrade or an expansion. No right-click.

use super::super::{InterfaceTemplate, PanelCommand, PanelTemplate};

/// The Tunnel's panel template.
pub const TEMPLATE: PanelTemplate = PanelTemplate::of(InterfaceTemplate::Tunnel);

/// `> Tunnel ObjectInterfaceState`'s panel letters, slot by slot: Q Upgrade Tunnel, which upgrades to the next tier,
/// greyed with the gate's reason (already Tier 3, an operation under way, the Supplies, or something blocking its
/// larger area: `sc_sim::Sim::can_upgrade`); W Expand Tunnel, which enters ExpandMenu; E Eject, which enters EjectMenu;
/// and X Cancel, of the Tunnel's operation, greyed while it performs none.
#[rustfmt::skip]
pub const GRID: [Option<PanelCommand>; 12] = {
    use PanelCommand::{CancelOperation, EjectMenu, ExpandMenu, UpgradeTunnel};
    [
        Some(UpgradeTunnel), Some(ExpandMenu),      Some(EjectMenu), None,
        None,                None,                  None,            None,
        None,                Some(CancelOperation), None,            None,
    ]
};
