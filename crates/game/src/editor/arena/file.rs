//! An Arena setup's file (`core/arena.md > After a fight`: setups are saved and loaded by name): the map editor's
//! Save, Open, name field and files' list serve a setup too. A setup's name is its ground's (`MapDef::name`); a new
//! setup is saved under it in the setups' folder ([`ArenaDir`]), numbered when the name is taken, as a new map is in
//! `maps/` (`files::path_for_new_map`), and a setup loaded or saved once is saved back to its own file. The file holds
//! the ground, what each side starts with and the fight's choices (`files::ArenaSetup`).

use std::path::PathBuf;

use bevy::prelude::*;

use super::start::fight_scenario;
use crate::editor::actions::Editor;
use crate::editor::doc::EditorDoc;
use crate::editor::files::{self, ArenaSetup};
use crate::editor::tools::{EditorTools, Tool};

/// Where Arena setups are saved and listed: `arena/` at the repository root ([`files::default_arena_dir`]) unless set
/// otherwise, as tests do. Not an editor resource: it lasts from one visit of the setup's screen to the next.
#[derive(Resource, Clone, Debug)]
pub struct ArenaDir(pub PathBuf);

impl Default for ArenaDir {
    fn default() -> Self {
        Self(files::default_arena_dir())
    }
}

impl Editor<'_> {
    /// Save on a setup: writes it with the fight's choices to its own file, or to a new one named after it. A setup
    /// whose fight can't start is saved too, its first problem in the status line.
    pub(in crate::editor) fn save_setup(&mut self) {
        let Some(start) = self.doc.arena() else {
            return;
        };
        let setup = ArenaSetup {
            ground: self.doc.map().clone(),
            start: start.clone(),
            fight: *self.fight,
        };
        let path = match self.doc.path() {
            Some(path) => path.to_path_buf(),
            None => files::path_for_new_map(&self.files.dir, &setup.ground.name),
        };
        if let Err(error) = files::save_arena(&path, &setup) {
            self.status.error(format!("Save failed: {error}"));
            return;
        }
        let shown = files::display_path(&path);
        self.doc.mark_saved(path);
        self.files.refresh();
        match first_problem(&self.doc) {
            None => self.status.info(format!("Saved {shown}")),
            Some(problem) => self
                .status
                .warn(format!("Saved {shown}, but the fight can't start: {problem}")),
        }
    }

    /// Load on a setup, its unsaved changes confirmed: the file's setup replaces the whole setup (its ground, its
    /// sides and the fight's choices), the history starting again, nothing selected and Place back at its first side
    /// and kind. A file the screen can't show is refused (`files::load_arena`); a setup whose fight can't start loads,
    /// its first problem in the status line.
    pub(in crate::editor) fn open_setup(&mut self, path: PathBuf) {
        let setup = match files::load_arena(&path) {
            Ok(setup) => setup,
            Err(error) => {
                self.status.error(format!("Can't open: {error}"));
                return;
            }
        };
        self.gesture.0 = None;
        self.selection.0 = None;
        let fresh = EditorTools::default();
        self.tools.side = fresh.side;
        self.tools.kind = fresh.kind;
        if self.tools.tool == Tool::Place {
            self.tools.tool = fresh.tool;
        }
        let shown = files::display_path(&path);
        *self.doc = EditorDoc::arena_setup(self.doc.revision(), setup.ground, setup.start, Some(path));
        *self.fight = setup.fight;
        match first_problem(&self.doc) {
            None => self.status.info(format!("Opened {shown}")),
            Some(problem) => self
                .status
                .warn(format!("Opened {shown}, but the fight can't start: {problem}")),
        }
    }
}

/// The first problem that keeps the fight of `doc`'s setup from starting (`Scenario::validate`), if any.
fn first_problem(doc: &EditorDoc) -> Option<String> {
    fight_scenario(doc)?.validate().first().map(ToString::to_string)
}
