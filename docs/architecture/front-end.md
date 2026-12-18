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

### Load Replay and the replay viewer

`front_end/replay_list.rs`, from the main menu's Load Replay: the replay files (`*.json`) of the folder games are saved
to (`replay_list::replays_dir`: `MenuRecordings`'s, else `replays/`; a test sets `MenuRecordings` to a temporary
folder), scanned on entering the screen (`scan_replays`), newest first (by their date and time, else by file name, as
text). Each is read with `replay::read_info` only, never its inputs; a row (`ReplayChoice::text`, two lines in a
`select_list_of_rows` list) is its date and time and its map, then each player's name, faction and result (none before
the game's end). A replay with no info shows the date and time of its file name and can be picked; a file whose info
can't be read is greyed with the reason; one recorded at another simulation rate (`ReplayHead::check_rate`) is greyed
with its details and the reason, naming both rates, and doesn't open; an empty folder shows a line instead of the list.
Picking a row loads the replay (`load_choice`: `load_replay` and `Scenario::validate`) and calls `start_playback`; a
failure shows its text under the list, which stays. Back returns to the main menu. The parts carry a `ReplayListWidget`
marker.

`launch::start_playback(world, PlaybackSource, player)`, beside `start_game` and on any screen: it ends what ran (`end_game`),
then sets a new `Sim` of the replay's scenario, `LoadedScenario`, `LocalPlayer` (the given player: player 1 from the list, the command line's from `--replay`), the inputs and the pause,
the camera's start view, zoom and grab, the minimap's press, `Modal` off, the `Playback` resource (which keeps the
client's `Pace`, for the end) after checking tick 0 against the recording, and `AppScreen::ReplayViewer`.
`PlaybackPlugin` is always added; its systems run while a `Playback` is there. `--replay` starts through it too
(`build_app`). A playback starts in full vision: `start_playback` turns the fog off, and the `Playback` keeps the
fog toggle from before as it keeps the pace (`fog_before`, `pace_before`), both given back by `end_game`. The
game's own banner and results screen (`hud/outcome.rs`, `hud/results.rs`) don't show in a playback.

The viewer's own UI is `front_end/replay_viewer.rs`, spawned on entering `ReplayViewer` (`DespawnOnExit`), above the
HUD: `menu_button`s, each a `ReplayViewerButton` placed by `ReplayViewerButton::widget_box` (in the world view below
the top bar, clear of the HUD Bar and the minimap; placed again when the surface's shape changes). The viewer doesn't
hold the input, so a press of `InputAction::Select` over a button is its click, and the buttons take UI picking so
the click doesn't reach the map.
- **Vision** (top left): `Vision(ReplayVision::Full)` and one `Vision(ReplayVision::Player(id))` per player of the
  replay's sim. Full vision is `FogOfWar { enabled: false }`; a player's view is the fog on with `LocalPlayer` that
  player, so the fog layer, the object visuals, the minimap, the InfoPanel and what can be selected all follow it
  (`fog::LocalSight`). The sim keeps every player's vision and memory (`Sim::vision`, `PlayerVision::remembered`),
  so a view is that player's own at any tick. The shown vision is derived from those two resources
  (`ReplayVision::shown`), so the debug keys (F2, F3) move it too.
- **Speed** (left of Leave): `Pause` toggles `SimControl::paused` (not once the playback is over); `Speed(ReplaySpeed)`
  sets `Pace` to the first four of `playback::SPEEDS` (`Pace::Scaled` 0.5, 1, 2, 4) and resumes a paused playback.
- **Leave** (top right): `quit_to_menu`, whose `end_game` removes the `Playback` and gives the pace and the fog back:
  no step after it, the sim back to `idle_scenario()`, the main menu shown.
- The current vision, speed or pause has a `CURRENT_BORDER` border (`ReplayViewerButton::is_current`).
- **The progress bar** (`replay_viewer/progress.rs`, `ReplayProgressBar` at `PROGRESS_BAR`, centred above the HUD
  Bar): the share played (`ReplayProgress::at(tick, end_tick)`) filled from the left, and `played / length` in game
  time (`hud::results::game_time`). `ToggleBar`, right of it, flips `ProgressBarShown` (reset to shown on entering
  the viewer) and says what it does next (Hide bar / Show bar). The bar takes UI picking; a click on it seeks
  (below).
- **Seeking** (`replay/seek.rs`): a click on the shown bar (`use_buttons`) asks `Playback::seek_to` for the tick at
  its share of the bar (`progress::tick_at`: share × `end_tick`, within `0..=end_tick`), at any time, paused or over.
  The `Playback` keeps clones of the sim every `KEEP_INTERVAL` (16 s, 512 ticks; `KeptStates`): `check_checkpoint`
  keeps the ones play passes (tick 0 at the start), the seek those it passes. Measured on a computer-against-computer
  game of `dev_skirmish` (up to about 130 objects, at 16 frames a second): a clone takes about 300 KB and 0.1 ms, and
  the test build steps 10 to 25 ticks a millisecond; a 60-minute replay keeps 225 states, about 70 MB, and a jump
  steps at most 512 ticks past its kept state (256 ticks took about 25 ms). A seek starts from the latest of the kept
  states, the shown sim and the seek under way at or before its target (none if the shown sim is there), and steps a
  sim of its own with the recording's inputs in `advance_seek` (`Update`, before `ClientSystems::SyncSim`), for at
  most `SeekBudget` (`SEEK_FRAME_BUDGET`) a frame but at least a tick, verifying every checkpoint it passes as play
  does (`Playback::check`: the first desync is kept, logged and a QA failure). Meanwhile `SimControl::seeking` holds
  the shown sim (`may_step`), the playback's own systems and keys wait (`playback::seeking`), the bar shows the seek's
  tick (`Playback::shown_tick`), and only Leave and a new click on the bar (which retargets the seek) act. At the
  target, `SimRes::seek` swaps the seek's sim in: the `generation` changes, so whatever was built from events (combat
  effects, viewer events, notices, alerts, the views) starts over, and no `SimEventMessage` is written for the ticks
  stepped through; `SimRes::game` doesn't, so the selection (`ControlStates`) and the cameras kept per player stay,
  the selection dropping the objects that don't exist at the target as usual. `RecordedInputs` becomes the recording's
  inputs up to the tick reached, `Playback.checked` that tick. The view, `Pace`, `SimControl::paused`,
  `ProgressBarShown` and the camera are untouched: a playback paused at its end stays paused after a jump back, where
  Pause and the speeds work again, and the result banner follows the sim's tick and outcome by itself.
- **The result** (`replay_viewer/result.rs`): once the playback is over (its tick at `Playback::end_tick`, or the
  sim's outcome), `ReplayResultBanner` across the world view shows `ReplayResult::of(sim, replay)`: the title (`<name>
  wins`, `Draw`, or that the recording ends before the game did) and each player's name, faction and result, a
  player whose `Command::Leave` is in the recording marked as having left. It never takes the pointer; the controls
  and Leave keep working.

Tests: `crates/game/tests/front_end/replay_list.rs`, `crates/game/tests/front_end/replay_viewer.rs`,
`crates/game/tests/front_end/replay_seek.rs`.

### Map Editor

The main menu's Map Editor enters `AppScreen::Editor`, and the editor opens on a new default map (`core/game_flow.md >
Map Editor`); `--editor` starts on the same screen with the command line's map. The editor sets itself up on entering
the screen and tears itself down on leaving it (*Map editor > Entering and leaving*): it sets `ClientMode::Editor`
and back to `ClientMode::Game`, and on leaving puts the sim back to the empty one of before any game. The toolbar's
Main Menu leaves it for the main menu, from `--editor` too, asking Save, Discard or Cancel first when the map has unsaved changes. A play-test stays on the editor's screen. A game's start
and a replay's set `ClientMode::Game` too. Tests: `crates/game/tests/front_end/map_editor.rs`.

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
`quit_to_menu` tears the game (or a playback) down: the recording written one last time (`Recorder::close`) and removed, `AiPlayers`
and `Launch` removed, a `Playback` removed, the playtest menu closed, the sim back to `idle_scenario()`, and `AppScreen::MainMenu`; the
views stay hidden until the next game rebuilds them. The playtest menu (`PlaytestMenuPlugin`), the computer players
(`AiPlayersPlugin`) and the recorder (`RecordPlugin`) are always added: their systems run while their resource
(`Launch`, `AiPlayers`, `Recorder`) is there, so not on a menu, in the editor or in a replay's playback. A QA run
records only with `--record`, as before.

**Tests.** `crates/game/tests/front_end.rs`; Quit and the next game: `crates/game/tests/playtest_menu/quit.rs`.
