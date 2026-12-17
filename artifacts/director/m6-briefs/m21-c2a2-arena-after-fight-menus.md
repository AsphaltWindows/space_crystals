# Task M21-C2a2: after an Arena fight: the build, the menus, the tests

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M21-C2a's work in progress (one commit, never compiled), seed your build cache from its worktree, and run its unit tests, in the background:
`git cherry-pick 19f8ba6c7 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aac3ab539f85db798/target target && cargo test --workspace --lib after:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, sections "The fight" (its last bullet, leaving mid-fight) and "After a fight" (its first four bullets; Save and Load are the next phase's). Yours: the results (`core/arena.md > After a fight`), Restart and Edit (`> After a fight`), and the in-game menu offering Restart, Edit and Quit during a fight (`> The fight`).

Already in master: the Arena's setup screen and Start (`crates/game/src/editor/arena/`: `start.rs` with `KeptArena { ground, start, fight }` and `KeptArena::launch`, kept across the game; `Launch::combat`, `AiPlayers::fight`, `AiPlayers::combat_slots()`); the Arena's rules in the sim (defeat when nothing is left, units inside structures counted, `crates/sim/src/economy/defeat.rs`).

## What the Director decided (technical; the map is from a survey of master before the Arena's client, line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`.
- **The game's end today**: the `Banner` (`G/hud/outcome.rs` about 43 to 90); `PlaytestMenu::GameEnd` with Restart and Quit (`G/playtest_menu.rs` about 49 to 77; `G/playtest_menu/panel.rs` about 38 to 80); `hud::results`, shown only for a side defeated before the end (`G/hud/results.rs` about 45; `game_time` about 124 to 127). The model for a result read off a sim: `ReplayResult::of` (`G/front_end/replay_viewer/result.rs` about 31 to 79). Restart: `playtest_menu::restart`.
- **An Arena fight is known by its launch** (`Launch::combat` not empty, or `KeptArena` present with the game started from it: your choice, said in the docs); every other game's menus and results stay as they are.
- **The results** at an Arena fight's end, in the end panel: the winner (or a draw), each side's survivors with their HP (units inside structures included: the sim's held units), and the time the fight took; a function that reads them off the sim (as `ReplayResult::of` does), unit-tested.
- **Restart**: the same fight from its start: the same `Launch` (scenario, side played, combat slots), so the combat AI plays again in the same mode.
- **Edit**: back to `AppScreen::ArenaSetup` with the kept setup in the Arena document (the ground, the start, the fight choices), as left; entering from the main menu still starts blank.
- **The in-game menu during an Arena fight** offers Restart, Edit and Quit too.
- **Not yours**: Save and Load (the next phase), dragging and turning placed objects, research and prices, the sim (besides making `defeat::counts` public for the results).

## What is done (M21-C2a's commit, never compiled: fix what the build finds, trace only what then fails)
- `crates/game/src/editor/arena/after.rs` (new): `FightResults::of(sim)`: the winner (`None` for a draw), the end tick, each side's survivors with HP and MaxHP, held units marked `inside`; `None` while the fight goes on; `lines()` the end panel's text; `edit_fight` sets the `EditKept` marker and calls `leave_to(ArenaSetup)`; 3 unit tests (a winner with survivors held in a Bunker, a draw, the lines). Its `survives` copies the sim's rule of what counts: **call the sim's own** (`crates/sim/src/economy/defeat.rs`' `counts`, made `pub` and re-exported if it isn't) in its place, so the two can't drift.
- `crates/game/src/front_end/launch.rs`: `Launch::is_fight()` (about 90: `combat` not empty is how an Arena fight is known); `leave_to(world, screen)` (about 191), which `quit_to_menu` calls.
- `crates/game/src/editor/arena.rs`: `enter_arena` (about 34) opens the `KeptArena` setup when `EditKept` is set, a blank one otherwise, and puts the kept fight choices back after `open_editing` resets them.
- The results' wording and grouping are the Director's to settle: plain, as written, unless they read badly in the panel.

## The menus, as M21-C2a planned them (`crates/game/src/playtest_menu.rs`, `crates/game/src/playtest_menu/panel.rs`)
- `MenuButton::Edit`, queued to `edit_fight`; `PlaytestMenu::buttons(self, fight: bool)`: Restart, Edit, Quit at an Arena fight's end; Resume, Restart, Edit, Quit on F10 during one; every other game's buttons as they are.
- `MenuLayout::of(menu, size)` kept as it is (five test call sites use it), and `of_content(menu, &MenuContent { fight, results }, size)` beside it; a `MenuPart::Results` text above the buttons, the end panel moved up when the lines are many.
- `use_menu` takes `Res<Launch>`; `show_menu` takes `Option<Res<Launch>>` and the sim. Restart needs no change: it reuses the fight's own `Launch`.

## Goals, in this order (amend your commit after each)
1. **The build** and the 3 unit tests green, `survives` replaced by the sim's rule; `cargo clippy --workspace --all-targets -- -D warnings` clean.
2. **The menus**, as planned above.
3. **The tests**, `crates/game/tests/arena/after.rs` (registered in `crates/game/tests/arena/main.rs`): an Arena fight played to its end shows the results; Restart from the end and from F10 starts the same fight again (the same start, the combat AI in the same mode); Edit from both returns to the setup as it was left; Quit returns to the main menu; a Custom Game's end menu and results unchanged (`T/game_end/`, `T/playtest_menu/` green).
4. **The docs**: `docs/architecture/map-editor.md`'s Arena part (after the fight); `docs/playtest/game-flow.md`'s Arena (the results, Restart, Edit; its list of what isn't there yet updated).
5. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, clippy, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-C2a: after an Arena fight: the results, Restart, Edit`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The Arena's types and rules** (the sim), **prices**, **the AI**: other phases'. **Any number** in the defs.
- **The map editor on a map**: unchanged; every editor test keeps its expectations.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the build: what needed fixing;
- the menus: what you built, anything done otherwise than planned and why;
- the tests; the docs;
- the checks, each green or not;
- any gap;
- what is left, as a map for the next agent.
