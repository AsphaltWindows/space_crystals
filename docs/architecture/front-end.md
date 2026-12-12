# Front end

Read this when you add or change a screen of the client (the main menu, a menu, the game, the editor, the replay
viewer), or a system that must not run outside a game.

## Front end

The design is `core/game_flow.md`. The code is `crates/game/src/front_end.rs` and its modules.

**Screens.** One Bevy state, `AppScreen`: `MainMenu`, `CustomGame`, `ReplayList` (menu screens) and `InGame`,
`ReplayViewer`, `Editor` (world screens, `AppScreen::shows_world`). `FrontEndPlugin` inserts it at
`AppConfig::start`. `StatesPlugin` comes with `DefaultPlugins`; the headless platform (`platform.rs`) adds it to
`MinimalPlugins`.

**Widgets.** `front_end/widgets.rs`: a button (`menu_button`), a dropdown (`dropdown`) and a selectable list
(`select_list`), in the HUD's colours. A widget is an absolute node with a `WidgetBox` (percent of the surface's height,
x from its horizontal centre); the same box gives its node and the rectangle a click is tested against, so it works in
a window and in a headless test (no UI picking, as the main menu's and the playtest menu's layouts). A screen spawns
widgets under its root, holds the input (`Modal`) and reads `WidgetEvent` (`Clicked`, `Picked`, `Selected`); a screen
that lets a widget be found adds its own component beside it (the main menu's `MainMenuButton`). A value is the
component: `Dropdown::selected` / `value()`, `SelectList::selected`, which the screen may set (no event). A greyed
button (`enabled: false`) and a greyed row (`ListRow::unavailable(text, reason)`, which shows its reason) take no click;
an open dropdown takes the next click (a pick closes it with the option, a click elsewhere closes it unchanged); a list
longer than its box scrolls with the wheel (`ActionState::modal_wheel`, over the list; `scroll` is in rows). The nodes
under a widget are rebuilt when its component or the hovered part (`WidgetHover`) changes. A test clicks at a box's
`rect` through `InjectedInput`, or sends the event. `--widgets` opens `AppScreen::Widgets` (`front_end/gallery.rs`), one
of each, for QA: `cargo run -- --widgets --screenshot 0:widgets.png`. Tests: `crates/game/tests/front_end/widgets.rs`.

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

**The command line.** The flags pick the first screen: `--editor` the editor, `--replay` the replay viewer, a game by
`--game` (the default game) or any flag that picks one (`--scenario`, `--map`, `--factions`, `--ai`, `--player`,
`--record`, `--tuning`, `--commands`, `--input-script`), and with none of these the main menu (`--menu` is still
accepted and means the same; `AppConfig::new` starts in a game, so tests start in one). Leaving a game started so
returns to the main menu too; a QA run still exits at its tick. The menu refuses the flags that set up a game
(`--menu --map ...` is an error), and a QA run on it takes its screenshots and exits at tick 0:
`cargo run -- --screenshot 0:menu.png`. Today's default game: `cargo run -- --game`.

### Custom Game

`front_end/custom_game.rs`: Player 1's row (name, faction dropdown) and Player 2's (name with the computer's profile,
faction dropdown, profile dropdown from `sc_ai::Profile::ALL`), the map list, the picked map's name and description,
Start and Back. The parts carry a `CustomGameWidget` marker, for the tests that click them. The list shows every file
of `CustomGameMaps` (`maps/` at the repository root; a test points it at another folder) with two or more start
positions, scanned on entering the screen (`scan_maps`): a map whose scenario fails `Scenario::validate`, or a file
that is no map, is greyed with its first problem and can't be picked. Start is greyed until a map is picked; it rolls
the setup from the clock (`GameSetup::skirmish`: Random factions, distinct random slots), names the players
(`player_names`: `Player 1`, `Player 2 (computer "rush")`), builds the `Launch` (player 1 local, the computer on
player 2 with the dropdown's profile, no recording yet) and calls `start_game`; the launch keeps the rolled setup, so
the playtest menu's Restart plays the same game, and Quit returns to the main menu. A roll or validation that fails
shows its text above Start. Tests: `crates/game/tests/front_end/custom_game.rs`.

### Launch and teardown

`front_end/launch.rs`; its module docs list every piece of state. A game starts with
`start_game(world, Launch)`, on any screen: a `Launch` is the scenario (map, slots' players and factions, seed, game
options), the local player, the computer players with their profiles, the recording (its file and how restarts name
theirs) and the restart count. It ends the running game if there is one, then sets: a new `Sim` (`SimRes::replace`,
a new generation), `LoadedScenario`, `LocalPlayer`, the pending and recorded inputs, the pause, the camera's start
view, zoom and grab, the minimap's press, `AiPlayers` (new, of the launch's slots), the `Recorder` (if recorded), the
playtest menu closed, `Modal` off, the `Launch` itself, and `AppScreen::InGame`. The rest follows the sim: views,
selections, control groups, alerts and effects by its generation; the terrain's and grid's meshes, the minimap's
terrain and the fog layer by its map (`MapView::builds`; the fog's texture is replaced when the map's size changes);
the camera's bounds are the map's every frame (its first view is the launch's; the camera's `Startup` system sets
one only when no launch has: the editor, a playback, the menu). A game of the command line starts through it too
(`build_app`), and the playtest menu's Restart starts the running `Launch` again (its `restarts` counted, for the
replay's name).
Quit and Restart in a game that isn't over first give the local player's `Command::Leave` and step that one tick as
`step_sim` does (`launch::leave_game`, `sim_driver::step_now`, then the recorder's `record_step`), so the recording
ends with the leave and the result (`core/game_rules.md > End of Game`, leaving a game is a defeat); none when the gate
refuses it (the game over, the player defeated) or the local player sits in a computer player's seat.
`quit_to_menu` tears the game down: the recording written one last time (`Recorder::close`) and removed, `AiPlayers`
and `Launch` removed, the playtest menu closed, the sim back to `idle_scenario()`, and `AppScreen::MainMenu`; the
views stay hidden until the next game rebuilds them. The playtest menu (`PlaytestMenuPlugin`), the computer players
(`AiPlayersPlugin`) and the recorder (`RecordPlugin`) are always added: their systems run while their resource
(`Launch`, `AiPlayers`, `Recorder`) is there, so not on a menu, in the editor or in a replay's playback. A QA run
records only with `--record`, as before.

**Tests.** `crates/game/tests/front_end.rs`; Quit and the next game: `crates/game/tests/playtest_menu/quit.rs`.
