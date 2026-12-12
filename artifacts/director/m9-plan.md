# M9 plan (adopted 2026-12-12)

**The Director's adoption note.** The spike's plan below is adopted with these changes:
1. **Lanes:** as M8's note 1. First launch: **M9-A1**; then A2, with S1 and U1 slotted in where their files allow.
2. **The command line** (the spike's Q3; a technical matter, not a question): a launch with no mode flag opens the main menu; the flags keep starting a game, the editor or a replay directly (dev and QA tools); leaving any of them returns to the main menu; a QA run still exits at its tick.
3. **The replay's name** (Q5): the player's local date and time, as the design's example (`2026-12-12 14-30-05`), with no map in it; `_2` on a collision. The local time comes from a crate already in `Cargo.lock` if one fits (`chrono`, `time` or `jiff`), else `jiff`.
4. **The playback keys** (Q6): kept as dev keys, since QA scripts and the playtest guide use them; no new hotkeys (0570).
5. **Questions filed:** Q1 → **Q0248** (what the Map Editor opens with from the main menu), Q2 and Q4 → **Q0249** (the replay list: the result of a game left early, the players' names). Neither blocks before E1 and R1.
6. **R4b** (idle indexing) only if R4a's measurement says forward seeks are too slow; the Director decides then.
7. The spike's **Not checked** items go into the brief of the phase that touches them.

# M9 plan: game flow and menus (spike M9-P)

Master read: `be8be142`. Design: `core/game_flow.md`, `core/game_rules.md > Computer players / Playtest menu / End of Game`,
`core/map_editor.md` (intro, Map Creation, Skirmish Default restriction), changes 0569, 0570.
Stopped early at the Director's word; see **Not checked** at the end.

## 1. What exists (client today) and what is new

| `game_flow.md` part | Today | New |
|---|---|---|
| Main menu (Custom Game, Map Editor, Load Replay, Exit) | none: `main.rs` → `cli::into_config` → `build_app(AppConfig)` starts one fixed mode (game / `--editor` / `--replay`); plugins are added conditionally at build (`lib.rs::build_app`) | app states, the menu screen, launch with no mode flag opens it |
| Custom Game: faction dropdowns + Random, P2 profile dropdown | `--factions`, `--ai n:profile` (`cli/ai.rs`); `sc_ai::Profile::ALL` = standard, rush, passive; all four factions have a computer (`sc_ai::factions::with_ai`) | the screen; a dropdown widget (none exists; the editor uses rows of `bevy_ui_widgets::Button`s) |
| Map list (≥2 start positions; greyed with reason; name + description) | maps in `maps/` (`editor/files.rs::default_maps_dir`, at the repo root via `CARGO_MANIFEST_DIR`): `dev_skirmish.json`, `playtest.json`, both Skirmish Default, 2 slots. `MapDef` has `name`, `description`, `slots`. `MapDef::validate()` lists every problem (incl. `LayoutMissing` on Skirmish Default) with `Display` text | list from the folder, slot count ≥ 2, greyed when `validate()` is non-empty, first problem as the reason |
| Random start positions | `GameSetup::per_slot` puts player n in slot n; `PlayerSetup.slot` already lets any player take any slot; unused slots' pre-placed objects are left out (`Sim::try_new`) | the roll (sim helper, below) |
| Seed | every game uses `DEFAULT_SEED = 1` | a fresh seed per Custom Game (client side, from the clock) |
| In a game: playtest menu Restart/Quit/Resume | `playtest_menu.rs` + `restart.rs`: Restart is in-process (new `Sim`, `SimRes::replace` bumps `generation`, every view rebuilds by generation; camera, AI, recorder restarted). Quit writes `AppExit::Success` | Quit → main menu, through the same teardown |
| Replays always saved, date-time name | `replay/record.rs`: every non-QA game recorded to `replays/<UTC date>_<time>_<map>.json`, written at start, every 160 ticks, at game end, on app exit, and closed on Restart (new file per game). No result or profile metadata in the file | save on Quit-to-menu; local date-time name; a metadata block (result, players, profiles, length) |
| Load Replay list | none (`--replay <file>`) | screen: list newest first, date, map, players+factions, result |
| Replay viewer | `replay/playback.rs`: inputs fed per tick, checkpoints verified, command input off, pauses at end; placeholder keys K, `.`, `-`/`=` through `SPEEDS` (×0.5, 1, 2, 4, max); F2 player switch, F3 fog toggle allowed in playback; top bar "Replay x2, paused, Tick n / end" | viewer bar: vision mode (full / P1 / P2, full first), speed buttons + pause, clickable progress bar with seeking, hide toggle, leave → menu. **Seeking is new** |
| Vision modes | fog per `LocalPlayer` (`fog.rs`, `Sight`), `FogOfWar` off shows everything; `viewer_events` filters per viewer | map the three modes onto (`LocalPlayer`, `FogOfWar`); nothing new in fog |
| Map Editor from menu, back to menu, save prompt | `EditorPlugin` added only with `--editor`; resources inserted at build; `ClientMode` resource (Game/Editor/PlayTest) switched at runtime by the play-test; `EditorAction::Quit` + `PendingConfirmation` (ask twice) + `ConfirmClose` for the window | enter/leave at runtime, reset per entry, a "Save changes?" dialog (Save / Discard / Cancel) on leaving |
| Exit | window close | Exit button → `AppExit::Success` |

## 2. Architecture

**States.** One Bevy `States` enum (`bevy_state` is already in `default_app`; no `States` used today), in a new
`crates/game/src/front_end.rs`:
`AppScreen { MainMenu, CustomGame, ReplayList, InGame, ReplayViewer, Editor }`.
- MainMenu → CustomGame / Editor / ReplayList / Exit. CustomGame → Start → InGame, Back → MainMenu.
  ReplayList → pick → ReplayViewer, Back → MainMenu. InGame → Quit (playtest menu) → MainMenu; Restart stays InGame.
  ReplayViewer → Leave → MainMenu. Editor → Leave (after the save dialog) → MainMenu.
- Keep `ClientMode` as the "world mode" inside InGame/Editor (the editor's play-test still flips it); add
  `ClientMode::Replay` or derive it from `Playback` presence (Director's call, 6.3).
- **World-view systems** (sim stepping, rendering, fog, HUD, selection, command UI, QA tick logic) run only in
  InGame, ReplayViewer, Editor: gate the existing `ClientSystems` sets, `StepSim` in `FixedUpdate`, and the
  playtest menu's `PreUpdate` system with one `run_if(world_shown)`. Menu screens are UI-only, spawned with
  `DespawnOnExit(AppScreen::X)` (exists in `bevy_state 0.20.1`).
- **SimRes always exists**: keep a sim at all times (the last game's, or an `empty` scenario at boot), so that the
  dozens of systems taking `Res<SimRes>` never panic; world entities are hidden (camera off or render layers) while a
  menu shows. Cheaper and safer than making every resource optional.

**Tearing a game down and starting another.** Generalise `playtest_menu/restart.rs` into
`front_end/launch.rs::start_game(world, Launch)`: close the recorder, `SimRes::replace(Sim::new)`, local player,
pending/recorded inputs, `SimControl`, camera view/zoom/grab, minimap pointer, `AiPlayers` (insert or remove: today the
plugin is added only with `--ai`, so its systems must be always registered and run on an empty set), the recorder,
`LoadedScenario`, `PlaytestMenu::Closed`, `Modal(false)`, `Playback` removed. Restart = `start_game(same Launch)`.
Map changes are new vs Restart: map mesh rebuilds when `sim.map()` differs (`map_render.rs:323`); fog mesh and texture on
size change; the minimap terrain must be checked (not checked). Plugins that are added only conditionally today
(`PlaytestMenuPlugin`, `AiPlayersPlugin`, `PlaybackPlugin`, `RecordPlugin`, `EditorPlugin`, `DataPlugin`) become
always-added, with their per-game state as resources inserted/removed by the launch.

**Command line.** Flags stay and pick the **initial state**: no mode flag → MainMenu; `--scenario/--map/--factions/--ai`
or any QA flag → InGame (as today: tests, QA scripts, golden playback, `docs/playtest/`, `docs/tuning.md` unchanged);
`--editor` → Editor; `--replay` → ReplayViewer. Leaving any of them goes to MainMenu (a QA run still exits at its tick).
Decision needed: does a plain `cargo run` (no flags) open the menu? Recommend yes (that is the design's launch);
`--scenario dev_skirmish` gives today's quick start. `AppConfig` gains `start: AppScreen`; `AppConfig::new` (tests)
keeps InGame, so the client tests don't change.

**Replay file.** Keep `sc_sim::Replay` JSON (goldens, `--replay`, `--record` unchanged). Add an optional
`info` block written by the client: `{ started_at (local date-time), map name, players: [{name, faction, slot,
computer: Option<profile>}], result: Victory(player)/Draw/Unfinished, end_tick }`. Where: (a) a field
`#[serde(default)] info: Option<ReplayInfo>` on `sc_sim::Replay` (it has no `deny_unknown_fields`, old files load), or
(b) a client wrapper with `#[serde(flatten)]`. Recommend (a) with `ReplayInfo` holding plain strings/enums (profiles as
strings: the sim must not depend on `sc_ai`); smallest change, one file format. The list reads each file with a
struct that takes `info` + `scenario.map.name/description` + `setup` and `IgnoredAny` for `inputs`. Files without
`info` (goldens, older recordings) list with what the scenario gives and result "unknown".
- **Name and place**: `replays/` under the working directory as today; file `2026-12-12 14-30-05.json` (local time,
  `_2` on collision); the list shows the stem. `--record` keeps its names.
- **Saving on Quit**: Quit calls `Recorder::close` (as Restart does) before going to MainMenu; game end already writes
  it; app exit already writes it. Result: from `Sim::outcome`; a game left early is "Unfinished" (question Q2).

**Seeking.** Recommend in-memory snapshots: `Sim` is `Clone` (all state incl. rebuilt nav). The viewer keeps a
`Sim` clone every `SNAPSHOT_TICKS` (placeholder 640 = 40 s) as playback passes it. Backward jump: restore the latest
snapshot ≤ target, then step to the target. Forward jump past what has been played: step at max pace within a frame
budget (like `Pace::Max`'s 50 ms), showing "seeking", taking snapshots on the way. While seeking: no `SimEventMessage`s
(the effects of skipped ticks must not burst), `SimRes::replace` once at the end so views rebuild by generation, and the
checkpoint check's `Local<Option<Tick>>` reset. Cost: measured sim cost is ~0.3–0.9 ms/tick for hundreds of units in
release (`docs/architecture/object-model-holding.md`, `sim-scenarios-and-tests-systems.md`); a 30-min game is 28 800
ticks → re-simulating it all is ~10–25 s in release, several times that in the dev profile (our crates at
`opt-level = 1`). Snapshots bound a backward seek to `SNAPSHOT_TICKS` ticks (< 1 s). Forward seeks to unseen ticks
stay costly; phase M9-R4b adds **idle indexing**: a scout sim advanced a few ms per frame from open, filling snapshots
ahead. Stay on the main thread: the ruleset is a process-global (`ruleset.rs`: `static CURRENT`), selected at each
tick's start, so two sims stepping on two threads with different rules (a `--tuning` game's `SetRules`) would race.
Memory per snapshot not measured (risk; measure in M9-R4a and set the interval).

**Vision modes.** Full vision = `FogOfWar` off (selection and info see everything, as `--no-fog` does); Player n =
`LocalPlayer(n)` + fog on. Start in full vision (0570). Buttons set what F2/F3 set today; no fog code change. The
outcome banner (`hud::outcome`) is worded for a local player: the viewer needs a neutral "Player 1 (GDO) wins" form.

**Random factions and start positions.** Roll at Start in a new pure sim helper, e.g.
`GameSetup::skirmish(map, &[FactionChoice; 2], seed) -> GameSetup` (`crates/sim/src/scenario/setup.rs`), using
`sc_sim::Rng` from the setup's seed: resolve each Random to one of `Faction::ALL`, pick two distinct slots of the map.
The game seed comes from the client's clock (allowed in the client, never in the sim). The resolved setup goes into the
`Scenario` and so into `Launch` (Restart keeps it) and into the replay (which records the resolved factions and slots;
`info` may also note "Random" per player, optional). Player 1 human, Player 2 `AiSlot { player: 2, profile }`.

**Map list.** Every `*.json` in `maps/` that parses as a `MapDef` with ≥ 2 slots, sorted by name. Playable iff
`MapDef::validate()` is empty; else greyed with the first problem's text (+ "and n more"). Unparseable files: skip
(log). Built-in scenarios (`dev_structures`, `empty`) are not listed (`maps/dev_skirmish.json` exists). The selected
map shows name, description, size, slot count.

## 3. Phases

**M9-A1 App states and the main menu shell** (Opus). After: nothing (first).
- `AppScreen` state, `front_end.rs`, `StatesPlugin` in headless/test platform setups if missing.
- Gate world-view sets/`StepSim`/playtest menu on world screens; hide the world while a menu shows.
- Main menu screen (4 buttons; Map Editor and Load Replay disabled "later" until their phases), Exit.
- `AppConfig.start`; `cargo run` with no mode flag → MainMenu; all other flags unchanged; tests unchanged.
- Files: `lib.rs`, `main.rs`, `cli.rs`, `cli/usage.rs`, `platform.rs`, new `front_end.rs`, `front_end/main_menu.rs`,
  `sim_driver.rs` (gating), `playtest_menu.rs` (gating), `docs/architecture/client-architecture-camera-and-hud.md` or a
  new `docs/architecture/front-end.md`.

**M9-A2 Launch and teardown; Quit to menu** (Opus). After A1.
- `front_end/launch.rs::start_game(Launch)` from `restart.rs`; Restart uses it; Quit → close recorder → MainMenu.
- Always-registered `AiPlayersPlugin`, `PlaytestMenuPlugin`, `RecordPlugin` with per-game resources.
- Map change across games: map mesh, fog layer, minimap terrain, camera bounds rebuilt; a test that starts game A,
  quits, starts game B on another map and steps both.
- Files: `playtest_menu.rs`, `playtest_menu/restart.rs`, `ai_players.rs`, `replay/record.rs`, `lib.rs`,
  `hud/minimap*`, `fog.rs`/`fog/layer.rs` (if needed), `camera.rs` (bounds), `front_end/launch.rs`.

**M9-S1 Setup roll in the sim** (Sonnet). After: none (sim only; parallel to A1/A2, shares no files).
- `FactionChoice { Random, Faction(f) }`, `GameSetup::skirmish(map, choices, seed)`; tests: distinct slots, every slot
  reachable over seeds, Random resolves to all four, determinism.
- Files: `crates/sim/src/scenario/setup.rs` (+ tests), `crates/sim/src/lib.rs` re-export.

**M9-U1 UI kit: dropdown, list, menu button** (Sonnet). After A1.
- `crates/game/src/ui_kit/` (or `front_end/widgets.rs`): button, dropdown (on `bevy_ui_widgets` menu/popover, both in
  the enabled `bevy_ui_widgets` feature), selectable scroll list with greyed rows + reason; HUD colours.
- Hit-testing that works in headless tests (the playtest menu computes its own layout because headless tests have no
  UI picking; decide 6.1).

**M9-C1 Custom Game screen → game (thin slice end)** (Sonnet). After A2, S1, U1.
- Two player rows (faction dropdown with Random; P2 profile dropdown from `sc_ai::Profile::ALL`), map list (2.Map
  list), selected map's details, Start / Back; Start builds the `Launch` and calls `start_game`.
- QA screenshots of the screen; test: Start with Random reaches InGame with a valid setup; Quit returns.
- Files: `front_end/custom_game.rs`, `front_end/map_list.rs`, `front_end/main_menu.rs` (enable button).
- **First point the user sees the main menu: after A1 (a shell); the thin slice (menu → Custom Game → game → Quit →
  menu) after C1.**

**M9-R1 Replay saving and metadata** (Sonnet). After A2.
- `ReplayInfo` on `sc_sim::Replay` (optional, `serde(default)`), written by the recorder (result, players, profiles,
  local start time, end tick); local-time file names; save on Quit-to-menu (and Restart, as today).
- Files: `crates/sim/src/replay.rs`, `crates/game/src/replay.rs`, `replay/record.rs`, `ai_players.rs` (profile names).

**M9-R2 Replay list** (Sonnet). After R1, U1.
- Scan `replays/`, read info cheaply, newest first, rows (date, map, players+factions, result), pick → ReplayViewer,
  Back. Files: `front_end/replay_list.rs`, `front_end/main_menu.rs`.

**M9-R3 Replay viewer: enter/leave, vision, speed, bar** (Opus). After R2.
- Enter from the list (via `start_game`-like `start_playback`), full vision first, vision buttons, ½×/1×/2×/4× and
  pause (`Pace`, `SimControl`), progress bar (display only; click = seek comes in R4a), hide toggle, Leave → menu,
  neutral end-of-replay banner; commands stay off (existing).
- Files: `replay/playback.rs`, new `replay/viewer.rs` (+`viewer/bar.rs`), `fog.rs` (mode setter only),
  `selection.rs` (F2 path), `hud.rs` top bar, `hud/outcome*`.

**M9-R4a Seeking** (Opus). After R3.
- Snapshots every `SNAPSHOT_TICKS`, backward/forward seek within a frame budget, no event burst, views rebuilt,
  checkpoint check consistent after a seek; measure snapshot size and seek time on a 10-min soak replay; tests: seek
  to t gives the same `state_hash` as playing to t.
- Files: `replay/playback.rs`, new `replay/seek.rs`, `sim_driver.rs` (a step without events), `replay/viewer/bar.rs`.

**M9-R4b Idle indexing** (Opus, optional; only if R4a's forward seeks are too slow). After R4a. Files: `replay/seek.rs`.

**M9-E1 Editor from the menu and back** (Opus). After A2.
- `EditorPlugin` always added; its resources reset `OnEnter(Editor)` (new map or creation dialog: Q1), UI spawned on
  enter and despawned on exit; `ConfirmClose` only while in Editor.
- Leave button → if unsaved, dialog Save / Discard / Cancel (reuse `editor/ui/dialog.rs`) → MainMenu; play-test still
  works; `--editor` unchanged.
- Files: `editor.rs`, `editor/actions.rs`, `editor/ui.rs`, `editor/ui/dialog.rs`, `editor/playtest.rs`,
  `editor/state.rs`, `platform.rs`. Big: split if the brief's agent hits 140k (E1a lifecycle, E1b save dialog).

**M9-Q QA and playtest guide** (Sonnet). After C1, R3, E1 (can go in pieces after each).
- QA harness for screens without a running sim (6.4), screenshots of every screen, `docs/playtest/` section,
  `docs/architecture/qa-mode.md` rows, the usage text.

## 4. Order

- Chain 1 (client core): A1 → A2 → C1 → R1 → R2 → R3 → R4a (→ R4b) → Q.
- Chain 2: S1 (sim only) any time before C1. U1 after A1, beside A2 (no shared files: U1 only adds files).
- Chain 3: E1 after A2, beside R1/R2 (shares `platform.rs` with A1 only; `lib.rs` none after A2).
- R1 touches `crates/sim/src/replay.rs`: one-field change; check no M8 sim phase touches it (unlikely).
- **Shared with M8's client work**: M8 touches `kinds/`, `command_ui/interface/templates/`, `object_render*`,
  probably `hud/` panels (InfoPanel/SelectionPanel for the Psion). M9 touches `hud.rs` (top bar), `hud/outcome*` and
  `hud/minimap*` (R3, A2): run those phases when M8's HUD phase isn't running, or have M8 name its `hud/` files.
  `lib.rs` (A1, A2) collides only if M8 adds a plugin. No M9 phase touches `kinds/`, templates or `object_render`.

## 5. Question drafts

- **Q1 Map Editor entry**: what does the editor open with from the main menu? (a) the creation dialog for a new map
  (today's `--editor` without a file opens a new default map); (b) an empty new map with the files panel to open one;
  (c) the last map edited. Code: (a)/(b) reuse what exists; (c) needs a remembered path (a settings file: new).
- **Q2 Result of a game left before the end**: the replay list shows "the result"; for a Quit or a Restart there is
  none. Options: "Unfinished" (+ length); "Quit"/"Restarted"; nothing. Code: a `result` enum value either way.
- **Q3 Main menu vs the command line**: does a plain launch (no flags) open the menu (the design's launch) while flags
  keep starting a game, the editor or a replay directly? And after a flag-started game, does Quit go to the menu
  (design) even in a QA run? Recommend yes / QA runs exit at their tick as now.
- **Q4 Player names in Custom Game and the list**: Player 2 is a computer; show "Computer (Rush)"? Names aren't designed
  (`PlayerSetup.name` is "Player n"). Code: a string only.
- **Q5 Replay date/time**: the player's local time (needs a time-zone source: 6.5) or UTC? The example name has no map
  name (today's files have `_<map>`). Recommend local, no map in the name.
- **Q6 Existing viewer keys**: 0570 defers viewer hotkeys, but playback has placeholder keys (K, `.`, `-`, `=`, F2, F3)
  used by QA scripts and the playtest guide. Keep them as dev keys (recommended) or remove?
- **Q7 Can a replay of an unfinished game be watched past where it was left?** (No: it ends there; design says so for
  saving.) Not a question unless the Director sees one; listed for completeness.

## 6. Technical decisions (recommendations)

1. **Widgets**: Bevy UI + the already-enabled `bevy_ui_widgets` (button, menu/popover for the dropdown, scroll), no new
   crate. For headless tests, test through actions (as the editor does: each button carries an action queued on
   `Activate`; tests queue the action) rather than layout hit-testing; QA clicks go through `ui_picking` offscreen.
2. **SimRes always present**; world views gated by state, not optional resources (2).
3. **Replay mode**: add `ClientMode::Replay` or keep `Playback` resource as the marker — recommend keep the marker
   (existing code reads it) and only add `AppScreen::ReplayViewer`.
4. **QA in menus**: menus have no ticking sim, and QA schedules by tick. Recommend: an `--input-script` step may carry
   `"screenshot": path`, taken after the step applied and the frame settled; menu steps at tick 0 already run one per
   frame in order. Plus `--screen <main|custom|replays>` for direct screenshots. Needs a check of `qa/input_script.rs`.
5. **Local time**: std has no time zone. Options: `jiff` or `time` (new dependency, Director's approval) or UTC with a
   "UTC" label. Recommend `jiff` (small, maintained) if Q5 says local.
6. **Game seed**: client clock nanos → `u64` (no `rand` crate).
7. **Snapshot interval**: a named const, set from M9-R4a's measurement (memory per `Sim` clone × game length).
8. **Replay info**: optional field on `sc_sim::Replay` (2); the client fills it; goldens untouched (no `info`), and
   `state_hash` doesn't cover it.

## Not checked

- `hud/minimap*` and camera bounds on a map change across games; `hud/outcome*` wording code.
- `platform.rs` headless plugin set (whether `StatesPlugin` is present); `input` contexts for menu screens (`Modal`).
- `replay/record.rs` details (`RecordingNames`, `close`), `qa/input_script.rs` internals.
- `docs/playtest/`, `docs/tuning.md` flag uses; `crates/game/tests/` that build apps with flags.
- `editor/ui.rs` spawn timing (Startup vs state) and `editor/ui/dialog.rs` reuse; editor's `ClientMode` handling.
- `Sim` clone size; dev-profile sim speed for a long replay.
- M8's exact client file list.
