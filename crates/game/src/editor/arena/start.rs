//! Starting an Arena setup's fight (`core/arena.md > The fight`): Start ([`EditorAction::StartFight`]) is open while
//! the setup has no problem (`Scenario::validate`) and asks for the fight ([`FightRequest`]); [`start_fight`] starts it
//! as every game starts (`crate::front_end::launch::start_game`): the setup's sim on the Arena's rules
//! (`Scenario::arena`), the side played the local player's, and a combat AI playing the other side in the mode chosen
//! (`crate::ai_players::AiPlayers::fight`). The setup it starts from is kept ([`KeptArena`]) after its screen is left,
//! which leaves the fight's sim in place (`crate::editor::close_editing`).
//!
//! [`EditorAction::StartFight`]: crate::editor::actions::EditorAction::StartFight

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use sc_sim::{ArenaStart, MapDef, PlayerId, Scenario, ScenarioProblem};

use super::fight::ArenaFight;
use super::object::object_name;
use crate::ai_players::CombatSlot;
use crate::editor::actions::Editor;
use crate::editor::doc::EditorDoc;
use crate::editor::layouts::problems::ProblemLine;
use crate::front_end::custom_game::MenuRecordings;
use crate::front_end::launch::{Launch, start_game};
use crate::replay::RecordingNames;

/// Set when Start asks for the fight; [`start_fight`] starts it.
#[derive(Resource, Default, Debug)]
pub struct FightRequest(pub bool);

/// The Arena setup the last fight started from: its ground, what each side starts with, and the fight's choices, with
/// its file and whether it had unsaved changes, so that Edit brings it back as it was left. Not an editor resource:
/// leaving the setup's screen for the fight keeps it.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct KeptArena {
    pub ground: MapDef,
    pub start: ArenaStart,
    pub fight: ArenaFight,
    /// The setup's file, if it was loaded or saved (`super::file`).
    pub path: Option<PathBuf>,
    pub unsaved: bool,
}

impl KeptArena {
    /// The setup of `doc`, if it is an Arena setup's, with the fight's choices `fight`.
    pub fn of(doc: &EditorDoc, fight: ArenaFight) -> Option<Self> {
        Some(Self {
            ground: doc.map().clone(),
            start: doc.arena()?.clone(),
            fight,
            path: doc.path().map(Path::to_path_buf),
            unsaved: doc.is_dirty(),
        })
    }

    /// The fight as a game launches it: the setup's scenario (`Scenario::arena`), the side played as the local
    /// player, a combat AI in the chosen mode for every other side (side `n` is player `n`), and its recording in
    /// `recordings`, if any, as the menus' games are recorded.
    pub fn launch(&self, recordings: Option<&Path>) -> Launch {
        let played = self.fight.played;
        let combat = (0..self.start.sides.len())
            .filter_map(PlayerId::from_index)
            .filter(|&player| player != played)
            .map(|player| CombatSlot {
                player,
                mode: self.fight.mode,
            })
            .collect();
        Launch {
            scenario: Scenario::arena(self.ground.clone(), self.start.clone()),
            player: played,
            ai: Vec::new(),
            combat,
            recording: recordings.map(|dir| (dir.to_path_buf(), RecordingNames::Saved)),
            restarts: 0,
        }
    }
}

/// The fight of `doc`'s setup (`Scenario::arena`), if it is an Arena setup's.
pub fn fight_scenario(doc: &EditorDoc) -> Option<Scenario> {
    Some(Scenario::arena(doc.map().clone(), doc.arena()?.clone()))
}

/// What the Problems list says of `problem`, one of the setup's (`Scenario::validate`): an object's names the object
/// as its panel does ([`object_name`]), then gives the sim's reason; any other is the sim's own text.
pub fn problem_text(start: &ArenaStart, problem: &ScenarioProblem) -> String {
    if let ScenarioProblem::ArenaObject {
        side,
        index,
        occupant,
        problem: reason,
        ..
    } = *problem
        && let Some(name) = object_name(start, side, index, occupant)
    {
        return format!("{name}: {reason}");
    }
    problem.to_string()
}

/// The Problems list's lines for `problems`, the setup's in their order: one each, as a map's list has them
/// (`core/map_editor.md > Starting Layouts`).
pub fn problem_lines(start: &ArenaStart, problems: &[ScenarioProblem]) -> Vec<ProblemLine> {
    let line = |(index, problem)| ProblemLine {
        text: problem_text(start, problem),
        index,
    };
    problems.iter().enumerate().map(line).collect()
}

impl Editor<'_> {
    /// Start's press: whether the setup can start its fight (module docs). If it has a problem, the status line says
    /// the first.
    pub(in crate::editor) fn fight_ready(&mut self) -> bool {
        let Some(scenario) = fight_scenario(&self.doc) else {
            return false;
        };
        if let Some(problem) = scenario.validate().first() {
            self.status.warn(format!("Can't start the fight: {problem}"));
            return false;
        }
        self.finish_gesture();
        true
    }
}

/// Starts the fight Start asked for ([`FightRequest`]; module docs), and keeps its setup ([`KeptArena`]).
pub fn start_fight(world: &mut World) {
    if !world.get_resource::<FightRequest>().is_some_and(|request| request.0) {
        return;
    }
    world.resource_mut::<FightRequest>().0 = false;
    let fight = *world.resource::<ArenaFight>();
    let Some(kept) = KeptArena::of(world.resource::<EditorDoc>(), fight) else {
        return;
    };
    let recordings = world.get_resource::<MenuRecordings>().and_then(|dir| dir.0.clone());
    let launch = kept.launch(recordings.as_deref());
    world.insert_resource(kept);
    start_game(world, launch);
}
