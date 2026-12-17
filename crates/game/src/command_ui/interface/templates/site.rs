//! The panel of a site under construction (`sc_sim::Object::is_site`), whatever its type: a Tunnel an Agent builds
//! (`factions/syndicate/units/agent.md > While the Tunnel is under construction`), an expansion a Tunnel builds, its
//! Laser Turret among them, and a Cults building its Recruits build. It is keyed on the site, not on its kind: the
//! unfinished objects of a type form a group of their own, and a site's is this panel
//! (`super::super::Conditions::site`). A building that takes rally points adds its C, Set Rally Point, on a
//! site and while it transforms alike, but a Tunnel's site, X alone ([`unfinished_grid`]).

use sc_sim::ObjectKind;
use sc_sim::production::takes_rally_unfinished;

use super::{PanelCommand, TRANSFORMING_GRID, slot_index};
use crate::input::CommandSlot;

/// `factions/syndicate/units/agent.md > Cancel Construction`, and nothing else; a building that takes rally points adds
/// its C ([`unfinished_grid`]).
#[rustfmt::skip]
pub const SITE_GRID: [Option<PanelCommand>; 12] = [
    None, None,                                   None, None,
    None, None,                                   None, None,
    None, Some(PanelCommand::CancelConstruction), None, None,
];

/// The panel of an unfinished building of type `kind`: a site's ([`SITE_GRID`], `site`) or a transforming building's
/// ([`TRANSFORMING_GRID`]), its Cancel in X, and for a building that takes rally points unfinished
/// (`sc_sim::production::takes_rally_unfinished`, the gate's rule: not a Tunnel) its C, which enters
/// AwaitingTarget\[SetRallyPoint\] as on the finished building.
pub fn unfinished_grid(kind: ObjectKind, site: bool) -> [Option<PanelCommand>; 12] {
    let mut grid = if site { SITE_GRID } else { TRANSFORMING_GRID };
    if takes_rally_unfinished(kind) {
        grid[slot_index(CommandSlot::RALLY_POINT)] = Some(PanelCommand::SetRallyPoint);
    }
    grid
}
