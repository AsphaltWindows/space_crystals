# Task M9-Qe2: finish M9-Qe (the QA harness's gaps): the editor's script, the README, quit.json, every menu script run, the end checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then M9-Qe's brief, for its goals, map and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m9-qe-harness-gaps.md` (skip its "Your first command"). Don't read `ARCHITECTURE.md`, the plans or other briefs. **M9-Qe spent 152k of context: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); don't read the whole diff. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Amend after each step that works.** You may look at a screenshot you take (Read a PNG) only where a step below says so.

## Your first command
Your worktree starts at origin/master. Bring in M9-Qe's work in progress (one commit, `44e8f7fb`), seed your build cache from its worktree (idle; built with that commit), and build, in the background:
`git cherry-pick 44e8f7fb && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a8cbe6ff912764bb0/target target && cargo build --workspace -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What M9-Qe did (its report; compiles; **no end check run**)
- **Done and tested**: scripted mouse input reaches Bevy's picking (`qa/input_script.rs`' `send_pointer_input`; `PointerInputSettings` in `QaPlugin::build`; `input/pointer.rs`), test `scripted_mouse_input_reaches_picking`; screenshot folders created at launch (`cli.rs`), test `cli::tests::screenshot_folders_are_created`; a script's end without `--exit-at-tick` (`QaConfig::exit_after_script`, `exit_when_done` in `qa.rs`), test `front_end::menu_script::a_script_that_ends_on_the_main_menu_after_a_quit_exits`; `docs/architecture/qa-mode.md` updated.
- **`qa/menus/editor.json`** (written, run once, 11 shots): the leave dialog opens on the scripted Main Menu click, Cancel closes it (the Director saw both). **Two faults, both the script's**:
  1. **The last Discard didn't take**: in `editor_discarded.png` the leave dialog is still up and the status line says to save, discard or cancel first. The Discard click (571,384) is on the button, but the Main Menu step just before it has no screenshot, so the click came 3 frames after the dialog appeared, before it was laid out for picking (the first dialog, whose Main Menu step had a shot, took its Cancel). Fix: give that Main Menu step a shot (`editor_leave_dialog_again`), or otherwise let the dialog settle, so Discard reaches the main menu.
  2. **Main Menu over the new-map dialog** can't be clicked: the dialog's backdrop takes the click (`editor_new_map_main_menu.png` is byte-identical to `editor_new_map_dialog.png`). A modal dialog taking clicks is not against the design (`core/game_flow.md`, the Map Editor item: leaving asks to save first; nothing about stacking dialogs): **drop that step** and its shot; close the new-map dialog with Escape as M9-Qc's script did.
- **Not done**: `qa/menus/README.md`; `quit.json` without its final Exit step; running the other four scripts; every end check.

## Goal, in this order
1. **`editor.json`** fixed as above; run it; check by its sizes and by **reading `editor_discarded.png` once**: it must show the main menu (four buttons on black). Amend.
2. **`quit.json`** without its Exit step (the script's end now exits the run); run it: it exits by itself. Amend.
3. **Every script in `qa/menus/`** run once (`mkdir -p` no longer needed: say so): each exits by itself, exit code 0; list each file it writes with its size. Replays for `replays.json`: as its README says (`--game --record replays/qa_N.json --headless --exit-at-tick 400`, three of them, never committed).
4. **`qa/menus/README.md`**: the commands, the new shot list of `editor.json`, no `mkdir`, the Exit and "not reachable" notes removed. Amend.
5. **The end checks, once each**: `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (re-bless with `UPDATE_DOCS=1` if they must change; revert `docs/playtest/placeholders.md`, which must not change). Fix what fails.

## Running beside you
- **M8-ST2** (the sim's stasis: `crates/sim/`). Keep out of it.

## Commit
Amend M9-Qe's commit as you go; at the end its subject is `M9-Qe: scripted clicks reach Bevy's picking; screenshot folders; a script ends after its last step; the editor's menu script completed (0569, 0574)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The editor's and the menus' behaviour**, **the sim**, **the AI**, **the harness's design** beyond a fix a check needs.
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`; screenshots and replays never committed.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only M9-Qe's commit, which is yours to finish.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave cargo or game runs going when you report.

## Report
At most 8 lines: each script run (exit code, files, sizes); what you changed in the scripts and README; the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for the Director's shots: the exact commands (from a worktree) and what each new editor shot should show.
