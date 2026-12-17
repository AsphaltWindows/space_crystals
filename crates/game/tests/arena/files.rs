//! An Arena setup's file (`core/arena.md > After a fight`: setups saved and loaded by name): a setup saved under its
//! name in the setups' folder (`ArenaDir`) and loaded back whole, a new one numbered when its name is taken, one
//! loaded, fought and edited saved back to its own file; unsaved changes guarded as a map's (Load asked for twice,
//! Main Menu's leave dialog); a file refused with a message, and a setup whose fight can't start loaded with a
//! warning.

use std::path::PathBuf;

use bevy::prelude::*;
use sc_ai::CombatMode;
use sc_sim::{Category, Faction, ObjectKind, PlayerId, Rotation};
use space_crystals::editor::actions::EditorAction as A;
use space_crystals::editor::arena::fight::ArenaFight;
use space_crystals::editor::arena::placing::side_kinds;
use space_crystals::editor::doc::EditorDoc;
use space_crystals::editor::files::{self, ArenaSetup};
use space_crystals::editor::state::{EditorFiles, EditorStatus, EditorUi, StatusLevel};
use space_crystals::editor::tools::{EditorTools, Tool};
use space_crystals::editor::ui::UiAction;
use space_crystals::editor::ui::texts::LeaveOverlay;
use space_crystals::front_end::AppScreen;
use space_crystals::playtest_menu::MenuButton;

use super::after::{click, start};
use super::{act, arena_dir, arena_setup, at, editor_doc, enter, place, shown, sides, sim, tap, tools};

/// A unit of `faction` that can be placed.
fn unit_of(faction: Faction) -> ObjectKind {
    side_kinds(faction)
        .find(|k| k.def().category == Category::Unit)
        .expect("a unit")
}

/// Raises a hill under a one-tile brush at tile (`x`, `y`).
fn hill(app: &mut App, x: i32, y: i32) {
    act(
        app,
        [A::SetElevation(3), A::SetBrush(1), A::Press(at(x, y)), A::Release],
    );
}

/// A new setup named `name` that can start its fight: side 1 the GDO's and side 2 the Cults', each with a unit placed
/// by Place, side 1's turned to face north; a hill raised; side 2 played, the combat AI holding its position.
fn named_setup(name: &str) -> App {
    let mut app = arena_setup();
    let (a, b) = (Faction::Gdo, Faction::Cults);
    act(
        &mut app,
        [
            A::SetName(name.into()),
            A::SetSideFaction(PlayerId(1), a),
            A::SetSideFaction(PlayerId(2), b),
        ],
    );
    act(
        &mut app,
        [
            A::SetSideKind(PlayerId(1), unit_of(a)),
            A::Press(at(10, 32)),
            A::Release,
        ],
    );
    act(
        &mut app,
        [
            A::SetSideKind(PlayerId(2), unit_of(b)),
            A::Press(at(50, 32)),
            A::Release,
        ],
    );
    hill(&mut app, 20, 20);
    let mut doc = app.world_mut().resource_mut::<EditorDoc>();
    doc.edit_arena(|start| start.sides[0].objects[0].facing = Rotation::R270)
        .expect("an Arena setup");
    app.update();
    act(
        &mut app,
        [A::SetPlayedSide(PlayerId(2)), A::SetCombatMode(CombatMode::Hold)],
    );
    assert!(
        sides(&app).sides.iter().all(|side| side.objects.len() == 1),
        "a unit each"
    );
    assert_ne!(fight(&app), ArenaFight::default());
    app
}

fn fight(app: &App) -> ArenaFight {
    *app.world().resource::<ArenaFight>()
}

/// The setup as its screen holds it: its ground, what each side starts with and the fight's choices.
fn on_screen(app: &App) -> ArenaSetup {
    ArenaSetup {
        ground: editor_doc(app).map().clone(),
        start: sides(app).clone(),
        fight: fight(app),
    }
}

fn status(app: &App) -> (StatusLevel, String) {
    let status = app.world().resource::<EditorStatus>();
    (status.level, status.message.clone())
}

/// The saved setups the screen lists.
fn listed(app: &App) -> Vec<PathBuf> {
    app.world().resource::<EditorFiles>().maps.clone()
}

/// The actions of every button shown.
fn buttons(app: &mut App) -> Vec<A> {
    let world = app.world_mut();
    world.query::<&UiAction>().iter(world).map(|b| b.0.clone()).collect()
}

fn leave_dialog(app: &mut App) -> Visibility {
    let world = app.world_mut();
    *world
        .query_filtered::<&Visibility, With<LeaveOverlay>>()
        .single(world)
        .expect("one leave dialog")
}

/// Leaves a setup with nothing unsaved for the main menu, and enters a new one.
fn leave_and_enter_again(app: &mut App) {
    act(app, [A::Leave]);
    app.update();
    assert_eq!(shown(app), AppScreen::MainMenu, "nothing unsaved: left at once");
    enter(app, AppScreen::ArenaSetup);
}

/// Save writes a new setup, the fight's choices with it, to its name's file in the setups' folder, and lists it; Load,
/// on a new setup, brings the whole setup back: its ground and name, each side's faction and objects (a unit's facing
/// too) and the fight's choices, with no history, nothing to place for side 2 and the sim showing it.
#[test]
fn a_setup_saved_under_its_name_loads_back_the_same() {
    let mut app = named_setup("Duel at Dawn");
    let saved = on_screen(&app);
    assert!(editor_doc(&app).is_dirty());
    act(&mut app, [A::Save]);
    let path = arena_dir(&app).join("duel_at_dawn.json");
    let shown_path = files::display_path(&path);
    assert_eq!(status(&app), (StatusLevel::Info, format!("Saved {shown_path}")));
    assert_eq!(editor_doc(&app).path(), Some(path.as_path()));
    assert!(!editor_doc(&app).is_dirty());
    assert_eq!(files::load_arena(&path), Ok(saved.clone()));
    assert_eq!(listed(&app), std::slice::from_ref(&path));
    app.update();
    assert!(
        buttons(&mut app).contains(&A::Open(path.clone())),
        "the saved setups' list"
    );

    leave_and_enter_again(&mut app);
    assert_ne!(on_screen(&app), saved, "a new setup");
    assert_eq!(listed(&app), std::slice::from_ref(&path), "listed on entering");
    let faction = sides(&app).sides[1].faction;
    act(&mut app, [A::SetSideKind(PlayerId(2), unit_of(faction))]);
    assert_eq!((tools(&app).tool, tools(&app).side), (Tool::Place, PlayerId(2)));
    act(&mut app, [A::Open(path.clone())]);
    assert_eq!(status(&app), (StatusLevel::Info, format!("Opened {shown_path}")));
    assert_eq!(on_screen(&app), saved);
    assert_eq!(editor_doc(&app).map().name, "Duel at Dawn");
    assert_eq!(editor_doc(&app).path(), Some(path.as_path()));
    assert!(!editor_doc(&app).is_dirty());
    assert!(!editor_doc(&app).can_undo(), "the history starts again");
    let fresh = EditorTools::default();
    assert_eq!((tools(&app).tool, tools(&app).side), (fresh.tool, fresh.side));
    app.update();
    assert_eq!(sim(&app).objects().count(), 2, "the sim shows it");
    let _ = std::fs::remove_dir_all(arena_dir(&app));
}

/// A new setup is saved to its name's file, numbered when that file is taken, as a new map is.
#[test]
fn a_new_setup_whose_name_is_taken_is_saved_numbered() {
    let mut app = named_setup("Duel");
    act(&mut app, [A::Save]);
    let dir = arena_dir(&app);
    let first = dir.join("duel.json");
    assert_eq!(editor_doc(&app).path(), Some(first.as_path()));

    leave_and_enter_again(&mut app);
    assert_eq!(editor_doc(&app).path(), None, "a new setup");
    act(&mut app, [A::SetName("Duel".into()), A::Save]);
    let second = dir.join("duel-2.json");
    assert_eq!(editor_doc(&app).path(), Some(second.as_path()));
    assert_eq!(listed(&app), [second.clone(), first.clone()]);
    assert_eq!(files::load_arena(&second), Ok(on_screen(&app)));
    assert_ne!(files::load_arena(&first), Ok(on_screen(&app)), "the first kept");
    let _ = std::fs::remove_dir_all(dir);
}

/// A setup loaded from its file, fought and brought back by Edit is still that file's: its changes are saved back to
/// it, and no other file is written.
#[test]
fn a_setup_loaded_fought_and_edited_saves_back_to_its_own_file() {
    let mut app = named_setup("Duel");
    act(&mut app, [A::Save]);
    let path = arena_dir(&app).join("duel.json");
    leave_and_enter_again(&mut app);
    act(&mut app, [A::Open(path.clone())]);
    assert_eq!(editor_doc(&app).path(), Some(path.as_path()));

    start(&mut app);
    tap(&mut app, &[], KeyCode::F10);
    click(&mut app, MenuButton::Edit);
    app.update();
    assert_eq!(shown(&app), AppScreen::ArenaSetup);
    assert_eq!(editor_doc(&app).path(), Some(path.as_path()), "still its file's");
    assert!(!editor_doc(&app).is_dirty(), "nothing unsaved");

    hill(&mut app, 40, 10);
    act(&mut app, [A::SetCombatMode(CombatMode::AttackMove)]);
    assert!(editor_doc(&app).is_dirty());
    act(&mut app, [A::Save]);
    assert!(!editor_doc(&app).is_dirty());
    assert_eq!(editor_doc(&app).path(), Some(path.as_path()));
    assert_eq!(listed(&app), std::slice::from_ref(&path), "no other file");
    assert_eq!(files::load_arena(&path), Ok(on_screen(&app)));
    assert_eq!(fight(&app).mode, CombatMode::AttackMove);
    let _ = std::fs::remove_dir_all(arena_dir(&app));
}

/// A setup brought back by Edit with unsaved changes still has them: Main Menu asks about them.
#[test]
fn a_setup_fought_with_unsaved_changes_still_has_them_after_edit() {
    let mut app = named_setup("Duel");
    assert!(editor_doc(&app).is_dirty());
    start(&mut app);
    tap(&mut app, &[], KeyCode::F10);
    click(&mut app, MenuButton::Edit);
    app.update();
    assert_eq!(shown(&app), AppScreen::ArenaSetup);
    assert!(editor_doc(&app).is_dirty(), "still unsaved");
    act(&mut app, [A::Leave]);
    assert!(app.world().resource::<EditorUi>().leave_asked, "the leave dialog");
}

/// Load over unsaved changes is asked for twice, as a map's Open is: the first only warns, the setup kept as it is;
/// the second loads the file. A change of the fight's choices alone is an unsaved change too.
#[test]
fn load_over_unsaved_changes_is_asked_for_twice() {
    let mut app = named_setup("Duel");
    act(&mut app, [A::Save]);
    let path = arena_dir(&app).join("duel.json");
    let saved = on_screen(&app);

    hill(&mut app, 40, 10);
    let changed = on_screen(&app);
    act(&mut app, [A::Open(path.clone())]);
    let (level, message) = status(&app);
    assert_eq!(level, StatusLevel::Warning, "{message}");
    assert!(message.starts_with("Unsaved changes"), "{message}");
    assert_eq!(on_screen(&app), changed, "not loaded yet");
    act(&mut app, [A::Open(path.clone())]);
    assert_eq!(on_screen(&app), saved, "loaded the second time");
    assert!(!editor_doc(&app).is_dirty());

    act(&mut app, [A::SetCombatMode(CombatMode::AttackMove)]);
    assert!(editor_doc(&app).is_dirty(), "the combat AI's mode changed");
    act(&mut app, [A::Open(path.clone())]);
    assert_eq!(status(&app).0, StatusLevel::Warning);
    assert_eq!(fight(&app).mode, CombatMode::AttackMove, "not loaded yet");
    act(&mut app, [A::Open(path)]);
    assert_eq!(on_screen(&app), saved, "loaded the second time");
    let _ = std::fs::remove_dir_all(arena_dir(&app));
}

/// Main Menu over unsaved changes opens the leave dialog on the setup's screen; its Save writes the setup to its name's
/// file and leaves for the main menu, and the setup is listed when the screen is entered again.
#[test]
fn main_menu_over_unsaved_changes_asks_and_its_save_writes_the_file() {
    let mut app = named_setup("Duel");
    let setup = on_screen(&app);
    act(&mut app, [A::Leave]);
    app.update();
    assert!(app.world().resource::<EditorUi>().leave_asked);
    assert_eq!(leave_dialog(&mut app), Visibility::Inherited, "the dialog shown");
    assert_eq!(shown(&app), AppScreen::ArenaSetup);

    act(&mut app, [A::LeaveSave]);
    app.update();
    assert_eq!(shown(&app), AppScreen::MainMenu);
    let path = arena_dir(&app).join("duel.json");
    assert_eq!(files::load_arena(&path), Ok(setup));
    enter(&mut app, AppScreen::ArenaSetup);
    assert_eq!(listed(&app), [path]);
    let _ = std::fs::remove_dir_all(arena_dir(&app));
}

/// A change of the AI's mode alone, on a saved setup, counts as unsaved: Main Menu opens the leave dialog.
#[test]
fn a_change_of_the_ai_mode_alone_is_unsaved_and_asks_on_main_menu() {
    let mut app = named_setup("Duel");
    act(&mut app, [A::Save]);
    act(&mut app, [A::SetCombatMode(sc_ai::CombatMode::AttackMove)]);
    act(&mut app, [A::Leave]);
    app.update();
    assert!(app.world().resource::<EditorUi>().leave_asked);
    assert_eq!(leave_dialog(&mut app), Visibility::Inherited, "the dialog shown");
    assert_eq!(shown(&app), AppScreen::ArenaSetup);
    let _ = std::fs::remove_dir_all(arena_dir(&app));
}

/// A file that isn't an Arena setup, or is one of another version, is refused with the reason in the status line, the
/// setup on the screen kept.
#[test]
fn a_bad_file_is_refused_with_a_message() {
    let mut app = named_setup("Duel");
    act(&mut app, [A::Save]);
    let dir = arena_dir(&app);
    let own = dir.join("duel.json");
    let text = std::fs::read_to_string(&own).unwrap();
    let kept = on_screen(&app);

    let garbled = dir.join("garbled.json");
    std::fs::write(&garbled, "{ not json").unwrap();
    let newer = dir.join("newer.json");
    assert!(text.contains("\"version\": 1"), "{text}");
    std::fs::write(&newer, text.replacen("\"version\": 1", "\"version\": 2", 1)).unwrap();
    for (path, reason) in [(garbled, "is not an Arena setup"), (newer, "of version 2")] {
        act(&mut app, [A::Open(path.clone())]);
        let (level, message) = status(&app);
        assert_eq!(level, StatusLevel::Error, "{message}");
        assert!(message.starts_with("Can't open: "), "{message}");
        assert!(message.contains(reason), "{message}");
        assert_eq!(on_screen(&app), kept);
        assert_eq!(editor_doc(&app).path(), Some(own.as_path()));
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// A setup whose fight can't start (an object put in by an edit of the document where placing refuses it) is saved
/// and loaded all the same, each with a warning that names its first problem.
#[test]
fn a_setup_with_a_problem_saves_and_loads_with_a_warning() {
    let mut app = named_setup("Overlap");
    let unit = sides(&app).sides[0].objects[0].kind;
    place(&mut app, 0, unit, at(10, 32));
    act(&mut app, [A::Save]);
    let path = arena_dir(&app).join("overlap.json");
    let shown_path = files::display_path(&path);
    let (level, message) = status(&app);
    assert_eq!(level, StatusLevel::Warning, "{message}");
    let saved_with = format!("Saved {shown_path}, but the fight can't start: side 1 object");
    assert!(message.starts_with(&saved_with), "{message}");
    assert!(message.contains("overlaps"), "{message}");
    let saved = on_screen(&app);

    leave_and_enter_again(&mut app);
    act(&mut app, [A::Open(path.clone())]);
    assert_eq!(on_screen(&app), saved, "loaded");
    let (level, message) = status(&app);
    assert_eq!(level, StatusLevel::Warning, "{message}");
    let opened_with = format!("Opened {shown_path}, but the fight can't start: side 1 object");
    assert!(message.starts_with(&opened_with), "{message}");
    let _ = std::fs::remove_dir_all(arena_dir(&app));
}
