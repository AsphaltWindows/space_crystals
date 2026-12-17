//! Starting an Arena setup's fight (`core/arena.md > The fight`): Start closed and refused while the setup has a
//! problem; the fight started as a game, the side played the local player's against a combat AI in the mode chosen,
//! on the Arena's rules; the setup kept once its screen is left for the fight.

use bevy::prelude::*;
use sc_ai::CombatMode;
use sc_sim::{Category, Faction, ObjectKind, PlayerId};
use space_crystals::ClientMode;
use space_crystals::ai_players::{AiPlayers, CombatSlot};
use space_crystals::editor::actions::EditorAction as A;
use space_crystals::editor::arena::fight::ArenaFight;
use space_crystals::editor::arena::placing::side_kinds;
use space_crystals::editor::arena::start::KeptArena;
use space_crystals::editor::doc::EditorDoc;
use space_crystals::editor::state::EditorStatus;
use space_crystals::editor::ui::UiState;
use space_crystals::front_end::AppScreen;
use space_crystals::front_end::launch::{Launch, quit_to_menu};
use space_crystals::sim_driver::{LoadedScenario, LocalPlayer, SimControl};

use super::{act, arena_setup, at, editor_doc, enter, mode, place, shown, sides, sim};

/// A unit of `faction` that can be placed.
fn unit_of(faction: Faction) -> ObjectKind {
    side_kinds(faction)
        .find(|k| k.def().category == Category::Unit)
        .expect("a unit")
}

/// A setup that can start its fight: side 1 the GDO's and side 2 the Cults', each with a unit placed by Place.
fn ready_setup() -> App {
    let mut app = arena_setup();
    let (a, b) = (Faction::Gdo, Faction::Cults);
    act(
        &mut app,
        [A::SetSideFaction(PlayerId(1), a), A::SetSideFaction(PlayerId(2), b)],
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
    assert!(
        sides(&app).sides.iter().all(|side| side.objects.len() == 1),
        "a unit each"
    );
    app
}

/// Whether Start's button is open.
fn start_open(app: &mut App) -> bool {
    app.world_mut()
        .run_system_cached(|state: UiState| state.is_enabled(&A::StartFight))
        .expect("the editor's state")
}

fn status(app: &App) -> String {
    app.world().resource::<EditorStatus>().message.clone()
}

/// Presses Start, and runs the frame that leaves the setup's screen for the fight.
fn start(app: &mut App) {
    act(app, [A::StartFight]);
    app.update();
}

/// Start is closed and refused, with the first problem, while the setup has one: an object put in by an edit of the
/// document where placing refuses it. With the edit undone, Start is open again.
#[test]
fn start_is_refused_while_the_setup_has_a_problem() {
    let mut app = ready_setup();
    assert!(start_open(&mut app), "a setup with no problem");
    let unit = sides(&app).sides[0].objects[0].kind;
    place(&mut app, 0, unit, at(10, 32));
    assert!(!start_open(&mut app), "an overlap");
    act(&mut app, [A::StartFight]);
    let status = status(&app);
    assert!(status.starts_with("Can't start the fight: side 1 object"), "{status}");
    assert!(status.contains("overlaps"), "{status}");
    app.update();
    assert_eq!(shown(&app), AppScreen::ArenaSetup);
    assert_eq!(mode(&app), ClientMode::Editor);
    assert!(!app.world().contains_resource::<Launch>());
    act(&mut app, [A::Undo]);
    assert!(start_open(&mut app), "the overlap undone");
}

/// Start goes in game: the side played is the local player, a combat AI in the mode chosen plays the other, and no
/// full computer player; the sim, running, is the setup's on the Arena's rules. From either side, in both modes.
#[test]
fn start_plays_the_side_chosen_against_the_combat_ai() {
    for (played, other, ai_mode) in [
        (PlayerId(1), PlayerId(2), CombatMode::AttackMove),
        (PlayerId(2), PlayerId(1), CombatMode::Hold),
    ] {
        let mut app = ready_setup();
        act(&mut app, [A::SetPlayedSide(played), A::SetCombatMode(ai_mode)]);
        let setup = sides(&app).clone();
        start(&mut app);
        assert_eq!(shown(&app), AppScreen::InGame, "{ai_mode:?}");
        assert_eq!(mode(&app), ClientMode::Game);
        assert_eq!(app.world().resource::<LocalPlayer>().0, played);
        let slot = CombatSlot {
            player: other,
            mode: ai_mode,
        };
        let ais = app.world().resource::<AiPlayers>();
        assert_eq!(ais.combat_slots(), [slot]);
        assert!(ais.slots().is_empty(), "no full computer player");
        assert!(ais.controls(other) && !ais.controls(played));
        let launch = app.world().resource::<Launch>();
        assert_eq!((launch.player, launch.combat.as_slice()), (played, [slot].as_slice()));
        let config = sim(&app).config();
        assert!(config.full_vision && config.power_free && config.defeat_when_nothing_left);
        assert_eq!(app.world().resource::<LoadedScenario>().0.arena.as_ref(), Some(&setup));
        let owners: Vec<_> = sim(&app).objects().filter_map(|o| o.owner).collect();
        assert!(
            owners.contains(&PlayerId(1)) && owners.contains(&PlayerId(2)),
            "{owners:?}"
        );
        assert!(!app.world().resource::<SimControl>().paused, "the fight runs");
    }
}

/// Leaving the setup for its fight keeps the setup as it was left: its ground, what each side starts with and the
/// fight's choices, while the editor is torn down around the fight's sim. The main menu's Arena starts a blank setup.
#[test]
fn the_setup_left_for_the_fight_is_kept() {
    let mut app = ready_setup();
    act(
        &mut app,
        [A::SetElevation(3), A::SetBrush(1), A::Press(at(20, 20)), A::Release],
    );
    act(
        &mut app,
        [A::SetPlayedSide(PlayerId(2)), A::SetCombatMode(CombatMode::Hold)],
    );
    let left = KeptArena {
        ground: editor_doc(&app).map().clone(),
        start: sides(&app).clone(),
        fight: *app.world().resource::<ArenaFight>(),
        path: None,
        unsaved: true,
    };
    start(&mut app);
    assert_eq!(app.world().get_resource::<KeptArena>(), Some(&left));
    assert!(!app.world().contains_resource::<EditorDoc>(), "the editor is torn down");
    assert!(!app.world().contains_resource::<ArenaFight>());
    assert_eq!(
        app.world().resource::<LoadedScenario>().0.map,
        left.ground,
        "the fight's sim stays"
    );
    quit_to_menu(app.world_mut());
    app.update();
    enter(&mut app, AppScreen::ArenaSetup);
    assert!(
        sides(&app).sides.iter().all(|side| side.objects.is_empty()),
        "a blank setup"
    );
    assert_eq!(*app.world().resource::<ArenaFight>(), ArenaFight::default());
}
