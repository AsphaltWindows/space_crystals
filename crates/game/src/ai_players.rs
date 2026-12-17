//! Computer players in the client (`core/game_rules.md > Computer players (playtest tool)`;
//! `docs/architecture/computer-players.md > Computer players`): `--ai 2`, `--ai 1,2:passive`.
//!
//! - [`AiPlayers`]: one `sc_ai::Ai` for each player of `--ai`, made from the game as it starts.
//! - **An Arena fight's combat AI** (`core/arena.md > The fight`; `sc_ai::CombatAi`): [`AiPlayers`] keeps the
//!   combat AIs in a second list beside the full computer players, each made from a [`CombatSlot`] (its player and
//!   its `sc_ai::CombatMode`) by [`AiPlayers::fight`]; a game's [`AiPlayers::start`] makes none. They think as the
//!   full ones do, after them, and their players are computer players' as theirs are ([`AiPlayers::controls`]).
//! - **Thinking**: in `FixedUpdate`, before the step (and after QA's `--commands`), each computer player
//!   gives its commands for the coming tick into [`PendingCommands`], once for each tick the sim steps:
//!   none while it is paused or held, and none once its player is defeated or the game is over
//!   (`sc_ai::Ai::think`). The step records them with every other command
//!   ([`crate::sim_driver::RecordedInputs`]), so the replay plays them back. A replay's playback never
//!   has computer players: its recorded commands are theirs (`crate::cli` refuses `--ai` with
//!   `--replay`).
//! - **Each start of a game** (`crate::front_end::launch::start_game`, the playtest menu's Restart included)
//!   makes new computer players from its launch's slots and profiles, for the new game at its tick 0
//!   ([`AiPlayers::start`]); leaving the game removes them.
//! - **The local player's input**: while the local player is a computer player's, the command flow's
//!   input (`CommandUiSystems::Input`: keyboard, mouse and the command panel) doesn't run, so the client
//!   gives that player no command; selecting and looking still work. The debug player switch (F2) still
//!   changes the local player, and the top bar says the player is a computer's
//!   (`crate::hud::TopBarNote::Computer`).

use bevy::prelude::*;
use sc_ai::{Ai, CombatAi, CombatMode, Profile};
use sc_sim::{PlayerId, Scenario};

use crate::command_ui::CommandUiSystems;
use crate::qa::inject_commands;
use crate::sim_driver::{LocalPlayer, PendingCommands, SimControl, SimRes, StepSim};

/// One computer player of `--ai`: the player it plays, and how.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AiSlot {
    pub player: PlayerId,
    pub profile: Profile,
}

/// One combat AI of an Arena fight (module docs): the player it plays, and in which mode.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CombatSlot {
    pub player: PlayerId,
    pub mode: CombatMode,
}

/// The game's computer players (module docs), in `--ai`'s order, and an Arena fight's combat AIs.
#[derive(Resource, Debug, Default)]
pub struct AiPlayers {
    players: Vec<Ai>,
    /// The combat AIs ([`AiPlayers::fight`]), in their slots' order.
    combat: Vec<CombatAi>,
}

impl AiPlayers {
    /// A computer player for each of `slots`, for the game of `scenario` that `sim` runs, from its start. The command
    /// line checked the slots against the game (`sc_ai::can_play`); one that can't play it anyway is left out, and
    /// logged.
    pub fn start(slots: &[AiSlot], scenario: &Scenario, sim: &SimRes) -> Self {
        let mut players = Vec::new();
        for slot in slots {
            match Ai::new(scenario, sim, slot.player, slot.profile) {
                Ok(ai) => players.push(ai),
                Err(error) => error!("--ai: {error}"),
            }
        }
        Self {
            players,
            combat: Vec::new(),
        }
    }

    /// A combat AI for each of `slots`, for an Arena fight from its start (module docs); no full computer player.
    pub fn fight(slots: &[CombatSlot]) -> Self {
        Self {
            players: Vec::new(),
            combat: (slots.iter())
                .map(|slot| CombatAi::new(slot.player, slot.mode))
                .collect(),
        }
    }

    /// Whether a computer player, a full one or a combat AI, plays `player`.
    pub fn controls(&self, player: PlayerId) -> bool {
        self.get(player).is_some() || self.combat.iter().any(|ai| ai.player() == player)
    }

    /// The computer player that plays `player`, if one does.
    pub fn get(&self, player: PlayerId) -> Option<&Ai> {
        self.players.iter().find(|ai| ai.player() == player)
    }

    /// The computer players' slots, in `--ai`'s order.
    pub fn slots(&self) -> Vec<AiSlot> {
        (self.players.iter())
            .map(|ai| AiSlot {
                player: ai.player(),
                profile: ai.profile(),
            })
            .collect()
    }

    /// The combat AIs' slots, in their slots' order ([`AiPlayers::fight`]).
    pub fn combat_slots(&self) -> Vec<CombatSlot> {
        (self.combat.iter())
            .map(|ai| CombatSlot {
                player: ai.player(),
                mode: ai.mode(),
            })
            .collect()
    }
}

/// Plays a game's computer players (module docs): those of the [`AiPlayers`] its launch inserts
/// (`crate::front_end::launch`), none while it isn't there. Added after the sim driver.
pub struct AiPlayersPlugin;

impl Plugin for AiPlayersPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(Update, CommandUiSystems::Input.run_if(local_player_is_human))
            .add_systems(
                FixedUpdate,
                think
                    .before(StepSim)
                    .after(inject_commands)
                    .run_if(resource_exists::<AiPlayers>),
            );
    }
}

/// Whether the local player is nobody's computer player's: only then does the command flow's input run.
pub fn local_player_is_human(player: Res<LocalPlayer>, ais: Option<Res<AiPlayers>>) -> bool {
    ais.is_none_or(|ais| !ais.controls(player.0))
}

/// Each computer player's commands for the coming tick, if the sim steps to it now (module docs).
fn think(mut ais: ResMut<AiPlayers>, sim: Res<SimRes>, control: Res<SimControl>, mut pending: ResMut<PendingCommands>) {
    if !control.may_step(&sim) {
        return;
    }
    for ai in &mut ais.players {
        pending.0.extend(ai.think(&sim));
    }
    for ai in &mut ais.combat {
        pending.0.extend(ai.think(&sim));
    }
}
