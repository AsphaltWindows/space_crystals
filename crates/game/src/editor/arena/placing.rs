//! Placing an Arena setup's objects (`core/arena.md > Setup`, Placement by hand): each side's palette of what its
//! faction can place, the Place tool's choice of a side and a kind, a click that places one, and selecting and
//! removing them. Each change is one undo step.

use bevy::prelude::*;
use sc_sim::scenario::arena::placeable;
use sc_sim::{
    ArenaObject, ArenaProblem, ArenaStart, Faction, MapDef, ObjectKind, PlayerId, Rotation, Scenario, ScenarioProblem,
};

use crate::editor::actions::Editor;
use crate::editor::objects;
use crate::editor::orientation::turns;
use crate::editor::state::Selection;
use crate::editor::tools::{EditorTools, Tool};

/// The index of `side` in `ArenaStart::sides`: side 1 is the first.
pub fn side_index(side: PlayerId) -> usize {
    usize::from(side.0).wrapping_sub(1)
}

/// What a side of `faction` can place (`core/arena.md > Setup`, What can be placed): its faction's units and
/// defensive structures ([`placeable`]), in `ObjectKind::ALL`'s order.
pub fn side_kinds(faction: Faction) -> impl Iterator<Item = ObjectKind> {
    (ObjectKind::ALL.iter().copied()).filter(move |&kind| placeable(kind) && kind.def().faction == Some(faction))
}

/// The side's object drawn at `pos`, as its side and index: of those whose area contains it, the frontmost one (the
/// southernmost, as southern objects draw in front, then the latest), as `objects::spawn_at_point` picks a map's.
pub fn arena_object_at(start: &ArenaStart, pos: Vec2) -> Option<(PlayerId, usize)> {
    (start.sides.iter().enumerate())
        .flat_map(|(s, side)| side.objects.iter().enumerate().map(move |(i, o)| ((s, i), o)))
        .map(|(key, o)| (key, objects::spawn_rect(o.kind, o.at, o.orientation)))
        .filter(|(_, area)| area.contains(pos))
        .max_by(|(a, a_area), (b, b_area)| a_area.center().y.total_cmp(&b_area.center().y).then(a.cmp(b)))
        .map(|((s, i), _)| (PlayerId(s as u8 + 1), i))
}

/// Why the setup `after` on `ground` is refused where `before` isn't, as the sim words it: a problem it has that
/// `before` hadn't, object `index` of `side`'s own first, as a change to that object is checked (a placement, a turn, a
/// drop).
pub fn new_problem(
    ground: &MapDef,
    before: &ArenaStart,
    after: &ArenaStart,
    side: PlayerId,
    index: usize,
) -> Option<String> {
    let problems = |start: &ArenaStart| Scenario::arena(ground.clone(), start.clone()).validate();
    let (before, after) = (problems(before), problems(after));
    let new: Vec<&ScenarioProblem> = after.iter().filter(|p| !before.contains(p)).collect();
    let own = new.iter().find(|p| p.arena_object() == Some((side, index)));
    own.or(new.first()).map(|&problem| match problem {
        ScenarioProblem::ArenaObject { problem, .. } => problem.to_string(),
        other => other.to_string(),
    })
}

/// What the Place tool `tools` would place on `ground` for the cursor at `pos`: an object of the chosen kind where the
/// map editor would place it (`objects::snap_spawn`, the point kept on the ground), a structure turned as the tool is,
/// a unit facing as the tool was last turned (a structure keeps the default facing).
pub fn placed_object(ground: &MapDef, tools: &EditorTools, pos: Vec2) -> ArenaObject {
    let kind = tools.kind;
    let orientation = tools.placed_orientation();
    let facing = if turns(kind) { Rotation::R0 } else { tools.facing };
    let at = objects::snap_spawn(kind, orientation, objects::clamp_to_map(&ground.terrain, pos));
    ArenaObject {
        orientation,
        facing,
        ..ArenaObject::new(kind, at)
    }
}

/// Why `side` can't add `object` to the setup `start` on `ground`, as the sim words it, if it can't: a problem the
/// setup with it has that it hadn't ([`new_problem`]), one of the new object's first, else an overlap, which is the
/// later object's and so may be the other side's.
pub fn placement_refusal(ground: &MapDef, start: &ArenaStart, side: PlayerId, object: &ArenaObject) -> Option<String> {
    let mut with = start.clone();
    let Some(objects) = with.sides.get_mut(side_index(side)).map(|s| &mut s.objects) else {
        return Some(format!("there is no side {}", side.0));
    };
    objects.push(object.clone());
    let index = objects.len() - 1;
    new_problem(ground, start, &with, side, index)
}

/// Why a side of `faction` can't place `kind`, if it can't: not a unit or a defensive structure, or of another
/// faction.
fn refusal(faction: Faction, kind: ObjectKind) -> Option<ArenaProblem> {
    if !placeable(kind) {
        Some(ArenaProblem::NotPlaceable)
    } else if kind.def().faction != Some(faction) {
        Some(ArenaProblem::Faction(kind.def().faction))
    } else {
        None
    }
}

impl Editor<'_> {
    /// Chooses `kind` for the Place tool to place for `side`, and the Place tool, if the side's faction can place it.
    pub(in crate::editor) fn set_side_kind(&mut self, side: PlayerId, kind: ObjectKind) {
        let Some(current) = self.doc.arena().and_then(|a| a.sides.get(side_index(side))) else {
            self.status.warn(format!("There is no side {}", side.0));
            return;
        };
        if let Some(problem) = refusal(current.faction, kind) {
            let name = kind.def().name;
            self.status
                .warn(format!("Side {} can't place the {name}: {problem}", side.0));
            return;
        }
        self.tools.side = side;
        self.tools.kind = kind;
        self.tools.tool = Tool::Place;
    }

    /// The Place tool's press at `pos`: adds the object [`placed_object`] gives for the chosen side, refused with its
    /// reason in the status line when [`placement_refusal`] gives one.
    pub(in crate::editor) fn place_arena_object(&mut self, pos: Vec2) {
        let side = self.tools.side;
        let index = side_index(side);
        let Some(start) = self.doc.arena() else {
            return;
        };
        if start.sides.get(index).is_none() {
            self.status.warn(format!("There is no side {}", side.0));
            return;
        }
        let ground = self.doc.map();
        let object = placed_object(ground, &self.tools, pos);
        let name = object.kind.def().name;
        if let Some(reason) = placement_refusal(ground, start, side, &object) {
            self.status.warn(format!("Can't place the {name} there: {reason}"));
            return;
        }
        self.doc.edit_arena(|start| start.sides[index].objects.push(object));
        self.status.info(format!("Placed a {name} for side {}", side.0));
    }

    /// The Select tool's press at `pos`: selects the side's object drawn there and grabs it for a drag
    /// ([`Editor::grab_arena_object`]), else clears the selection.
    pub(in crate::editor) fn select_arena_object(&mut self, pos: Vec2) {
        let hit = self.doc.arena().and_then(|start| arena_object_at(start, pos));
        self.selection.0 = hit.map(|(side, index)| Selection::ArenaObject { side, index });
        if let Some((side, index)) = hit {
            self.grab_arena_object(side, index, pos);
        }
    }

    /// Removes object `index` of `side`.
    pub(in crate::editor) fn delete_arena_object(&mut self, side: PlayerId, index: usize) {
        // A drag in progress ends first: a removal shifts the later objects' indexes.
        self.finish_gesture();
        let i = side_index(side);
        let object = self
            .doc
            .arena()
            .and_then(|a| a.sides.get(i))
            .and_then(|s| s.objects.get(index));
        let Some(kind) = object.map(|o| o.kind) else {
            return;
        };
        self.selection.0 = None;
        self.doc.edit_arena(|start| start.sides[i].objects.remove(index));
        self.status
            .info(format!("Deleted the {} of side {}", kind.def().name, side.0));
    }
}
