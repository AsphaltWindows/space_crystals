//! A setup's ground and sides as the editor edits them (`core/arena.md > Setup`, Tools): the terrain tools' strokes
//! and their undo, each side's objects shown by the sim with its side's player, and the map's own actions refused.

use bevy::prelude::*;
use sc_sim::scenario::arena;
use sc_sim::{Category, Faction, ObjectKind, PlayerId, TilePos, TilePresetId};
use space_crystals::ClientMode;
use space_crystals::editor::actions::{EditorAction as A, PlayTestRequest};
use space_crystals::editor::arena::placing::side_kinds;
use space_crystals::editor::creation::NewMapDialog;
use space_crystals::editor::tools::Tool;
use space_crystals::front_end::AppScreen;
use space_crystals::map_render::MapView;
use space_crystals::object_render::ObjectVisual;
use space_crystals::sim_driver::LoadedScenario;

use super::{act, arena_setup, at, editor_doc, mode, place, shown, sides, sim, tap, tile, tools};

fn level(app: &App, x: i32, y: i32) -> Option<u8> {
    editor_doc(app).map().terrain.tile_level(TilePos::new(x, y))
}

fn visual_count(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&ObjectVisual>().iter(world).count()
}

/// The owner the sim shows the one `kind` with.
fn owner(app: &App, kind: ObjectKind) -> Option<PlayerId> {
    let mut found = sim(app).objects().filter(|o| o.kind == kind);
    let object = found.next().unwrap_or_else(|| panic!("no {kind:?} shown"));
    assert!(found.next().is_none(), "one {kind:?}");
    object.owner
}

/// The terrain tools shape the ground, each stroke one undo step, and the sim and the map mesh follow; Ctrl+Z undoes
/// the strokes back to the blank ground and Ctrl+Shift+Z redoes them.
#[test]
fn the_terrain_tools_shape_the_ground_and_ctrl_z_undoes_them() {
    let mut app = arena_setup();
    let builds = app.world().resource::<MapView>().builds;
    act(
        &mut app,
        [A::SetPreset(TilePresetId::WATER), A::Press(at(5, 5)), A::Release],
    );
    assert_eq!(tile(&app, 5, 5).preset, TilePresetId::WATER);
    act(
        &mut app,
        [A::SetElevation(3), A::SetBrush(1), A::Press(at(20, 20)), A::Release],
    );
    assert_eq!(level(&app, 20, 20), Some(3), "raised ground");
    assert_eq!(editor_doc(&app).undo_depth(), 2);
    assert_eq!(*sim(&app).map(), editor_doc(&app).map().terrain, "the sim follows");
    assert!(
        app.world().resource::<MapView>().builds > builds,
        "the map mesh follows"
    );

    tap(&mut app, &[KeyCode::ControlLeft], KeyCode::KeyZ);
    assert_eq!(level(&app, 20, 20), Some(0));
    assert_eq!(tile(&app, 5, 5).preset, TilePresetId::WATER);
    tap(&mut app, &[KeyCode::ControlLeft], KeyCode::KeyZ);
    assert_eq!(*editor_doc(&app).map(), arena::ground(), "the blank ground again");
    assert!(!editor_doc(&app).is_dirty());
    assert_eq!(
        *sim(&app).map(),
        editor_doc(&app).map().terrain,
        "the sim follows the undo"
    );

    tap(&mut app, &[KeyCode::ControlLeft, KeyCode::ShiftLeft], KeyCode::KeyZ);
    assert_eq!(tile(&app, 5, 5).preset, TilePresetId::WATER);
    assert!(
        sides(&app).sides.iter().all(|s| s.objects.is_empty()),
        "the sides as they were"
    );
}

/// An object added to a side shows in the sim with its side's player, as one undo step, which Ctrl+Z takes back with
/// the object.
#[test]
fn a_sides_object_shows_with_its_player_and_undoes() {
    let mut app = arena_setup();
    place(&mut app, 0, ObjectKind::Rocketman, at(10, 32));
    place(&mut app, 1, ObjectKind::Peacekeeper, at(50, 32));
    assert_eq!(editor_doc(&app).undo_depth(), 2);
    assert_eq!(owner(&app, ObjectKind::Rocketman), Some(PlayerId(1)));
    assert_eq!(owner(&app, ObjectKind::Peacekeeper), Some(PlayerId(2)));
    assert_eq!(sim(&app).objects().count(), 2);
    assert_eq!(
        app.world().resource::<LoadedScenario>().0.arena.as_ref(),
        editor_doc(&app).arena()
    );
    assert!(visual_count(&mut app) > 0, "the objects are drawn");

    tap(&mut app, &[KeyCode::ControlLeft], KeyCode::KeyZ);
    assert!(sides(&app).sides[1].objects.is_empty());
    assert_eq!(owner(&app, ObjectKind::Rocketman), Some(PlayerId(1)));
    assert_eq!(sim(&app).objects().count(), 1, "the sim follows the undo");
    tap(&mut app, &[KeyCode::ControlLeft], KeyCode::KeyZ);
    assert_eq!(sim(&app).objects().count(), 0);
    assert!(!editor_doc(&app).is_dirty());
    app.update();
    assert_eq!(visual_count(&mut app), 0, "and so do the drawn objects");
}

/// The map's own actions change nothing in a setup: the tools that place a map's objects, slots and cameras or edit
/// its layouts, its size and slots, a new map, and play-tests.
#[test]
fn the_maps_own_actions_change_nothing() {
    let mut app = arena_setup();
    let before = tools(&app).clone();
    let slot = editor_doc(&app).map().slot_ids().next().unwrap();
    act(
        &mut app,
        [
            A::SetTool(Tool::Start),
            A::SetTool(Tool::CameraStart),
            A::SetTool(Tool::Layout),
            A::Resize { width: 32, height: 32 },
            A::AddSlots,
            A::RemoveSlots(slot),
            A::SetStart(slot, TilePos::new(5, 5)),
            A::NewMap,
            A::PlayTest,
        ],
    );
    app.update();
    let doc = editor_doc(&app);
    assert_eq!(*doc.map(), arena::ground());
    assert!(sides(&app).sides.iter().all(|s| s.objects.is_empty()));
    assert!(!doc.can_undo() && !doc.is_dirty());
    assert_eq!(*tools(&app), before);
    assert!(!app.world().resource::<NewMapDialog>().open, "no creation dialog");
    assert!(!app.world().resource::<PlayTestRequest>().0, "no play-test");
    assert_eq!((shown(&app), mode(&app)), (AppScreen::ArenaSetup, ClientMode::Editor));
}

/// A turret placed on ground raised with the Height tool is accepted, and the fight starts it on that height
/// (`core/arena.md > Setup`, Tools).
#[test]
fn a_turret_on_raised_ground_starts_its_fight_on_that_height() {
    let mut app = arena_setup();
    let (a, b) = (Faction::Syndicate, Faction::Gdo);
    act(
        &mut app,
        [A::SetSideFaction(PlayerId(1), a), A::SetSideFaction(PlayerId(2), b)],
    );
    act(
        &mut app,
        [A::SetElevation(3), A::SetBrush(1), A::Press(at(20, 20)), A::Release],
    );
    assert_eq!(level(&app, 20, 20), Some(3), "raised ground");
    act(
        &mut app,
        [
            A::SetSideKind(PlayerId(1), ObjectKind::LaserTurret),
            A::Press(at(20, 20)),
            A::Release,
        ],
    );
    assert_eq!(
        sides(&app).sides[0].objects.len(),
        1,
        "the turret is accepted on the height"
    );
    let unit = side_kinds(b)
        .find(|k| k.def().category == Category::Unit)
        .expect("a unit");
    act(
        &mut app,
        [A::SetSideKind(PlayerId(2), unit), A::Press(at(20, 30)), A::Release],
    );
    act(&mut app, [A::StartFight]);
    app.update();
    assert_eq!(shown(&app), AppScreen::InGame);
    let sim = sim(&app);
    let turret = sim
        .objects()
        .find(|o| o.kind == ObjectKind::LaserTurret)
        .expect("the turret in the fight");
    assert_eq!(sim.map().elevation_level(turret.pos), 3, "on the raised ground");
}
