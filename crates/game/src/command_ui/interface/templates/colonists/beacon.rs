//! The Beacon's panel (`factions/colonists/economy.md > Beacon > Beacon ObjectInterfaceState`): its DefaultState opens
//! the two Warp In menus, whose entries enter the Warp In's placement on the Beacon. No right-click.

use sc_sim::ObjectKind;

use super::super::{BuildMenu, InterfaceTemplate, PanelCommand, PanelTemplate};
use super::Planned;

/// The Beacon's panel template, with the commands the design names after it (`PanelCommand::name_on`): its menus, Q:
/// Warp In (Basic) and W: Warp In (Advanced), the Deployment Center's being Basic Construction and Advanced
/// Construction; and the Cancel of a Beacon under deployment (`factions/colonists/economy.md > Beacon Deployment >
/// While transforming: only Cancel`), which is a Beacon from the first frame (`sc_sim::transform`).
pub const TEMPLATE: PanelTemplate = PanelTemplate {
    names: &[
        (PanelCommand::BuildMenu(BuildMenu::Basic), "Warp In (Basic)"),
        (PanelCommand::BuildMenu(BuildMenu::Advanced), "Warp In (Advanced)"),
        (PanelCommand::CancelTransform, "Cancel Deployment"),
    ],
    ..PanelTemplate::of(InterfaceTemplate::Beacon)
};

/// `> Beacon ObjectInterfaceState > DefaultState`: Q Warp In (Basic) and W Warp In (Advanced), each a menu
/// (`PanelCommand::BuildMenu`, opened in `InterfaceState::BuildMenu`).
#[rustfmt::skip]
pub const GRID: [Option<PanelCommand>; 12] = {
    use PanelCommand::BuildMenu as Menu;
    [
        Some(Menu(BuildMenu::Basic)), Some(Menu(BuildMenu::Advanced)), None, None,
        None,                         None,                            None, None,
        None,                         None,                            None, None,
    ]
};

/// `> Beacon ObjectInterfaceState > Warp In (Basic)`: the economy and production menu; Z is Back
/// (`crate::command_ui::interface::panel`).
#[rustfmt::skip]
const WARP_IN_BASIC: [Option<PanelCommand>; 12] = {
    use ObjectKind::{BioPortal, EgressNode, RoboPortal};
    use PanelCommand::{Planned as P, WarpIn as W};
    use Planned::{AlloyFurnace, EssenceRefinery, FluxReactor};
    [
        Some(W(EgressNode)),   Some(W(RoboPortal)),      Some(W(BioPortal)),   None,
        Some(P(AlloyFurnace)), Some(P(EssenceRefinery)), Some(P(FluxReactor)), None,
        None,                  None,                     None,                 None,
    ]
};

/// `> Beacon ObjectInterfaceState > Warp In (Advanced)`: the tech buildings menu, the Skysling and the Plasma Turret
/// not in the game yet; Z is Back.
#[rustfmt::skip]
const WARP_IN_ADVANCED: [Option<PanelCommand>; 12] = {
    use ObjectKind::{
        ExophysicsEngine, FusionCore, NavigationSpire, PsionicAmplifier, RelayArray, StructuralAnalyzer,
    };
    use PanelCommand::{Planned as P, WarpIn as W};
    use Planned::{PlasmaTurret, Skysling};
    [
        Some(W(ExophysicsEngine)), Some(P(Skysling)),        Some(W(FusionCore)),       Some(P(PlasmaTurret)),
        Some(W(RelayArray)),       Some(W(NavigationSpire)), Some(W(PsionicAmplifier)), Some(W(StructuralAnalyzer)),
        None,                      None,                     None,                      None,
    ]
};

/// A Beacon's Warp In menu `menu`, slot by slot: every building of the design's menu shows, the ones not in the game
/// unavailable (`PanelCommand::Planned`). None for the Field Engineer's Construct menu, which a Beacon hasn't.
pub fn warp_in_menu(menu: BuildMenu) -> [Option<PanelCommand>; 12] {
    match menu {
        BuildMenu::Basic => WARP_IN_BASIC,
        BuildMenu::Advanced => WARP_IN_ADVANCED,
        BuildMenu::Construct => [None; 12],
    }
}
