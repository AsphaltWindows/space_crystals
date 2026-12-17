//! Turning and moving a side's placed objects on an Arena setup's screen (`core/arena.md > Setup`, Placement by hand):
//! with Place, a turn turns what it places next, kept for the next placements; with Select, the selected object, as
//! one undo step, refused with the sim's reason; with Select, a drag moves an object, its occupants with it, as one
//! undo step, a drop that gives the setup a problem refused with the sim's reason; the fight and a saved setup keep the
//! facings and the places. A removal is never refused, whatever problem a later object or occupant has.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use sc_ai::CombatMode;
use sc_sim::{
    ArenaObject, ArenaOccupant, ArenaStart, Faction, ObjectKind, PlayerId, Rotation, SU_PER_GU, ScenarioProblem,
    SpawnAt, TilePos, TilePresetId,
};
use space_crystals::editor::actions::EditorAction as A;
use space_crystals::editor::arena::start::fight_scenario;
use space_crystals::editor::doc::EditorDoc;
use space_crystals::editor::files;
use space_crystals::editor::orientation::Turn;
use space_crystals::editor::state::{EditorSelection, Selection};
use space_crystals::editor::tools::Tool;
use space_crystals::editor::ui::UiState;

use super::after::start;
use super::settings::{assert_warned, select};
use super::{act, arena_dir, arena_setup, at, editor_doc, sides, sim, tap, tools};

const ONE: PlayerId = PlayerId(1);
const TWO: PlayerId = PlayerId(2);
const PEACEKEEPER: ObjectKind = ObjectKind::Peacekeeper;
const DISCIPLE: ObjectKind = ObjectKind::Disciple;
const BUNKER: ObjectKind = ObjectKind::Bunker;
const BARRACKS: ObjectKind = ObjectKind::Barracks;

/// A new setup with side 1 of the GDO and side 2 of the Cults.
pub(super) fn setup() -> App {
    let mut app = arena_setup();
    act(
        &mut app,
        [
            A::SetSideFaction(ONE, Faction::Gdo),
            A::SetSideFaction(TWO, Faction::Cults),
        ],
    );
    app
}

/// Places a `kind` for `side` at tile (`x`, `y`) with the Place tool, turned as the tool is.
pub(super) fn place_at(app: &mut App, side: PlayerId, kind: ObjectKind, (x, y): (i32, i32)) {
    act(app, [A::SetSideKind(side, kind), A::Press(at(x, y)), A::Release]);
}

/// Changes what the sides start with in the document directly, past the editor's checks, as one edit.
pub(super) fn set(app: &mut App, change: impl FnOnce(&mut ArenaStart)) {
    let mut doc = app.world_mut().resource_mut::<EditorDoc>();
    doc.edit_arena(change).expect("an Arena setup");
    app.update();
}

/// The objects of side `side` (an index).
fn objects(app: &App, side: usize) -> &[ArenaObject] {
    &sides(app).sides[side].objects
}

fn facings(app: &App, side: usize) -> Vec<Rotation> {
    objects(app, side).iter().map(|o| o.facing).collect()
}

/// Whether the turn buttons are open.
fn turn_open(app: &mut App) -> bool {
    app.world_mut()
        .run_system_cached(|state: UiState| state.is_enabled(&A::Turn(Turn::Clockwise)))
        .expect("the editor's state")
}

/// Drags with the Select tool from `from` to `to`, by way of the point halfway, and drops there.
fn drag(app: &mut App, from: Vec2, to: Vec2) {
    let halfway = from.lerp(to, 0.5);
    act(
        app,
        [
            A::SetTool(Tool::Select),
            A::Press(from),
            A::Drag(halfway),
            A::Drag(to),
            A::Release,
        ],
    );
}

/// The point of unit `index` of side `side` (an index).
fn point(app: &App, side: usize, index: usize) -> Vec2 {
    match objects(app, side)[index].at {
        SpawnAt::Point(p) => p,
        other => panic!("a unit's point, not {other:?}"),
    }
}

fn undo_depth(app: &App) -> usize {
    editor_doc(app).undo_depth()
}

/// Whether the setup has a problem in occupant `occupant` of object `index` of side 1.
fn occupant_problem(app: &App, index: usize, occupant: usize) -> bool {
    let problems = fight_scenario(editor_doc(app)).expect("an Arena setup").validate();
    (problems.iter()).any(|p| {
        matches!(p, ScenarioProblem::ArenaObject { side: ONE, index: i, occupant: Some(o), .. }
            if *i == index && *o == occupant)
    })
}

/// With Place, a turn (R) turns the unit about to be placed, east until turned: placed after one turn it faces south,
/// and the next one placed keeps that facing.
#[test]
fn a_unit_placed_after_a_turn_faces_south_and_the_next_keeps_it() {
    let mut app = setup();
    act(&mut app, [A::SetSideKind(ONE, PEACEKEEPER)]);
    assert_eq!(tools(&app).facing, Rotation::R0, "east until turned");
    assert!(turn_open(&mut app), "the turn buttons, with Place");
    tap(&mut app, &[], KeyCode::KeyR);
    assert_eq!(tools(&app).facing, Rotation::R90);
    place_at(&mut app, ONE, PEACEKEEPER, (10, 32));
    place_at(&mut app, ONE, PEACEKEEPER, (14, 32));
    assert_eq!(facings(&app, 0), [Rotation::R90, Rotation::R90]);
}

/// With Select, a turn (R) turns the selected unit a quarter, as one undo step. The turn buttons are open only with an
/// object selected.
#[test]
fn a_selected_unit_turns_as_one_undo_step() {
    let mut app = setup();
    place_at(&mut app, ONE, PEACEKEEPER, (10, 32));
    assert_eq!(facings(&app, 0), [Rotation::R0], "placed facing east");
    act(&mut app, [A::SetTool(Tool::Select)]);
    assert!(!turn_open(&mut app), "nothing selected");
    select(&mut app, at(10, 32));
    assert!(turn_open(&mut app), "a unit selected");
    let depth = undo_depth(&app);
    tap(&mut app, &[], KeyCode::KeyR);
    assert_eq!(facings(&app, 0), [Rotation::R90]);
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");
    tap(&mut app, &[KeyCode::ControlLeft], KeyCode::KeyZ);
    assert_eq!(facings(&app, 0), [Rotation::R0], "one undo takes the turn back");
}

/// With Select, a turn turns the selected structure: its orientation changes, and its square footprint stays on its
/// tiles.
#[test]
fn a_selected_structure_turns() {
    let mut app = setup();
    place_at(&mut app, ONE, BUNKER, (20, 32));
    let placed = objects(&app, 0)[0].clone();
    select(&mut app, at(20, 32));
    act(&mut app, [A::Turn(Turn::Clockwise)]);
    let turned = &objects(&app, 0)[0];
    assert_eq!(turned.orientation, Turn::Clockwise.apply(placed.orientation));
    assert_ne!(turned.orientation, placed.orientation);
    assert_eq!(turned.at, placed.at, "on the same tiles");
    assert_eq!(turned.facing, Rotation::R0, "a structure keeps the default facing");
}

/// A turn that gives the setup a problem it hadn't is refused with the sim's reason, the setup unchanged: a Barracks
/// (3 by 2, set in the document directly: no placeable structure is longer one way than the other) turned about its
/// centre would cover a tile of the Bunker below it.
#[test]
fn a_turn_onto_another_object_is_refused_with_the_reason() {
    let mut app = setup();
    set(&mut app, |start| {
        let objects = &mut start.sides[0].objects;
        objects.push(ArenaObject::new(BARRACKS, SpawnAt::Tile(TilePos::new(20, 30))));
        objects.push(ArenaObject::new(BUNKER, SpawnAt::Tile(TilePos::new(21, 32))));
    });
    select(&mut app, at(21, 30));
    let barracks = Selection::ArenaObject { side: ONE, index: 0 };
    assert_eq!(app.world().resource::<EditorSelection>().0, Some(barracks));
    let (before, depth) = (sides(&app).clone(), undo_depth(&app));
    act(&mut app, [A::Turn(Turn::Clockwise)]);
    assert_warned(&app, "overlaps another object at tile (21, 32)");
    assert_eq!(*sides(&app), before, "the setup unchanged");
    assert_eq!(undo_depth(&app), depth, "no undo step");
}

/// The fight starts each unit with its facing (`core/arena.md > Setup`): side 1's turned south, side 2's north, the
/// combat AI holding.
#[test]
fn the_fight_starts_each_unit_with_its_facing() {
    let mut app = setup();
    act(
        &mut app,
        [
            A::SetCombatMode(CombatMode::Hold),
            A::SetSideKind(ONE, PEACEKEEPER),
            A::Turn(Turn::Clockwise),
        ],
    );
    place_at(&mut app, ONE, PEACEKEEPER, (10, 32));
    act(&mut app, [A::SetSideKind(TWO, DISCIPLE), A::Turn(Turn::FlipVertical)]);
    place_at(&mut app, TWO, DISCIPLE, (50, 32));
    assert_eq!(
        (facings(&app, 0), facings(&app, 1)),
        (vec![Rotation::R90], vec![Rotation::R270])
    );
    start(&mut app);
    // Radians from east, clockwise on screen: south a quarter turn on, north a quarter turn back.
    for (side, radians) in [(ONE, FRAC_PI_2), (TWO, -FRAC_PI_2)] {
        let unit = (sim(&app).objects())
            .find(|o| o.owner == Some(side))
            .unwrap_or_else(|| panic!("side {}'s unit in the fight", side.0));
        let off = Vec2::from_angle(unit.facing).distance(Vec2::from_angle(radians));
        assert!(off < 1e-3, "side {}'s unit faces {} radians", side.0, unit.facing);
    }
}

/// A setup saved and loaded keeps each unit's facing.
#[test]
fn a_saved_setup_keeps_the_facings() {
    let mut app = setup();
    act(
        &mut app,
        [
            A::SetName("Facings kept".into()),
            A::SetSideKind(ONE, PEACEKEEPER),
            A::Turn(Turn::Clockwise),
        ],
    );
    place_at(&mut app, ONE, PEACEKEEPER, (10, 32));
    act(&mut app, [A::SetSideKind(TWO, DISCIPLE), A::Turn(Turn::Clockwise)]);
    place_at(&mut app, TWO, DISCIPLE, (50, 32));
    let kept = sides(&app).clone();
    assert_eq!(
        (facings(&app, 0), facings(&app, 1)),
        (vec![Rotation::R90], vec![Rotation::R180])
    );
    act(&mut app, [A::Save]);
    let path = arena_dir(&app).join("facings_kept.json");
    assert_eq!(files::load_arena(&path).map(|saved| saved.start), Ok(kept));
}

/// Taking a structure's first occupant out is never refused, though a later occupant has a problem (set in the
/// document directly), which then comes first.
#[test]
fn an_occupant_ahead_of_one_with_a_problem_comes_out() {
    let mut app = setup();
    place_at(&mut app, ONE, BUNKER, (20, 32));
    set(&mut app, |start| {
        let occupants = [PEACEKEEPER, DISCIPLE].map(ArenaOccupant::new);
        start.sides[0].objects[0].occupants = occupants.to_vec();
    });
    assert!(occupant_problem(&app, 0, 1), "the Disciple's problem");
    let depth = undo_depth(&app);
    act(
        &mut app,
        [A::RemoveArenaOccupant {
            side: ONE,
            index: 0,
            occupant: 0,
        }],
    );
    let left: Vec<ObjectKind> = objects(&app, 0)[0].occupants.iter().map(|o| o.kind).collect();
    assert_eq!(left, [DISCIPLE]);
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");
    assert!(occupant_problem(&app, 0, 0), "the Disciple's problem, first now");
}

/// Deleting an object is never refused, though a later object has a problem (set in the document directly), which
/// then comes first.
#[test]
fn an_object_ahead_of_one_with_a_problem_is_deleted() {
    let mut app = setup();
    place_at(&mut app, ONE, PEACEKEEPER, (10, 32));
    set(&mut app, |start| {
        let other = ArenaObject::new(DISCIPLE, SpawnAt::Point(at(14, 32)));
        start.sides[0].objects.push(other);
    });
    let problems = fight_scenario(editor_doc(&app)).expect("an Arena setup").validate();
    assert!(
        (problems.iter()).any(|p| p.arena_object() == Some((ONE, 1))),
        "the Disciple's problem: {problems:?}"
    );
    select(&mut app, at(10, 32));
    tap(&mut app, &[], KeyCode::Delete);
    let left: Vec<ObjectKind> = objects(&app, 0).iter().map(|o| o.kind).collect();
    assert_eq!(left, [DISCIPLE]);
}

/// With Select, dragging a placed unit moves it where it is dropped, still selected, as one undo step.
#[test]
fn a_drag_moves_a_unit_as_one_undo_step() {
    let mut app = setup();
    place_at(&mut app, ONE, PEACEKEEPER, (10, 32));
    let depth = undo_depth(&app);
    drag(&mut app, at(10, 32), at(16, 28));
    let dropped = point(&app, 0, 0);
    assert!(dropped.distance(at(16, 28)) < 1e-3, "dropped at {dropped}");
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");
    let peacekeeper = Selection::ArenaObject { side: ONE, index: 0 };
    assert_eq!(app.world().resource::<EditorSelection>().0, Some(peacekeeper));
    tap(&mut app, &[KeyCode::ControlLeft], KeyCode::KeyZ);
    assert_eq!(
        objects(&app, 0)[0].at,
        SpawnAt::Point(at(10, 32)),
        "one undo takes the move back"
    );
}

/// Dragging a placed structure moves it by the whole tiles the cursor moves, snapped to the tiles though dropped off
/// a tile's centre, its occupants with it.
#[test]
fn a_drag_moves_a_structure_snapped_with_its_occupants() {
    let mut app = setup();
    place_at(&mut app, ONE, BUNKER, (20, 32));
    set(&mut app, |start| {
        start.sides[0].objects[0].occupants = vec![ArenaOccupant::new(PEACEKEEPER)];
    });
    let placed = objects(&app, 0)[0].clone();
    let SpawnAt::Tile(tile) = placed.at else {
        panic!("a structure's tile, not {:?}", placed.at);
    };
    drag(&mut app, at(20, 32), at(26, 36) + Vec2::new(0.3, -0.2) * SU_PER_GU);
    let moved = &objects(&app, 0)[0];
    assert_eq!(moved.at, SpawnAt::Tile(TilePos::new(tile.x + 6, tile.y + 4)));
    assert_eq!(moved.occupants, placed.occupants, "its occupants with it");
    let problems = fight_scenario(editor_doc(&app)).expect("an Arena setup").validate();
    assert!(problems.is_empty(), "{problems:?}");
}

/// A drop that gives the setup a problem it hadn't is refused with the sim's reason, the object back where it was, no
/// undo step: a unit dropped on the other side's unit, a structure on another structure.
#[test]
fn a_drop_onto_another_object_is_refused_with_the_reason() {
    let mut app = setup();
    place_at(&mut app, ONE, PEACEKEEPER, (10, 32));
    place_at(&mut app, TWO, DISCIPLE, (16, 32));
    place_at(&mut app, ONE, BUNKER, (20, 40));
    place_at(&mut app, ONE, BUNKER, (26, 40));
    let (before, depth) = (sides(&app).clone(), undo_depth(&app));
    drag(&mut app, at(10, 32), at(16, 32));
    assert_warned(
        &app,
        "Can't move the Peacekeeper there: its box overlaps another unit's",
    );
    assert_eq!(*sides(&app), before, "the Peacekeeper back where it was");
    drag(&mut app, at(20, 40), at(26, 40));
    assert_warned(&app, "Can't move the Bunker there: overlaps another object at tile");
    assert_eq!(*sides(&app), before, "the Bunker back where it was");
    assert_eq!(undo_depth(&app), depth, "no undo step");
}

/// A unit dropped on water (painted on the ground) is refused with the sim's reason, back where it was.
#[test]
fn a_drop_onto_blocked_ground_is_refused_with_the_reason() {
    let mut app = setup();
    act(
        &mut app,
        [A::SetPreset(TilePresetId::WATER), A::Press(at(30, 20)), A::Release],
    );
    place_at(&mut app, ONE, PEACEKEEPER, (10, 32));
    let (before, depth) = (sides(&app).clone(), undo_depth(&app));
    drag(&mut app, at(10, 32), at(30, 20));
    assert_warned(
        &app,
        "Can't move the Peacekeeper there: its box overlaps impassable ground",
    );
    assert_eq!(*sides(&app), before, "back where it was");
    assert_eq!(undo_depth(&app), depth, "no undo step");
}

/// The fight starts a moved unit where it was dropped, the combat AI holding.
#[test]
fn the_fight_starts_a_moved_unit_where_it_was_dropped() {
    let mut app = setup();
    act(&mut app, [A::SetCombatMode(CombatMode::Hold)]);
    place_at(&mut app, ONE, PEACEKEEPER, (10, 32));
    place_at(&mut app, TWO, DISCIPLE, (50, 32));
    drag(&mut app, at(10, 32), at(14, 24));
    start(&mut app);
    let unit = (sim(&app).objects())
        .find(|o| o.owner == Some(ONE))
        .expect("side 1's unit in the fight");
    assert!(
        unit.pos.distance(at(14, 24)) < 1e-3,
        "side 1's unit starts at {}",
        unit.pos
    );
}
