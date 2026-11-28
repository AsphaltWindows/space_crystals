//! The Tunnel's EjectMenu (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`) (`> EjectMenu`). Its
//! tiles take the grid's slots in the order of the sim's list (`sc_sim::defs::EJECT_MENU_ORDER`), every slot but Z's,
//! which is Back. Each type holds its slot whether or not any of it is inside: one with none shows a count of 0,
//! greyed, and so does one this Tunnel's tier doesn't let out and one whose every unit only just walked in, each with
//! the gate's reason (`crate::command_ui::Conditions`).
//!
//! A unit of a type not in the list is never inside in a game: only a debug game puts another faction's units in the
//! network (the sim's Enter takes any unit of the Tunnel's owner). Placeholder (not in the design): such a type has no
//! tile.

use sc_sim::ObjectKind;
use sc_sim::defs::EJECT_MENU_ORDER;

use super::super::{PanelCommand, slot_index};
use crate::input::CommandSlot;

/// The slots the tiles take, in order: Q, W, E, R, A, S, D, F, X, C, V, every slot of the grid but Back's, Z
/// (`systems/controls/interface.md > Standard Slot Assignments > Z`). The ExpandMenu's entries take them alike
/// (`super::expand_menu`).
pub(super) fn tile_slots() -> impl Iterator<Item = usize> {
    CommandSlot::all()
        .filter(|&slot| slot != CommandSlot::BACK)
        .map(slot_index)
}

/// The unit types of the menu, in their slots' order: the sim's list (module docs).
pub fn kinds() -> &'static [ObjectKind] {
    EJECT_MENU_ORDER
}

/// The EjectMenu, slot by slot (`CommandSlot::all` order): an Eject tile for each unit type of the list, from Q on
/// ([`grid_of`]).
pub fn grid() -> [Option<PanelCommand>; 12] {
    grid_of(kinds())
}

/// The EjectMenu of the unit types `kinds`, slot by slot: their tiles in the order of [`tile_slots`], as many as it
/// has.
pub fn grid_of(kinds: &[ObjectKind]) -> [Option<PanelCommand>; 12] {
    let mut grid = [None; 12];
    debug_assert!(
        kinds.len() <= tile_slots().count(),
        "the EjectMenu has 11 tiles at most"
    );
    for (slot, &kind) in tile_slots().zip(kinds) {
        grid[slot] = Some(PanelCommand::Eject(kind));
    }
    grid
}
