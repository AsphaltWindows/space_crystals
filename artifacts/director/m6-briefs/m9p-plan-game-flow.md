# Spike M9-P: plan M9, the game flow and menus

**You plan; you don't build.** Read the design and the code, and write one plan file. Don't run cargo, don't edit anything in the repo, and don't commit. The Director watches your context: when told to wrap up, write the plan with what you have and mark what you didn't get to. Start no timers or sleeps.

The repo is `/home/iv/dev/space_crystals` (master). Read it in place, with absolute paths, `grep -n`, then `sed -n 'A,Bp'` for the lines you need. Never read a whole large file, a log, or the Director's plan files (`artifacts/director/*.md`) whole. Never `cd` into another directory.

## Why
The Designer published the game's front end (change entries 0569, 0570; `core/game_flow.md`): a **main menu** (Custom Game, Map Editor, Load Replay, Exit), a **Custom Game** screen (1v1 against the computer: faction dropdowns with Random, a computer profile dropdown, a map list, random start positions), **every game saved as a replay**, a **replay list** and a **replay viewer** (three vision modes, speeds and pause, a clickable progress bar that rewinds and fast-forwards, a toggle to hide it), and **everything returns to the main menu**. Today the client (`crates/game`, Bevy 0.20) starts straight into a game from the command line (`--factions`, `--map`, `--ai`), opens the map editor with `--editor` and plays a replay back with `--replay <file>`; the playtest menu (F10: Restart, Quit, Resume) quits the game.

## How M9 will be built (the user's process; plan for it)
- **Client phases** in `crates/game`; the sim (`crates/sim`, deterministic, no Bevy) changes only where it must provide something (a random start position's roll, a replay's metadata, a snapshot to seek from).
- **Phases are small:** one fresh agent each, paced by its context (it hands off at about 140k). The architecture (app states, teardown, the replay viewer's seeking) runs on Opus; screens and small UI on Sonnet. Split anything bigger.
- **A thin slice first:** the main menu at launch, with Custom Game reaching a game and the playtest menu's Quit coming back, before the replays.
- **One phase at a time per dependency chain;** two at once only when they share no files. **M8** (the Psion: sim mechanics, plus its panel, kinds and drawing in the client) runs beside M9, so name the client files each M9 phase touches.
- **The command line stays:** the tests, the QA scripts, the golden playback and the playtest guide start games and replays from it (`crates/game/src/qa*`, `docs/playtest/`, `docs/tuning.md`). Plan how flags and the menu live together.
- **Deferred by the design** (0570): no viewer hotkeys, no deleting or renaming replays, no setup but 1v1 against the computer.
- **The computer players** (`crates/ai`, `crates/game/src/ai_players.rs`): list their profiles for the dropdown; change none of their play.
- **QA:** screenshots of each screen through the client's QA harness (`crates/game/src/qa*`), and a playtest guide section.

## Read
1. **The design** (`/home/iv/dev/space_crystals/artifacts/designer/design/`): `core/game_flow.md` (whole); in `core/game_rules.md`, the sections Computer players, Playtest menu and End of Game; in `core/map_editor.md`, the intro, Map Creation (a map's metadata) and Skirmish Default restriction; grep `core/map.md` for start positions, `core/vision.md` for what a player's view is, `core/camera.md` as needed.
2. **The change entries** 0569, 0570 in `/home/iv/dev/space_crystals/artifacts/designer/changes/`.
3. **The code.** Start from `/home/iv/dev/space_crystals/ARCHITECTURE.md` (the core sections) and grep `docs/architecture/*.md` and `docs/*.md` before opening code. Find:
   - **startup:** `crates/game/src/main.rs`, `lib.rs`, `cli.rs` and `cli/`: how a game, the editor and a replay are started; any Bevy `States` today; what a game spawns (the sim driver `sim_driver.rs`, the AI players, the HUD, fog) and whether it can be torn down and started again in one run (the playtest menu's Restart does something like it: how?);
   - **the playtest menu:** `crates/game/src/playtest_menu*` (Restart, Quit, Resume; the end of a game's Victory/Defeat);
   - **replays:** `crates/game/src/replay*` and the sim's side (what a replay records: the setup, the seed, the commands per tick; its format and version; the golden replays in the tests), where one could be written always, including on Quit and Restart; the sim's save and load at a tick (`docs/movement.md` mentions "save at tick k, load, continue") for seeking; the cost of re-simulating to a point at 4×;
   - **vision in a replay:** how the client computes and draws one player's fog (`fog*`, `shroud_view*`) and whether it can show full vision or either player's view at will;
   - **maps:** `maps/`, how a map's start positions, name and description are stored, how a game assigns start positions today, and what makes a map unplayable (the Skirmish Default restriction); where the sim takes the players' factions and start positions;
   - **the editor:** `crates/game/src/editor*`, how it is entered and left, whether it knows of unsaved changes;
   - **UI:** what the client's existing menus are built with (Bevy UI nodes, text, buttons); whether a dropdown exists; files and folders the game writes today (a place for replays).

## What to write
One file, `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m9-plan.md`, at most about 250 lines:
1. **What exists:** for each part of `game_flow.md`, what the client has today and what is new.
2. **Architecture:** the app states (main menu, Custom Game, in a game, the editor, the replay list, the replay viewer) and how each is entered and left; tearing a game down and starting another in the same run; the command line's place; the replay file (its format, the metadata the list shows, the date-and-time name, where it is saved, saving on Quit and Restart); seeking (snapshots every N ticks, or re-simulating from the start; the cost on a long game); the vision modes; where Random factions and start positions are rolled, how Restart keeps them and how the replay records them; the map list (which maps qualify, greyed with a reason).
3. **Phases:** each with an id (`M9-…`), a title, the model, what it does in 3 to 6 bullets, the files it touches, and what it comes after.
4. **Order:** the chains, the first point the user sees the main menu, and which phases share files with M8's client work (panels, kinds, object drawing).
5. **Question drafts:** gaps, contradictions or ambiguities in the design that block or bend a phase, each with the options you see and what each means for the code. Purely technical choices are not questions: put them in 6.
6. **Technical decisions** for the Director, with your recommendation (e.g. widgets: built on Bevy UI or a crate; no new dependency without saying why).

Say at the top the master commit you read (`git -C /home/iv/dev/space_crystals log -1 --format=%h`).

## Report
At most 10 lines: the plan's path, the phases by kind, the first point the user sees the main menu, the questions drafted, and the riskiest part.
