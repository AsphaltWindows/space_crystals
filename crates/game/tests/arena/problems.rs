//! An Arena setup's problems on its screen (`core/arena.md > Setup`, Placement by hand), shown as a map's are
//! (`core/map_editor.md > Starting Layouts`): the selected object outlined as a selection is, and each object with a
//! problem outlined in the problem colour until it is mended; the Problems list a line for each, naming the object as
//! its panel does and giving the sim's reason, a click on a line selecting its object, and a line saying the fight can
//! start once none is left.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use sc_sim::{ArenaObject, ArenaOccupant, ObjectKind, PlayerId, SpawnAt};
use space_crystals::editor::actions::EditorAction as A;
use space_crystals::editor::overlay::{BAD_EDGE, OverlayMesh, SELECTION_EDGE};
use space_crystals::editor::state::{EditorSelection, Selection};
use space_crystals::editor::tools::Tool;
use space_crystals::editor::ui::UiAction;
use space_crystals::editor::ui::lists::ProblemList;
use space_crystals::editor::ui::texts::PanelText;

use super::entry::panel_text;
use super::moving::{place_at, set, setup};
use super::settings::{assert_warned, select};
use super::{act, at, tap};

const ONE: PlayerId = PlayerId(1);
const PEACEKEEPER: ObjectKind = ObjectKind::Peacekeeper;
const DISCIPLE: ObjectKind = ObjectKind::Disciple;
const BUNKER: ObjectKind = ObjectKind::Bunker;
/// The sim's reason for a Cults kind placed for a side of the GDO.
const FOREIGN: &str = "a Cults kind, of another faction than its side";

/// A setup with side 1 of the GDO and side 2 of the Cults, side 1's Peacekeeper placed at tile (10, 32), then a
/// Disciple for side 1 at tile (20, 32) put in the document directly: of another faction than its side's, a problem.
/// The Select tool is on, so no ghost is drawn.
fn with_problem() -> App {
    let mut app = setup();
    place_at(&mut app, ONE, PEACEKEEPER, (10, 32));
    set(&mut app, |start| {
        let disciple = ArenaObject::new(DISCIPLE, SpawnAt::Point(at(20, 32)));
        start.sides[0].objects.push(disciple);
    });
    act(&mut app, [A::SetTool(Tool::Select)]);
    app
}

/// How far along x the editor's overlay draws in `color`: the least and the greatest x of its vertices of that colour,
/// `None` when it draws nothing in it.
fn drawn_in(app: &mut App, color: Color) -> Option<(f32, f32)> {
    app.update();
    let mut overlay = app
        .world_mut()
        .query_filtered::<(&Mesh2d, &Visibility), With<OverlayMesh>>();
    let (mesh, visibility) = overlay.single(app.world()).expect("the editor's overlay");
    if *visibility == Visibility::Hidden {
        return None;
    }
    let mesh = app.world().resource::<Assets<Mesh>>().get(&mesh.0).expect("its mesh");
    let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else {
        panic!("a mesh of vertex colours");
    };
    let Some(VertexAttributeValues::Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        panic!("a mesh of positions");
    };
    let wanted = color.to_linear().to_f32_array();
    let xs = (colors.iter().zip(positions))
        .filter(|(c, _)| **c == wanted)
        .map(|(_, p)| p[0]);
    xs.fold(None, |extent, x| {
        Some(extent.map_or((x, x), |(least, most): (f32, f32)| (least.min(x), most.max(x))))
    })
}

/// Whether `extent` spans `x`.
fn spans((least, most): (f32, f32), x: f32) -> bool {
    least < x && x < most
}

/// With Select, the selected object is outlined as a selection is, the other not; with nothing selected, nothing is.
#[test]
fn the_selected_object_is_outlined() {
    let mut app = setup();
    place_at(&mut app, ONE, PEACEKEEPER, (10, 32));
    place_at(&mut app, ONE, PEACEKEEPER, (20, 32));
    select(&mut app, at(20, 32));
    let extent = drawn_in(&mut app, SELECTION_EDGE).expect("the selection's outline");
    assert!(
        spans(extent, at(20, 32).x),
        "around the selected Peacekeeper: {extent:?}"
    );
    assert!(!spans(extent, at(10, 32).x), "not around the other: {extent:?}");
    select(&mut app, at(30, 40));
    assert_eq!(drawn_in(&mut app, SELECTION_EDGE), None, "nothing selected");
}

/// An object with a problem is outlined in the problem colour, the one without none not; once it is mended (deleted,
/// a removal never refused), nothing is, and an undo brings its outline back.
#[test]
fn an_object_with_a_problem_is_outlined_until_it_is_mended() {
    let mut app = with_problem();
    let extent = drawn_in(&mut app, BAD_EDGE).expect("the Disciple's outline");
    assert!(spans(extent, at(20, 32).x), "around the Disciple: {extent:?}");
    assert!(!spans(extent, at(10, 32).x), "not around the Peacekeeper: {extent:?}");
    select(&mut app, at(20, 32));
    tap(&mut app, &[], KeyCode::Delete);
    assert_eq!(drawn_in(&mut app, BAD_EDGE), None, "mended");
    act(&mut app, [A::Undo]);
    assert!(drawn_in(&mut app, BAD_EDGE).is_some(), "outlined again");
}

/// The first text in `entity`'s subtree.
fn text_in(world: &World, entity: Entity) -> Option<String> {
    if let Some(text) = world.get::<Text>(entity) {
        return Some(text.0.clone());
    }
    world
        .get::<Children>(entity)?
        .iter()
        .find_map(|child| text_in(world, child))
}

/// The Problems list's lines, each with the action its click queues (none on the line saying there is no problem).
fn lines(app: &mut App) -> Vec<(String, Option<A>)> {
    app.update(); // The list rebuilds after the actions, its texts appear a frame later.
    let mut list = app.world_mut().query_filtered::<Entity, With<ProblemList>>();
    let list = list.single(app.world()).expect("the Problems list");
    let world = app.world();
    let line = |line: Entity| {
        let text = text_in(world, line).expect("a line's text");
        (text, world.get::<UiAction>(line).map(|a| a.0.clone()))
    };
    let lines = world.get::<Children>(list).into_iter().flat_map(|c| c.iter());
    lines.map(line).collect()
}

/// The texts of the Problems list's lines.
fn texts(app: &mut App) -> Vec<String> {
    lines(app).into_iter().map(|(text, _)| text).collect()
}

/// The list has a line for each problem, naming its object as the object's panel does (its kind and side, an
/// occupant's kind in its structure's) and giving the sim's reason; its header counts them.
#[test]
fn the_list_names_each_object_with_a_problem_and_why() {
    let mut app = with_problem();
    place_at(&mut app, ONE, BUNKER, (30, 32));
    set(&mut app, |start| {
        start.sides[0].objects[2].occupants = vec![ArenaOccupant::new(DISCIPLE)];
    });
    assert_eq!(
        texts(&mut app),
        [
            format!("Disciple of side 1: {FOREIGN}"),
            "Disciple in the Bunker of side 1: the structure doesn't take it in".to_string(),
            format!("Disciple in the Bunker of side 1: {FOREIGN}"),
        ]
    );
    assert_eq!(panel_text(&mut app, PanelText::ProblemsHeader), "Problems (3)");
}

/// A click on a line selects its object, and the status line says the problem, as a map's list does.
#[test]
fn a_click_on_a_line_selects_its_object() {
    let mut app = with_problem();
    let lines = lines(&mut app);
    let Some((text, Some(click))) = lines.first().cloned() else {
        panic!("a line to click: {lines:?}");
    };
    act(&mut app, [click]);
    let selected = app.world().resource::<EditorSelection>().0;
    assert_eq!(selected, Some(Selection::ArenaObject { side: ONE, index: 1 }));
    assert_warned(&app, &text);
}

/// Once the last problem is mended, the list says the fight can start.
#[test]
fn once_mended_the_list_says_the_fight_can_start() {
    let mut app = with_problem();
    assert_eq!(texts(&mut app), [format!("Disciple of side 1: {FOREIGN}")]);
    select(&mut app, at(20, 32));
    tap(&mut app, &[], KeyCode::Delete);
    assert_eq!(texts(&mut app), ["None: the fight can start"]);
    assert_eq!(panel_text(&mut app, PanelText::ProblemsHeader), "Problems (0)");
}
