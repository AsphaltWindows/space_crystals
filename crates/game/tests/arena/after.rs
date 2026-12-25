//! After an Arena fight (`core/arena.md > After a fight`), and leaving one under way (`core/arena.md > The fight`,
//! Leaving mid-fight): the fight played to its end shows its results above the end's menu, Restart, Edit and Quit;
//! F10's menu during the fight offers Restart, Edit and Quit too. Restart starts the same fight again, the combat AI in
//! the same mode; Edit returns to the setup as it was left; Quit to the main menu. Every other game's menu is
//! unchanged (`tests/game_end`, `tests/playtest_menu`). An input script goes on after its Edit, on the setup.

use std::path::Path;

use bevy::prelude::*;
use sc_ai::CombatMode;
use sc_sim::economy::Price;
use sc_sim::{Faction, ObjectKind, PlayerId};
use space_crystals::ai_players::{AiPlayers, CombatSlot};
use space_crystals::editor::actions::EditorAction as A;
use space_crystals::editor::arena::after::{FightResults, SideResult};
use space_crystals::editor::arena::fight::ArenaFight;
use space_crystals::editor::arena::placing::side_kinds;
use space_crystals::editor::arena::start::KeptArena;
use space_crystals::front_end::AppScreen;
use space_crystals::front_end::launch::Launch;
use space_crystals::input::InjectedInput;
use space_crystals::platform::SurfaceSize;
use space_crystals::playtest_menu::{
    MenuButton, MenuContent, MenuLayout, MenuPart, MenuRoot, PlaytestMenu, ResultsText,
};
use space_crystals::qa::{QaConfig, QaState};
use space_crystals::sim_driver::{LoadedScenario, SimRes};

use super::{act, arena_setup_with, at, editor_doc, enter, shown, sides, sim, tap};
use crate::front_end::menu_script::{click as script_click, run_to_exit, shot_paths, step};

/// The most frames a fight is given to end.
const FIGHT_FRAMES: u32 = 20_000;

/// The first unit of `faction` that can be placed and attacks.
fn fighter(faction: Faction) -> ObjectKind {
    side_kinds(faction)
        .find(|k| k.def().unit.as_ref().is_some_and(|u| u.attack.is_some()))
        .expect("a unit that attacks")
}

/// A setup ready for its fight: side 1 the GDO's and side 2 the Cults', a fighter each, placed within reach of each
/// other; a hill raised away from them; side `played` the local player's, the combat AI in `mode`.
fn setup(played: PlayerId, mode: CombatMode) -> App {
    setup_with(QaConfig::default(), played, mode)
}

/// [`setup`] in the QA run `qa`.
fn setup_with(qa: QaConfig, played: PlayerId, mode: CombatMode) -> App {
    let mut app = arena_setup_with(qa);
    let (a, b) = (Faction::Gdo, Faction::Cults);
    act(
        &mut app,
        [A::SetSideFaction(PlayerId(1), a), A::SetSideFaction(PlayerId(2), b)],
    );
    act(
        &mut app,
        [
            A::SetSideKind(PlayerId(1), fighter(a)),
            A::Press(at(30, 32)),
            A::Release,
        ],
    );
    act(
        &mut app,
        [
            A::SetSideKind(PlayerId(2), fighter(b)),
            A::Press(at(32, 32)),
            A::Release,
        ],
    );
    act(
        &mut app,
        [A::SetElevation(3), A::SetBrush(1), A::Press(at(20, 20)), A::Release],
    );
    act(&mut app, [A::SetPlayedSide(played), A::SetCombatMode(mode)]);
    assert!(
        sides(&app).sides.iter().all(|side| side.objects.len() == 1),
        "a unit each"
    );
    app
}

/// The setup as it stands on its screen: its ground, what each side starts with and the fight's choices.
fn kept(app: &App) -> KeptArena {
    KeptArena {
        ground: editor_doc(app).map().clone(),
        start: sides(app).clone(),
        fight: *app.world().resource::<ArenaFight>(),
        path: editor_doc(app).path().map(Path::to_path_buf),
        unsaved: editor_doc(app).is_dirty(),
    }
}

/// Presses Start, and runs the frame that leaves the setup's screen for the fight.
pub(super) fn start(app: &mut App) {
    act(app, [A::StartFight]);
    app.update();
    assert_eq!(shown(app), AppScreen::InGame);
}

/// The fight's objects, each one's kind and owner, in id order.
fn objects(app: &App) -> Vec<(ObjectKind, Option<PlayerId>)> {
    sim(app).objects().map(|o| (o.kind, o.owner)).collect()
}

/// Runs the fight a tick a frame till it ends, then the frame that opens the end's menu.
fn play_out(app: &mut App) {
    for _ in 0..FIGHT_FRAMES {
        app.update();
        if sim(app).outcome().is_some() {
            app.update();
            return;
        }
    }
    panic!("the fight hasn't ended in {FIGHT_FRAMES} frames");
}

fn menu(app: &App) -> PlaytestMenu {
    *app.world().resource::<PlaytestMenu>()
}

/// The open menu's layout on the surface, with its content: an Arena fight's buttons and, at its end, its results.
fn layout(app: &App) -> MenuLayout {
    let world = app.world();
    let menu = menu(app);
    let content = MenuContent::of(menu, world.get_resource::<Launch>(), world.resource::<SimRes>());
    let size = world.resource::<SurfaceSize>().logical();
    MenuLayout::of_content(menu, &content, size).expect("the menu is open")
}

fn buttons(app: &App) -> Vec<MenuButton> {
    layout(app).buttons.iter().map(|(b, _)| *b).collect()
}

/// Clicks `button` of the open menu, for a frame.
pub(super) fn click(app: &mut App, button: MenuButton) {
    let at = layout(app).button(button).expect("the menu has the button").center();
    let mut input = app.world_mut().resource_mut::<InjectedInput>();
    input.cursor = Some(at);
    input.mouse.press(MouseButton::Left);
    input.mouse.release(MouseButton::Left);
    app.update();
}

/// The results' text the menu shows, if it shows them: the menu open and its results' row placed.
fn results_shown(app: &mut App) -> Option<String> {
    let world = app.world_mut();
    let mut root = world.query_filtered::<&Visibility, With<MenuRoot>>();
    let open = *root.single(world).expect("the menu's root") != Visibility::Hidden;
    let placed = (world.query::<(&MenuPart, &Node)>().iter(world))
        .any(|(part, node)| *part == MenuPart::Results && node.display != Display::None);
    let shown = open && placed;
    let mut text = world.query_filtered::<&Text, With<ResultsText>>();
    let text = text.single(world).expect("the results' text").0.clone();
    shown.then_some(text)
}

/// What a launch starts: the scenario's setup and ground, the side played and the combat AI's slots.
fn launched(app: &App) -> (KeptArena, PlayerId, Vec<CombatSlot>) {
    let world = app.world();
    let launch = world.resource::<Launch>();
    let scenario = &world.resource::<LoadedScenario>().0;
    let fight = KeptArena {
        ground: scenario.map.clone(),
        start: scenario.arena.clone().expect("an Arena fight"),
        fight: ArenaFight::default(),
        path: None,
        unsaved: false,
    };
    assert_eq!(world.resource::<AiPlayers>().combat_slots(), launch.combat.as_slice());
    (fight, launch.player, launch.combat.clone())
}

/// The same fight started again: the same setup, side played and combat AI, from 0:00, its objects all back and
/// nothing over; the menu closed.
#[track_caller]
fn assert_started_again(
    app: &App,
    first: &(KeptArena, PlayerId, Vec<CombatSlot>),
    at_start: &[(ObjectKind, Option<PlayerId>)],
) {
    assert_eq!(shown(app), AppScreen::InGame);
    assert_eq!(&launched(app), first, "the same launch");
    assert!(sim(app).tick() <= 1, "from 0:00");
    assert_eq!(sim(app).outcome(), None);
    assert_eq!(objects(app), at_start, "every object back");
    assert_eq!(menu(app), PlaytestMenu::Closed);
}

/// Edit: back on the setup's screen, on the setup `left` as it was left, the sim showing it.
#[track_caller]
fn assert_edited(app: &App, left: &KeptArena) {
    assert_eq!(shown(app), AppScreen::ArenaSetup);
    assert_eq!(&kept(app), left);
    let loaded = &app.world().resource::<LoadedScenario>().0;
    assert_eq!((&loaded.map, loaded.arena.as_ref()), (&left.ground, Some(&left.start)));
    assert!(!app.world().contains_resource::<Launch>(), "the fight is left");
}

/// The fight played to its end shows its results (`FightResults`) above Restart, Edit and Quit, the panel on the
/// surface. Restart starts the same fight again: the same setup, side played and combat AI in the same mode, from
/// 0:00. F10's menu during it offers Resume, Restart, Edit and Quit, and Quit returns to the main menu.
#[test]
fn the_fights_end_shows_its_results_and_restart_starts_it_again() {
    let mut app = setup(PlayerId(1), CombatMode::AttackMove);
    start(&mut app);
    let first = launched(&app);
    let slot = CombatSlot {
        player: PlayerId(2),
        mode: CombatMode::AttackMove,
    };
    assert_eq!(first.2, [slot]);
    let at_start = objects(&app);
    assert_eq!(at_start.len(), 2);

    play_out(&mut app);
    assert_eq!(menu(&app), PlaytestMenu::GameEnd);
    assert_eq!(buttons(&app), [MenuButton::Restart, MenuButton::Edit, MenuButton::Quit]);
    let results = FightResults::of(sim(&app)).expect("the fight is over");
    let lines = results.lines();
    assert!(lines[0].ends_with(" wins") || lines[0].starts_with("Draw"), "{lines:?}");
    assert_eq!(results_shown(&mut app), Some(lines.join("\n")));
    let end = layout(&app);
    let size = app.world().resource::<SurfaceSize>().logical();
    let text = end.results.expect("the results' place");
    assert!(text.max.y <= end.buttons[0].1.min.y, "above the buttons");
    assert!(end.panel.min.y >= 0.0 && end.panel.max.y <= size.y, "on the surface");
    assert_eq!(end.title, None, "the banner tells the result");

    click(&mut app, MenuButton::Restart);
    assert_started_again(&app, &first, &at_start);
    assert_eq!(results_shown(&mut app), None);

    tap(&mut app, &[], KeyCode::F10);
    assert_eq!(menu(&app), PlaytestMenu::Paused);
    assert_eq!(
        buttons(&app),
        [
            MenuButton::Resume,
            MenuButton::Restart,
            MenuButton::Edit,
            MenuButton::Quit
        ]
    );
    assert_eq!(layout(&app).results, None, "no results while the fight goes on");
    click(&mut app, MenuButton::Quit);
    assert_eq!(shown(&app), AppScreen::MainMenu, "Quit returns to the main menu");
}

/// Edit at the fight's end returns to the setup as it was left: its ground, what each side starts with and the
/// fight's choices. The main menu's Arena still starts a blank setup.
#[test]
fn edit_at_the_fights_end_returns_to_the_setup_as_left() {
    let mut app = setup(PlayerId(1), CombatMode::AttackMove);
    let left = kept(&app);
    start(&mut app);
    play_out(&mut app);
    assert_eq!(menu(&app), PlaytestMenu::GameEnd);

    click(&mut app, MenuButton::Edit);
    app.update();
    assert_edited(&app, &left);
    assert!(editor_doc(&app).is_dirty(), "its changes still unsaved");

    act(&mut app, [A::Leave, A::LeaveDiscard]);
    app.update();
    assert_eq!(shown(&app), AppScreen::MainMenu);
    enter(&mut app, AppScreen::ArenaSetup);
    assert!(
        sides(&app).sides.iter().all(|side| side.objects.is_empty()),
        "a blank setup"
    );
    assert_eq!(*app.world().resource::<ArenaFight>(), ArenaFight::default());
}

/// An input script's Edit at the fight's end carries a screenshot (`space_crystals::qa`): the fight is left for its
/// setup, where the sim is at tick 0, short of the step's tick. The shot is taken there all the same, of the setup
/// kept, the step after it applies on the setup once it is up, with a shot of its own, and the run exits after it,
/// code 0.
#[test]
fn a_scripts_edit_at_the_fights_end_goes_on_on_the_setup() {
    // The Edit button's centre at the fight's end and the fight's last tick, from the same fight without a script.
    let mut probe = setup(PlayerId(1), CombatMode::AttackMove);
    start(&mut probe);
    play_out(&mut probe);
    let edit = layout(&probe).button(MenuButton::Edit).expect("Edit").center();
    let end = sim(&probe).tick();

    // Past the fight's end: the steps of later ticks come down to its last one.
    let after_end = 100_000;
    let marker = Vec2::new(5.0, 5.0);
    let shots = shot_paths("edit", 3);
    let mut results = step(after_end, edit);
    results.screenshot = Some(shots[0].clone());
    let mut leave = script_click(after_end, edit);
    leave.screenshot = Some(shots[1].clone());
    let mut on_setup = step(0, marker);
    on_setup.screenshot = Some(shots[2].clone());
    let qa = QaConfig {
        input_script: vec![results, leave, on_setup],
        // As the command line sets them without `--exit-at-tick`.
        exit_at_tick: Some(after_end),
        exit_after_script: true,
        ..Default::default()
    };
    let mut app = setup_with(qa, PlayerId(1), CombatMode::AttackMove);
    let left = kept(&app);
    start(&mut app);
    let (screens, exit) = run_to_exit(&mut app, &shots, end + 500);
    assert_eq!(
        exit,
        Some(AppExit::Success),
        "the run exits by itself; shots taken on {screens:?}"
    );
    assert_eq!(
        screens,
        [AppScreen::InGame, AppScreen::ArenaSetup, AppScreen::ArenaSetup]
    );
    assert_edited(&app, &left);
    let cursor = app.world().resource::<InjectedInput>().cursor;
    assert_eq!(cursor, Some(marker), "the last step applied on the setup");
    assert_eq!(app.world().resource::<QaState>().saved, shots);
    for shot in &shots {
        std::fs::remove_file(shot).unwrap();
    }
}

/// F10's menu during a fight, side 2 played against a combat AI holding its position: Restart starts the same fight
/// again, the combat AI holding still; Edit, from it too, returns to the setup as it was left.
#[test]
fn restart_and_edit_from_f10_during_the_fight() {
    let mut app = setup(PlayerId(2), CombatMode::Hold);
    let left = kept(&app);
    start(&mut app);
    let first = launched(&app);
    let slot = CombatSlot {
        player: PlayerId(1),
        mode: CombatMode::Hold,
    };
    assert_eq!(first.2, [slot]);
    let at_start = objects(&app);
    for _ in 0..10 {
        app.update();
    }

    tap(&mut app, &[], KeyCode::F10);
    assert_eq!(menu(&app), PlaytestMenu::Paused);
    assert_eq!(
        buttons(&app),
        [
            MenuButton::Resume,
            MenuButton::Restart,
            MenuButton::Edit,
            MenuButton::Quit
        ]
    );
    click(&mut app, MenuButton::Restart);
    assert_started_again(&app, &first, &at_start);

    tap(&mut app, &[], KeyCode::F10);
    click(&mut app, MenuButton::Edit);
    app.update();
    assert_edited(&app, &left);
}

/// A side's would-be spending (`core/arena.md > After a fight`) is shown in the totals' words where it isn't zero, and
/// a side that spent nothing has no such line.
#[test]
fn the_results_show_each_sides_would_be_spending_where_it_is_not_zero() {
    let side = |player: u8, would_have_spent: Price| SideResult {
        side: PlayerId(player),
        faction: Faction::Gdo,
        survivors: Vec::new(),
        would_have_spent,
    };
    let results = FightResults {
        winner: None,
        ended: 0,
        sides: vec![
            side(
                1,
                Price {
                    crystals: 125,
                    supplies: 1,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                    recruits: 0,
                },
            ),
            side(2, Price::default()),
        ],
    };
    let lines = results.lines();
    assert!(
        lines.contains(&"  Would have spent: 125 Space Crystals, 1 Supply".to_string()),
        "{lines:?}"
    );
    assert_eq!(
        lines.iter().filter(|l| l.contains("Would have spent")).count(),
        1,
        "{lines:?}"
    );
}
