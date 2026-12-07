//! The Colonists' panels: the Beacon's, with its two Warp In menus ([`beacon`]), the Drone's ([`drone`]), the Egress
//! Node's ([`egress_node`]), and the one of an object that transforms ([`TRANSFORMING_GRID`]). The portals have the
//! Production template (`super::production_grid`), with their units not in the game yet in their slots
//! ([`robo_portal`], [`bio_portal`]: [`Planned`], `super::planned`).

pub mod beacon;
pub mod bio_portal;
pub mod egress_node;
pub mod heavy_portal;
pub mod robo_portal;

use sc_sim::{ObjectKind, transform};

use super::super::PanelCommand;
use super::Planned;

/// `factions/colonists/economy.md > Beacon Deployment > While transforming: only Cancel`, in X: the panel of their
/// group, the unfinished buildings of a type. A portal under Warp In adds its C, Set Rally Point.
#[rustfmt::skip]
pub const TRANSFORMING_GRID: [Option<PanelCommand>; 12] = [
    None, None,                                None, None,
    None, None,                                None, None,
    None, Some(PanelCommand::CancelTransform), None, None,
];

/// Whether objects of `kind` warp buildings in: the Beacon, with its Constructs List (`StructureDef::warp_in`).
pub(super) fn warps_in(kind: ObjectKind) -> bool {
    !transform::warp_in_recipes(kind).is_empty()
}
