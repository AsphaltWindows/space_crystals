//! An Arena setup's screen (`AppScreen::ArenaSetup`; `core/arena.md > Setup`): the map editor's terrain tools on the
//! fight's blank ground, what each side starts with kept beside the ground in the document
//! ([`EditorDoc::arena_setup`]), and the sim showing the fight as set up (`Sim::preview`). The editor's systems run
//! on it as on the map editor's screen, those of maps only left out (`EditorAction::map_only`); leaving it tears the
//! editor down as leaving the map editor does (`super::close_editing`).

use bevy::prelude::*;
use sc_sim::scenario::arena;
use sc_sim::{ArenaSide, ArenaStart, Faction, PlayerId, Scenario};

use super::doc::EditorDoc;
use super::{EditorEntry, open_editing};

/// The faction each side has until the player picks one. Placeholder (not in the design: the design has the player
/// pick each side's).
const FIRST_FACTION: Faction = Faction::Gdo;

/// On entering an Arena setup's screen, sets the editor up on a new setup (`super::open_editing`): the blank ground
/// (`arena::ground`) with two sides and nothing placed, side 1 the local player's. Closing the window asks nothing.
pub(crate) fn enter_arena(world: &mut World) {
    let revision = world.resource::<EditorEntry>().revision;
    let start = ArenaStart {
        sides: vec![ArenaSide::new(FIRST_FACTION), ArenaSide::new(FIRST_FACTION)],
    };
    let scenario = Scenario::arena(arena::ground(), start.clone());
    let doc = EditorDoc::arena_setup(revision, scenario.map.clone(), start);
    open_editing(world, doc, scenario, PlayerId(1));
}
