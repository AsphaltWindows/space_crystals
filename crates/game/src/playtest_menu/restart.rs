//! The playtest menu's Restart (`core/game_rules.md > Playtest menu (temporary)`): in-process, the running game's
//! [`Launch`] started again ([`start_game`]), as a fresh launch of it would start it, so that it plays out the same.
//! What a start resets and what it keeps: `crate::front_end::launch`. The new game keeps its own replay
//! (`crate::replay::record`).

use bevy::prelude::*;

use crate::front_end::launch::{Launch, leave_game, start_game};

/// Starts the game over as it was launched (module docs), after the local player's leave of the running game
/// (`crate::front_end::launch`: leaving is a defeat).
pub(crate) fn restart(world: &mut World) {
    leave_game(world);
    let mut launch = world.resource::<Launch>().clone();
    launch.restarts += 1;
    let restarts = launch.restarts;
    start_game(world, launch);
    info!("The game restarted ({restarts} so far)");
}
