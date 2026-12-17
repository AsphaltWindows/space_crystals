//! The fight's choices on an Arena setup's screen (`core/arena.md > The fight`): the side the player plays, the combat
//! AI playing the other, and how the AI fights. They are kept outside the setup's document, as a play-test's are
//! (`crate::editor::playtest::PlayTestSetup`): choosing them is no edit of the setup, and undo leaves them alone. The
//! setup's file holds them, so a change of them is an unsaved change of the setup (`EditorDoc::mark_unsaved`).
//! Placeholder (Q0305): unsaved changes of a setup are guarded as a map's.

use bevy::prelude::*;
use sc_ai::CombatMode;
use sc_sim::PlayerId;
use serde::{Deserialize, Serialize};

use crate::editor::actions::Editor;

/// The fight's choices: the side the player plays and the combat AI's mode. A saved setup's file holds them
/// (`crate::editor::files::ArenaSetup`).
#[derive(Resource, Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArenaFight {
    /// The side the player plays (side `n` is player `n`'s); the combat AI plays the other.
    pub played: PlayerId,
    #[serde(with = "CombatModeDef")]
    pub mode: CombatMode,
}

impl Default for ArenaFight {
    /// Side 1 against an attack-moving AI. Placeholder (not in the design: the design has the player choose both).
    fn default() -> Self {
        Self {
            played: PlayerId(1),
            mode: CombatMode::AttackMove,
        }
    }
}

impl ArenaFight {
    /// The status line's words for the choices.
    pub fn describe(&self) -> String {
        format!(
            "You play side {} against the AI ({})",
            self.played.0,
            mode_label(self.mode).to_lowercase()
        )
    }
}

/// The combat AI's modes, in the order the panel lists them.
pub const MODES: [CombatMode; 2] = [CombatMode::AttackMove, CombatMode::Hold];

/// A mode's name on its button.
pub fn mode_label(mode: CombatMode) -> &'static str {
    match mode {
        CombatMode::AttackMove => "Attack-move",
        CombatMode::Hold => "Hold position",
    }
}

/// `CombatMode`'s serde form, for the editor's actions (`crate::editor::actions::EditorAction::SetCombatMode`) and a
/// saved setup's file: the AI's crate has no serde.
#[derive(Serialize, Deserialize)]
#[serde(remote = "CombatMode")]
pub enum CombatModeDef {
    AttackMove,
    Hold,
}

impl Editor<'_> {
    /// The player plays `side`, which the setup must have.
    pub(in crate::editor) fn set_played_side(&mut self, side: PlayerId) {
        let sides = self.doc.arena().map_or(0, |a| a.sides.len());
        if !(1..=sides).contains(&usize::from(side.0)) {
            self.status.warn(format!("There is no side {}", side.0));
            return;
        }
        if self.fight.played != side {
            self.fight.played = side;
            self.doc.mark_unsaved();
        }
    }

    pub(in crate::editor) fn set_combat_mode(&mut self, mode: CombatMode) {
        if self.fight.mode != mode {
            self.fight.mode = mode;
            self.doc.mark_unsaved();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The actions' serde form names the modes as the AI's crate does.
    #[test]
    fn modes_round_trip_through_serde() {
        #[derive(Serialize, Deserialize, PartialEq, Debug)]
        struct Wrapped(#[serde(with = "CombatModeDef")] CombatMode);
        for mode in MODES {
            let json = serde_json::to_string(&Wrapped(mode)).unwrap();
            assert_eq!(json, format!("\"{mode:?}\""));
            assert_eq!(serde_json::from_str::<Wrapped>(&json).unwrap(), Wrapped(mode));
        }
    }
}
