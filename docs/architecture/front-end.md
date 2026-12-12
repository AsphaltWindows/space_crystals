# Front end

Read this when you add or change a screen of the client (the main menu, a menu, the game, the editor, the replay
viewer), or a system that must not run outside a game.

## Front end

The design is `core/game_flow.md`. The code is `crates/game/src/front_end.rs` and its modules.

**Screens.** One Bevy state, `AppScreen`: `MainMenu`, `CustomGame`, `ReplayList` (menu screens) and `InGame`,
`ReplayViewer`, `Editor` (world screens, `AppScreen::shows_world`). `FrontEndPlugin` inserts it at
`AppConfig::start`. `StatesPlugin` comes with `DefaultPlugins`; the headless platform (`platform.rs`) adds it to
`MinimalPlugins`.

**Entering and leaving.** A screen is entered by setting `NextState<AppScreen>`; the transition runs before `Update`.
A menu screen spawns its UI in `OnEnter(its screen)`, with `DespawnOnExit(its screen)` on its root, so leaving it
despawns it; its systems run with `in_state(its screen)`. Its root covers the whole surface, opaque, at the top
`GlobalZIndex`. On each change of screen (`show_world`), the world camera is on only on a world screen, and a menu
screen holds the input (`Modal`): its buttons read `ActionState::modal_pressed`, and the game's actions do nothing.
Each menu has a layout type (`MainMenuLayout`) that places its nodes and finds the button under a click, so headless
tests click it through the virtual mouse, as the playtest menu's do.

**The run condition.** `front_end::world_shown` is true on a world screen (and in an app without `AppScreen`). It
gates `StepSim` (`FixedUpdate`), the client's `ClientSystems::SyncSim`, `Actions` and `Present` sets (`Update`), the
playtest menu's `PreUpdate` system, and the HUD's visibility. `ClientSystems::Qa` is not gated: a QA run's
screenshots and exit work on a menu, at tick 0. A system outside those sets that should not run on a menu takes
`.run_if(world_shown)`. The sim's resources (`SimRes`, `LoadedScenario`, `LocalPlayer`, ...) exist on every screen:
before any game they hold `front_end::idle_scenario()`, an empty map no menu shows.

**The command line.** The flags pick the first screen: `--menu` the main menu, `--editor` the editor, `--replay` the
replay viewer, anything else a game (`AppConfig::new` too, so tests start in a game). `--menu` refuses the flags
that set up a game, and a QA run on it takes its screenshots and exits at tick 0:
`cargo run -- --menu --screenshot 0:menu.png`.

**Tests.** `crates/game/tests/front_end.rs`.
