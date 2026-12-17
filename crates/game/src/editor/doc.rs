//! The edited document: a map (`MapDef`: what a map file holds) or an Arena setup, its file, and its undo history.
//!
//! An Arena setup (`core/arena.md > Setup`, Tools) is a ground shaped with the map editor's terrain tools and what
//! each side starts with on it ([`ArenaStart`]), kept beside the ground's `MapDef` rather than in its spawns. Undo
//! snapshots both parts together, so strokes and changes to the sides share one history.
//!
//! Every edit is an operation on the map. An edit opened with [`EditorDoc::begin_edit`] may change the map many
//! times (a brush stroke, a drag) and becomes one undo step when it ends. Undo keeps a snapshot of the whole map per
//! step: maps are small.
//!
//! On a symmetric map only the editable part is edited (`core/map_editor.md > Symmetry > Editing a symmetric
//! map`). Every change through [`EditorDoc::map_mut`] marks the locked part stale, and [`EditorDoc::regenerate`]
//! generates it again from the editable part, which the editor does after every action. Opening a file, undo and
//! redo don't: they bring back a map as it was.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use bevy::prelude::*;
use sc_sim::{ArenaStart, MapDef};

/// The most undo steps kept; older ones are forgotten. Placeholder (not in the design): the design sets no limit.
pub const UNDO_LIMIT: usize = 200;

/// What a document is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocKind {
    /// A map, saved as a map file.
    Map,
    /// An Arena setup: its ground and what each side starts with (`core/arena.md > Setup`).
    Arena,
}

/// What a document holds, and what each undo step keeps.
#[derive(Clone, Debug, PartialEq)]
struct Content {
    map: MapDef,
    /// An Arena setup's sides; `None` in a map.
    arena: Option<ArenaStart>,
}

#[derive(Resource, Debug)]
pub struct EditorDoc {
    content: Content,
    /// Where Ctrl+S saves. A new map or Arena setup has none until its first save (`maps/<name>.json`,
    /// `arena/<name>.json`).
    path: Option<PathBuf>,
    /// The content as last loaded or saved: the document is dirty while it differs.
    saved: Content,
    undo: Vec<Content>,
    redo: Vec<Content>,
    /// The content before the open edit, if one is open.
    open_edit: Option<Content>,
    /// Changes with every (possible) change of the map, so views know when to catch up.
    revision: u64,
    /// The map changed since the locked part was last generated.
    stale: bool,
    /// [`EditorDoc::is_dirty`], worked out when first asked after a change (review finding: the UI compared whole
    /// maps every frame).
    dirty: OnceLock<bool>,
    /// Unsaved changes the content doesn't hold ([`EditorDoc::mark_unsaved`]); saving clears it.
    unsaved: bool,
}

impl EditorDoc {
    /// A document with no unsaved changes and no history.
    pub fn new(map: MapDef, path: Option<PathBuf>) -> Self {
        Self::holding(Content { map, arena: None }, path)
    }

    fn holding(content: Content, path: Option<PathBuf>) -> Self {
        Self {
            saved: content.clone(),
            content,
            path,
            undo: Vec::new(),
            redo: Vec::new(),
            open_edit: None,
            revision: 0,
            stale: false,
            dirty: OnceLock::new(),
            unsaved: false,
        }
    }

    /// A new document whose revisions follow `before`, the revision of the document it comes after.
    pub fn following(before: u64, map: MapDef, path: Option<PathBuf>) -> Self {
        Self {
            revision: before + 1,
            ..Self::new(map, path)
        }
    }

    /// An Arena setup on `ground` with `start`'s sides, saved in `path` if it has a file (an Arena setup's, not a
    /// map's: `crate::editor::files::save_arena`), its revisions following `before` as [`EditorDoc::following`]'s do.
    pub fn arena_setup(before: u64, ground: MapDef, start: ArenaStart, path: Option<PathBuf>) -> Self {
        let content = Content {
            map: ground,
            arena: Some(start),
        };
        Self {
            revision: before + 1,
            ..Self::holding(content, path)
        }
    }

    /// Replaces the document, e.g. when a file is opened: the history starts over.
    pub fn replace(&mut self, map: MapDef, path: Option<PathBuf>) {
        let revision = self.revision + 1;
        *self = Self::new(map, path);
        self.revision = revision;
    }

    pub fn kind(&self) -> DocKind {
        match self.content.arena {
            Some(_) => DocKind::Arena,
            None => DocKind::Map,
        }
    }

    pub fn map(&self) -> &MapDef {
        &self.content.map
    }

    /// The map, for changing it. Outside an open edit, wrap changes in [`EditorDoc::edit`] so they can be undone.
    pub fn map_mut(&mut self) -> &mut MapDef {
        self.changed();
        self.stale = true;
        &mut self.content.map
    }

    /// An Arena setup's sides; `None` in a map.
    pub fn arena(&self) -> Option<&ArenaStart> {
        self.content.arena.as_ref()
    }

    /// An Arena setup's sides for changing them inside an open edit (a drag); `None` in a map. Outside one, wrap
    /// changes in [`EditorDoc::edit_arena`] so they can be undone.
    pub fn arena_mut(&mut self) -> Option<&mut ArenaStart> {
        self.content.arena.as_ref()?;
        self.changed();
        self.content.arena.as_mut()
    }

    /// One complete edit of an Arena setup's sides, as one undo step. Returns what `change` returns, or `None` in a
    /// map, which it leaves as it is.
    pub fn edit_arena<R>(&mut self, change: impl FnOnce(&mut ArenaStart) -> R) -> Option<R> {
        self.content.arena.as_ref()?;
        let nested = self.edit_open();
        self.begin_edit();
        let result = self.arena_mut().map(change);
        if !nested {
            self.end_edit();
        }
        result
    }

    fn changed(&mut self) {
        self.revision += 1;
        self.dirty = OnceLock::new();
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Whether the document differs from its file (an Arena setup without one: from its start), or has unsaved
    /// changes it doesn't hold ([`EditorDoc::mark_unsaved`]).
    pub fn is_dirty(&self) -> bool {
        self.unsaved || *self.dirty.get_or_init(|| self.content != self.saved)
    }

    /// Records unsaved changes that the content doesn't hold: an Arena setup's fight choices, kept outside the
    /// document (`crate::editor::arena::fight`), or a setup brought back from its fight with unsaved changes. Undo
    /// doesn't clear them; saving does. The map is unchanged, so its revision is too.
    pub fn mark_unsaved(&mut self) {
        self.unsaved = true;
    }

    /// Whether the map changed since its locked part was last generated.
    pub fn is_stale(&self) -> bool {
        self.stale
    }

    /// Generates the locked part of a symmetric map from its editable part ([`MapDef::regenerate`]) if the map
    /// changed since the last time. Returns whether it did.
    pub fn regenerate(&mut self) -> bool {
        if !std::mem::take(&mut self.stale) || self.content.map.image_count() < 2 {
            return false;
        }
        self.content.map.regenerate();
        self.changed();
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Undo steps available.
    pub fn undo_depth(&self) -> usize {
        self.undo.len()
    }

    /// Opens an edit: every change until [`EditorDoc::end_edit`] becomes one undo step. An edit that is already
    /// open stays open.
    pub fn begin_edit(&mut self) {
        if self.open_edit.is_none() {
            self.open_edit = Some(self.content.clone());
        }
    }

    pub fn edit_open(&self) -> bool {
        self.open_edit.is_some()
    }

    /// Closes the open edit. If it changed the document, it becomes an undo step and the redo steps are dropped.
    /// Returns whether it changed anything.
    pub fn end_edit(&mut self) -> bool {
        let Some(before) = self.open_edit.take() else {
            return false;
        };
        if before == self.content {
            return false;
        }
        self.undo.push(before);
        if self.undo.len() > UNDO_LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
        true
    }

    /// Abandons the open edit, restoring the document as it was before it.
    pub fn cancel_edit(&mut self) {
        if let Some(before) = self.open_edit.take() {
            self.content = before;
            self.stale = false;
            self.changed();
        }
    }

    /// One complete edit: `change` modifies the map, as one undo step. Returns what `change` returns.
    pub fn edit<R>(&mut self, change: impl FnOnce(&mut MapDef) -> R) -> R {
        let nested = self.edit_open();
        self.begin_edit();
        let result = change(self.map_mut());
        if !nested {
            self.end_edit();
        }
        result
    }

    /// Steps back one edit (closing an open one first). Returns whether there was one.
    pub fn undo(&mut self) -> bool {
        self.end_edit();
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        let current = std::mem::replace(&mut self.content, previous);
        self.redo.push(current);
        self.stale = false;
        self.changed();
        true
    }

    /// Repeats the edit last undone. Returns whether there was one.
    pub fn redo(&mut self) -> bool {
        self.end_edit();
        let Some(next) = self.redo.pop() else {
            return false;
        };
        let current = std::mem::replace(&mut self.content, next);
        self.undo.push(current);
        self.stale = false;
        self.changed();
        true
    }

    /// Records that the map was written to `path`.
    pub fn mark_saved(&mut self, path: PathBuf) {
        self.saved = self.content.clone();
        self.path = Some(path);
        self.unsaved = false;
        self.changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sc_sim::scenario::arena;
    use sc_sim::{ArenaObject, ArenaSide, Faction, MapSettings, ObjectKind, SpawnAt, Symmetry, Tile, TilePos, Vec2};
    use sc_sim::{TilePresetId, scenarios};

    fn doc() -> EditorDoc {
        EditorDoc::new(scenarios::empty_map(8, 6), None)
    }

    #[test]
    fn edits_undo_and_redo_one_step_at_a_time() {
        let mut d = doc();
        assert!(!d.is_dirty() && !d.can_undo());
        d.edit(|m| m.description = "5".into());
        d.edit(|m| m.description = "6".into());
        assert!(d.is_dirty());
        assert_eq!(d.undo_depth(), 2);
        assert!(d.undo());
        assert_eq!(d.map().description, "5");
        assert!(d.undo());
        assert_eq!(d.map().description, "");
        assert!(!d.is_dirty(), "back to the file's state");
        assert!(!d.undo());
        assert!(d.redo());
        assert_eq!(d.map().description, "5");
        // A new edit drops the redo steps.
        d.edit(|m| m.description = "9".into());
        assert!(!d.redo());
        assert_eq!(d.map().description, "9");
    }

    #[test]
    fn an_open_edit_is_one_step_and_unchanged_edits_are_none() {
        let mut d = doc();
        d.begin_edit();
        d.map_mut().description = "2".into();
        d.map_mut().description = "3".into();
        d.map_mut().name = "x".into();
        assert!(d.end_edit());
        assert_eq!(d.undo_depth(), 1);
        d.edit(|m| m.description = "3".into());
        assert_eq!(d.undo_depth(), 1, "an edit that changes nothing is no step");
        d.begin_edit();
        d.map_mut().description = "77".into();
        d.cancel_edit();
        assert_eq!(d.map().description, "3");
        assert!(d.undo());
        assert_eq!((d.map().description.as_str(), d.map().name.as_str()), ("", "empty"));
    }

    /// Review finding: the dirty flag is cached, and follows every change, undo, redo and save.
    #[test]
    fn saving_clears_the_dirty_flag_and_history_is_capped() {
        let mut d = doc();
        for n in 0..(UNDO_LIMIT + 10) {
            d.edit(|m| m.description = n.to_string());
            assert!(d.is_dirty());
        }
        assert_eq!(d.undo_depth(), UNDO_LIMIT);
        d.mark_saved(PathBuf::from("maps/x.json"));
        assert!(!d.is_dirty());
        assert_eq!(d.path(), Some(Path::new("maps/x.json")));
        d.undo();
        assert!(d.is_dirty());
        d.redo();
        assert!(!d.is_dirty());
        let revision = d.revision();
        d.replace(scenarios::empty_map(4, 4), None);
        assert!(!d.can_undo() && !d.is_dirty() && d.revision() > revision);
    }

    /// Changes mark the locked part stale; regenerating makes it the images of the editable part again. Undo, redo
    /// and opening bring back maps as they were.
    #[test]
    fn changes_regenerate_the_locked_part() {
        let map = MapSettings {
            symmetry: Symmetry::MirrorVerticalAxis,
            width: 16,
            height: 16,
            ..MapSettings::default()
        }
        .create()
        .unwrap();
        let mut d = EditorDoc::new(map, None);
        assert!(!d.regenerate(), "nothing changed");
        d.edit(|m| m.terrain.set_tile(TilePos::new(1, 2), Tile::new(TilePresetId::WATER)));
        assert!(d.is_stale());
        assert_eq!(
            d.map().first_asymmetry(),
            Some(sc_sim::scenario::Asymmetry::Tile(TilePos::new(14, 2)))
        );
        assert!(d.regenerate());
        assert!(!d.is_stale());
        assert_eq!(
            d.map().terrain.tile(TilePos::new(14, 2)),
            Some(Tile::new(TilePresetId::WATER))
        );
        assert_eq!(d.map().first_asymmetry(), None);
        d.undo();
        assert!(!d.is_stale() && !d.regenerate());

        // Without a symmetry there is nothing to generate.
        let mut d = doc();
        d.edit(|m| m.description = "x".into());
        assert!(!d.regenerate());
    }

    fn arena_doc() -> EditorDoc {
        let sides = vec![ArenaSide::new(Faction::Gdo), ArenaSide::new(Faction::Gdo)];
        EditorDoc::arena_setup(4, arena::ground(), ArenaStart { sides }, None)
    }

    fn rocketman() -> ArenaObject {
        ArenaObject::new(ObjectKind::Rocketman, SpawnAt::Point(Vec2::new(1000.0, 1000.0)))
    }

    /// An Arena setup's strokes and changes to its sides interleave in one history, an undo step each.
    #[test]
    fn an_arena_setups_strokes_and_sides_share_one_history() {
        let mut d = arena_doc();
        assert_eq!((d.kind(), d.revision(), d.path()), (DocKind::Arena, 5, None));
        assert!(!d.is_dirty() && !d.can_undo());
        let water = Tile::new(TilePresetId::WATER);
        let (first, second) = (TilePos::new(3, 3), TilePos::new(9, 9));
        d.edit(|m| m.terrain.set_tile(first, water));
        assert_eq!(d.edit_arena(|s| s.sides[1].objects.push(rocketman())), Some(()));
        d.edit(|m| m.terrain.set_tile(second, water));
        assert_eq!(d.undo_depth(), 3);
        assert!(d.map().spawns.is_empty(), "placed objects are no map spawns");

        assert!(d.undo());
        assert_ne!(d.map().terrain.tile(second), Some(water));
        assert_eq!(d.arena().unwrap().sides[1].objects, [rocketman()]);
        assert!(d.undo());
        assert!(d.arena().unwrap().sides[1].objects.is_empty());
        assert_eq!(d.map().terrain.tile(first), Some(water));
        assert!(d.undo());
        assert!(!d.is_dirty(), "back to the setup's start");
        assert!(d.redo() && d.redo());
        assert_eq!(d.arena().unwrap().sides[1].objects, [rocketman()]);
        assert_ne!(d.map().terrain.tile(second), Some(water));
    }

    /// The dirty flag and an abandoned edit cover the sides as they cover the ground; a map has no sides.
    #[test]
    fn the_dirty_flag_and_cancelling_cover_an_arena_setups_sides() {
        let mut d = arena_doc();
        d.begin_edit();
        d.arena_mut().unwrap().sides[0].objects.push(rocketman());
        d.map_mut()
            .terrain
            .set_tile(TilePos::new(2, 2), Tile::new(TilePresetId::WATER));
        assert!(d.is_dirty());
        d.cancel_edit();
        assert!(!d.is_dirty() && !d.can_undo());
        assert!(d.arena().unwrap().sides[0].objects.is_empty());

        // A drag that ends where it started is no step.
        d.begin_edit();
        d.arena_mut().unwrap().sides[0].faction = Faction::Cults;
        d.arena_mut().unwrap().sides[0].faction = Faction::Gdo;
        assert!(!d.end_edit() && !d.is_dirty());

        d.edit_arena(|s| s.sides[0].faction = Faction::Cults);
        assert!(d.is_dirty());
        d.edit_arena(|s| s.sides[0].faction = Faction::Gdo);
        assert!(!d.is_dirty(), "the sides are as they started");
        assert_eq!(d.undo_depth(), 2);

        let mut map = doc();
        assert_eq!(map.kind(), DocKind::Map);
        assert_eq!(map.edit_arena(|s| s.sides.clear()), None);
        assert!(map.arena().is_none() && map.arena_mut().is_none());
        assert!(!map.can_undo() && !map.edit_open() && !map.is_dirty());
    }

    /// Unsaved changes the content doesn't hold keep the document dirty through undo, until it is saved.
    #[test]
    fn unsaved_changes_outside_the_content_last_until_a_save() {
        let mut d = arena_doc();
        let revision = d.revision();
        d.mark_unsaved();
        assert!(d.is_dirty());
        assert_eq!(d.revision(), revision, "the map is unchanged");
        d.edit_arena(|s| s.sides[0].objects.push(rocketman()));
        d.undo();
        assert!(d.is_dirty(), "undo brings the content back, not the rest");
        d.mark_saved(PathBuf::from("arena/setup.json"));
        assert!(!d.is_dirty());
        assert_eq!(d.path(), Some(Path::new("arena/setup.json")));
    }
}
