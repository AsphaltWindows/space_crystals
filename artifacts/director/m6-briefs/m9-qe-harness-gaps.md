# Task M9-Qe: the QA harness's gaps found on the menus: scripted clicks reach Bevy's picking (the editor's buttons), screenshot folders, a script's end after a Quit; the editor's menu script completed (design changes 0569, 0574)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. **Keep your context tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** You may look at screenshots you take (Read a PNG), sparingly: one at a time, only when a question needs one.

## Your first command
Your worktree starts at origin/master (M9-Qd merged: the editor draws again; M9-Qc's scripts in `qa/menus/`). Seed your build cache from an idle one and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0f4de223008acb2d/target target && cargo build --workspace -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What M9-Qc found (scripts in `qa/menus/`, their commands in `qa/menus/README.md`)
1. **Scripted clicks don't reach the editor's buttons**: the editor's toolbar ("Main Menu" and the rest) and its dialogs' buttons are `bevy::ui_widgets::Button`s reacting to `Activate` (`crates/game/src/editor/ui.rs` ~129, `queue_button_action`), which Bevy's picking raises from pointer events; the script's cursor and clicks go to `InjectedInput` (`crates/game/src/input.rs` ~132: a `ButtonInput<MouseButton>` and a cursor, read by the game's `ActionState`), which picking never sees. The menus' own widgets work because they hit-test themselves (`front_end/widgets.rs`, `use_widgets`).
2. **Screenshot folders aren't created**: a shot under a folder that doesn't exist fails.
3. **A script whose last steps come after a game's Quit never exits**: the run ends at the script's largest step tick, and after a Quit the sim is back at tick 0 (`crates/game/src/qa.rs`: `exit_at_tick` ~55/125, the next tick the sim waits at ~170; `qa/input_script.rs`, `apply_input_script` ~160). `qa/menus/quit.json` works round it by clicking Exit.
4. **`--exit-at-tick 0` with `--menu` exits as soon as a game starts** (the first game's tick 0).

## Goal
1. **Scripted pointer input reaches Bevy's picking**: when a script moves the cursor, presses or releases a mouse button, the pointer input Bevy's picking reads goes out too (for the mouse pointer, on the primary window's render target: e.g. `PointerInput` messages, or the window's cursor and mouse-button messages, whichever drives picking with the least code), so a `bevy::ui_widgets::Button` raises `Activate` on a scripted click exactly as on a real one. Only in a run with an input script; real input unchanged; the menus' widgets still work (no double clicks).
2. **A screenshot's parent folders are created** before it is written.
3. **A script's end**: without `--exit-at-tick`, the run exits once the script's last step has applied and its screenshot (if any) is written, wherever the app is (a menu, a game at any tick, the main menu after a Quit). With `--exit-at-tick`, as built; document in `docs/architecture/qa-mode.md` that with `--menu` it counts the first game's ticks (so 0 exits at that game's start).
4. **`qa/menus/editor.json` completed** (M9-Qc stopped before the leaving dialog): Map Editor from the main menu (a shot); one change (a tool's click on the map); Main Menu: the leaving dialog over the editor (a shot); Cancel; open the new-map dialog, then Main Menu: both dialogs, the leaving one on top (a shot); Discard: the main menu (a shot). Work positions out from the layout code (`editor/ui/layout.rs`, the toolbar; `editor/ui/dialog.rs`), not by trial. And `qa/menus/quit.json` without its Exit workaround if goal 3 makes it unneeded. Run every script in `qa/menus/` once: each exits by itself and writes every file it names (list them with sizes).
5. **Tests**: goal 1 (a scripted click on an editor toolbar button queues its action; if the test app can't run picking headless, say so and let the QA run prove it), goal 2, goal 3 (a script that ends on the main menu after a Quit exits). Docs: `qa-mode.md`, `qa/menus/README.md`.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (re-bless with `UPDATE_DOCS=1` if they must change; revert `docs/playtest/placeholders.md`, which must not change).

## Running beside you
- **M8-ST2** (the sim's stasis: `crates/sim/`). Keep out of it.
- **M8-SQ2b**, being gated (the client's command panel: `crates/game/src/command_ui/`, `crates/game/src/interface/`). Keep out of those.

## Commit
One commit, `M9-Qe: scripted clicks reach Bevy's picking; screenshot folders; a script ends after its last step; the editor's menu script completed (0569, 0574)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The editor's and the menus' behaviour** (a screen bug goes in your report with its reproduction), **the sim**, **the AI**.
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`; screenshots and replays never committed.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave cargo or game runs going when you report.

## Report
At most 8 lines: how scripted input reaches picking; the folders; the script's end; each script run (files, sizes); the tests and checks; anything found. Then **Handoff**, at most 5 lines, for the Director's shots: the exact commands (from a worktree) and what each new editor shot should show.
