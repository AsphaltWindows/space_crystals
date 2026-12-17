//! The Place tool's ghost on an Arena setup's ground (`core/arena.md > Setup`, Tools and Placement by hand): before
//! the click, what it would place, where and as it would be turned, and whether the setup takes it, as the map
//! editor's Layout tool shows its own (`core/map_editor.md > Starting Layouts`). The reason is given on the click
//! only, as the Layout tool's: given on hover, it would replace each placement's own message at once.

use bevy::prelude::*;
use sc_sim::{ArenaObject, PlayerId};

use super::placing::{placed_object, placement_refusal};
use crate::editor::doc::EditorDoc;
use crate::editor::gesture::Gesture;
use crate::editor::layouts::check::GhostKey;
use crate::editor::state::EditorCursor;
use crate::editor::tools::{EditorTools, Tool};

/// The object the Place tool would place for `side`, with why the setup refuses it, if it does: the reason a click
/// there gives.
#[derive(Clone, Debug, PartialEq)]
pub struct ArenaGhost {
    pub side: PlayerId,
    pub object: ArenaObject,
    pub refusal: Option<String>,
}

/// The Place tool's ghost, while the cursor is over the ground and the tool isn't dragging.
#[derive(Resource, Default, Debug, PartialEq)]
pub struct ArenaPreview(pub Option<ArenaGhost>);

/// Keeps [`ArenaPreview`] up to date, checking the object only when what it depends on changed: the check runs the
/// sim's validation of the whole setup, with the object and without it.
pub fn update_arena_preview(
    doc: Res<EditorDoc>,
    tools: Res<EditorTools>,
    cursor: Res<EditorCursor>,
    gesture: Res<Gesture>,
    mut preview: ResMut<ArenaPreview>,
    mut checked: Local<Option<GhostKey>>,
) {
    if !(doc.is_changed() || tools.is_changed() || cursor.is_changed() || gesture.is_changed()) {
        return;
    }
    let Some(start) = doc.arena() else {
        return;
    };
    let ground = doc.map();
    let object = (cursor.0)
        .filter(|_| tools.tool == Tool::Place && gesture.0.is_none())
        .map(|pos| placed_object(ground, &tools, pos));
    let key = GhostKey {
        revision: doc.revision(),
        tools: tools.clone(),
        at: object.as_ref().map(|o| o.at),
    };
    if checked.as_ref() == Some(&key) {
        return;
    }
    *checked = Some(key);
    let side = tools.side;
    let ghost = object.map(|object| ArenaGhost {
        side,
        refusal: placement_refusal(ground, start, side, &object),
        object,
    });
    if preview.0 != ghost {
        preview.0 = ghost;
    }
}
