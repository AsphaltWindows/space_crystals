# Task M21-C2a3: after an Arena fight: the tests, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take the phase's work in progress (one commit: the results, Edit, the menus, built and clippy clean; its client tests written, never compiled), seed your build cache from M21-C2a2's worktree, format, and run those tests, in the background:
`git cherry-pick 2682b72db && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ae068dccfa8130f04/target target && cargo fmt --all && cargo test --workspace --test game arena::after:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`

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

## What is done (the phase's commit)
- `crates/game/src/editor/arena/after.rs`: `FightResults::of(sim)` (the winner or a draw, the end tick, each side's survivors with HP, held units marked), counting by the sim's own `sc_sim::economy::defeat::counts`; `lines()`; `edit_fight` (`EditKept`, `leave_to(ArenaSetup)`); 3 unit tests, green.
- `crates/game/src/front_end/launch.rs`: `Launch::is_fight()` (an Arena fight is a launch with combat slots); `leave_to`. `crates/game/src/editor/arena.rs`: `enter_arena` opens the kept setup after Edit.
- The menus (`crates/game/src/playtest_menu.rs`, `playtest_menu/panel.rs`): `MenuButton::Edit`; `PlaytestMenu::buttons(self, fight)`; `MenuContent::of(menu, Option<&Launch>, &Sim)`; `use_menu` queues `edit_fight`; `show_menu` reads the launch and the sim through a private `MenuGame` param; `MenuLayout::of_content` beside `of`, a `results` rect, `MenuPart::Results`, the `ResultsText` marker; the panel widens to the longest results line and moves up only when the lines need it; a non-fight layout as before.
- **Written, never compiled**: `crates/game/tests/arena/after.rs`, registered in `tests/arena/main.rs`: (1) the end, the results, Restart, F10, Quit; (2) the end, Edit, leaving, a blank setup from the menu; (3) F10, Restart and Edit, side 2 played on Hold. Its guesses, unproven: `fighter()` (the first placeable unit with an attack) and units on tiles (30, 32) and (32, 32) make a fight that ends within `FIGHT_FRAMES` (20,000), a tick a frame (if it is too slow, place them closer); Edit needs the click and one `app.update()` to reach the setup screen.

## Goals, in this order (amend your commit after each)
1. **The tests** green: `cargo test --workspace --test game arena::after::`, then `game_end::` and `playtest_menu::` (a Custom Game's end menu and results unchanged). A test that fails because the code is wrong: trace it; a fix of a few lines is yours, said in your report; anything larger, report it with a map.
2. **The docs**: `docs/architecture/map-editor.md`'s Arena bullet (about 38 to 67; its `KeptArena` line, about 67, says Edit is to come): after the fight (the results and what counts, Restart, Edit, `Launch::is_fight`); `docs/playtest/game-flow.md`'s Arena part (the results, Restart, Edit, from the end and from F10; its list of what isn't there yet updated). Markdown lines at most 120 characters, a code span never split across lines.
3. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves); the subject without `WIP `.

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
At most 10 lines:
- the tests, and anything in the code they found wrong;
- the docs;
- the checks, each green or not;
- any gap.
