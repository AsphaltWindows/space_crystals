//! Turning and moving an Arena setup's placed objects during setup (`core/arena.md > Setup`, Placement by hand). A
//! turn, with the map editor's turn keys and buttons, turns a structure by its orientation, as the map editor turns
//! structures, and a unit by its facing ([`Turn::apply_facing`]): with the Place tool, what it places next; with the
//! Select tool, the selected object. With the Select tool, dragging a placed object moves it, its occupants with it,
//! as the Layout tool's drag moves a starting object. A turn and a drop are each one undo step, refused with the
//! reason when they give the setup a problem it hadn't, as placing is ([`super::placing::new_problem`]).

use bevy::math::Vec2;
use sc_sim::{ArenaObject, BuildingOrientation, Map, ObjectKind, PlayerId, Rotation, SpawnAt};

use super::object::arena_object;
use super::placing::{new_problem, side_index};
use crate::editor::actions::Editor;
use crate::editor::doc::EditorDoc;
use crate::editor::gesture::GestureKind;
use crate::editor::objects;
use crate::editor::orientation::{Turn, describe, facing_name, turns};
use crate::editor::state::Selection;
use crate::editor::tools::{EditorTools, Tool};

/// Whether a turn turns anything now, for the turn keys and buttons: on a map, a structure that the Place or the
/// Layout tool places; in an Arena setup, anything the Place tool places, or with the Select tool a selected object.
pub fn turn_enabled(doc: &EditorDoc, tools: &EditorTools, selection: Option<Selection>) -> bool {
    if doc.arena().is_none() {
        return tools.places_structure();
    }
    match tools.tool {
        Tool::Place => true,
        Tool::Select => matches!(selection, Some(Selection::ArenaObject { .. })),
        _ => false,
    }
}

/// `object` turned by `turn`: a unit's facing, or a structure's orientation about its centre, snapped as a dragged
/// structure snaps and kept on the ground.
pub fn turned(ground: &Map, object: &ArenaObject, turn: Turn) -> ArenaObject {
    let mut turned = object.clone();
    if turns(object.kind) {
        let center = objects::spawn_rect(object.kind, object.at, object.orientation).center();
        turned.orientation = turn.apply(object.orientation);
        turned.at = objects::dragged_spawn(ground, object.kind, turned.orientation, center);
    } else {
        turned.facing = turn.apply_facing(object.facing);
    }
    turned
}

/// How an object of `kind` is turned, in words: a structure's `orientation`, a unit's `facing`.
pub fn turn_name(kind: ObjectKind, orientation: BuildingOrientation, facing: Rotation) -> String {
    if turns(kind) {
        describe(orientation)
    } else {
        format!("facing {}", facing_name(facing))
    }
}

impl Editor<'_> {
    /// A turn in an Arena setup: with the Place tool, it turns what the tool places next (a structure's orientation, a
    /// unit's facing, each kept for the next placements); with the Select tool, the selected object.
    pub(in crate::editor) fn turn_arena(&mut self, turn: Turn) {
        match (self.tools.tool, self.selection.0) {
            (Tool::Place, _) => {
                let tools = &mut *self.tools;
                if turns(tools.kind) {
                    tools.orientation = turn.apply(tools.orientation);
                } else {
                    tools.facing = turn.apply_facing(tools.facing);
                }
                let how = turn_name(tools.kind, tools.orientation, tools.facing);
                let message = format!("{}: {how}", tools.kind.def().name);
                self.status.info(message);
            }
            (Tool::Select, Some(Selection::ArenaObject { side, index })) => self.turn_arena_object(side, index, turn),
            _ => self
                .status
                .warn("Nothing to turn: choose an object to place, or select a placed one"),
        }
    }

    /// Turns object `index` of `side` ([`turned`]), as one undo step, unless the setup turned has a problem it hadn't.
    pub(in crate::editor) fn turn_arena_object(&mut self, side: PlayerId, index: usize, turn: Turn) {
        // A drag in progress ends first, so the turn starts from where it left the object.
        self.finish_gesture();
        let ground = &self.doc.map().terrain;
        let Some(object) = self.doc.arena().and_then(|start| arena_object(start, side, index)) else {
            self.status.warn(format!("Side {} has no object #{index}", side.0));
            return;
        };
        let object = turned(ground, object, turn);
        let what = if turns(object.kind) { "orientation" } else { "facing" };
        let how = turn_name(object.kind, object.orientation, object.facing);
        if let Some(name) = self.edit_arena_object(side, index, None, what, |o| *o = object) {
            self.status.info(format!("The {name} of side {}: {how}", side.0));
        }
    }

    /// Grabs object `index` of `side` at `pos` (the Select tool's press on it): a drag moves it from there, in one
    /// edit that its drop ends.
    pub(in crate::editor) fn grab_arena_object(&mut self, side: PlayerId, index: usize, pos: Vec2) {
        let Some(object) = self.doc.arena().and_then(|start| arena_object(start, side, index)) else {
            return;
        };
        let center = objects::spawn_rect(object.kind, object.at, object.orientation).center();
        let from = object.at;
        self.doc.begin_edit();
        self.gesture.0 = Some(GestureKind::MoveArenaObject {
            side,
            index,
            from,
            offset: center - pos,
        });
    }

    /// Moves the dragged object `index` of `side`, its occupants with it, so that its center comes as close to
    /// `center` as the grid and the ground allow ([`objects::dragged_spawn`]). Unchecked: the drop checks it.
    pub(in crate::editor) fn move_arena_object(&mut self, side: PlayerId, index: usize, center: Vec2) {
        let ground = &self.doc.map().terrain;
        let Some(object) = self.doc.arena().and_then(|start| arena_object(start, side, index)) else {
            return;
        };
        let at = objects::dragged_spawn(ground, object.kind, object.orientation, center);
        if at == object.at {
            return;
        }
        if let Some(object) = (self.doc.arena_mut())
            .and_then(|start| start.sides.get_mut(side_index(side)))
            .and_then(|s| s.objects.get_mut(index))
        {
            object.at = at;
        }
    }

    /// The drop of the dragged object `index` of `side`, grabbed at `from`: refused when the setup has a problem it
    /// hadn't with the object at `from` ([`new_problem`]), the drag then undone, the object back at `from`, and the
    /// reason in the status line.
    pub(in crate::editor) fn drop_arena_object(&mut self, side: PlayerId, index: usize, from: SpawnAt) {
        let Some(start) = self.doc.arena() else {
            return;
        };
        let Some(object) = arena_object(start, side, index).filter(|o| o.at != from) else {
            return;
        };
        let name = object.kind.def().name;
        let mut before = start.clone();
        before.sides[side_index(side)].objects[index].at = from;
        if let Some(reason) = new_problem(self.doc.map(), &before, start, side, index) {
            self.doc.cancel_edit();
            self.status.warn(format!("Can't move the {name} there: {reason}"));
        }
    }
}
