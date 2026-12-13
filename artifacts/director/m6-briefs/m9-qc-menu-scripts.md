# Task M9-Qc: five QA scripts through the menus, for the Director's screenshots (design changes 0569, 0570, 0574)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Never open a screenshot (don't Read a PNG): the Director judges the pictures; you check that each file exists and isn't empty.** **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered. Start no timers or sleeps of your own. Amend your commit after each script that runs.

## Your first command
Your worktree starts at origin/master. Bring in M9-Q (the screenshot step and scripts on the menus, its gate running) unless master has it by now, seed your build cache from an idle one, and build, in the background:
`(git log --format=%s -40 | grep -q '^M9-Q:' || git cherry-pick 46637596) && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa5391f3f4199db36/target target && cargo build --workspace -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## How a menu script works (M9-Qb's handoff; `docs/architecture/qa-mode.md`, `crates/game/src/qa/input_script.rs`)
- **Run:** `cargo run -- --menu --input-script <file> --offscreen` (screenshots need `--offscreen`, not `--headless`; without `--menu` the script starts a game). See `qa-mode.md` for `--exit-at-tick` and the window size (1280x720 by default: say what you use).
- **Steps:** `{"tick", "cursor": [x, y], "press", "tap", "release", "screenshot": "<path>"}`; a tap of `"MouseLeft"` clicks; on a menu, steps are at tick 0 and apply 3 frames apart in file order (the first after the layout settles); once a click starts a game or a replay, ticks count from 0 again; steps run in file order, the front one blocking.
- **A screenshot:** `"screenshot"` on the step whose result you want; taken once that step applied and the frames settled; the next step waits for it. Write the files under your worktree's `target/qa-menus/` (never committed).
- **Positions at 1280x720:** the main menu's buttons at x 640, y 279 / 333 / 387 / 441 (Custom Game, Map Editor, Load Replay, Exit; check with `MainMenuLayout::of(size).button(..)` in `front_end/main_menu*`); Custom Game: player 1's dropdown about (705,104), the first map row (468,230), Start (899,640); the replay list's rows from y 79 px, 7.5 % of the height apart; the viewer's progress bar: `PROGRESS_BAR` in `front_end/replay_viewer/progress.rs`; the editor's "Main Menu" button: last in its toolbar (`editor/ui/layout.rs` ~90); the leaving dialog's buttons and the new-map dialog: `editor/ui/dialog.rs`. Work out a position from the layout code, not by trial; if a click misses, read the layout again.
- **Replays for the list:** the list reads `replays/` relative to the working directory. Make two or three short replays with scripted games (`--game --record <path> --headless --exit-at-tick N`; see the CLI's usage) or use the tests' replay fixtures; **never commit replays**: say where they live and how the README's command finds them.

## Goal: five scripts in `qa/menus/`, each with its command in `qa/menus/README.md`
1. `main_menu.json`: the main menu (one shot).
2. `custom_game.json`: Custom Game with player 1's dropdown open (a shot), closed, the first map picked, Start: the game a few ticks in (a shot).
3. `replays.json`: the replay list with the replays in it (a shot); open one: the viewer's first frame, its top bar with "Fog off (F3)" and the speed buttons (a shot); a click far along the progress bar: the jump (a shot after the seek ends); a click near its start: the jump back (a shot); let it run to the end at the highest speed, or jump to the end: the end banner (a shot).
4. `editor.json`: Map Editor from the menu (a shot); one change (a tool's click on the map); Main Menu: the leaving dialog over the editor (a shot); Cancel; open the new-map dialog, then Main Menu: both dialogs, the leaving one on top (a shot); Discard: the main menu (a shot).
5. `quit.json`: a game started from Custom Game, the playtest menu opened (its key: see `docs/playtest/` or the playtest menu's code), Quit: the main menu again (a shot of the playtest menu, one of the main menu).
**Run each once** and see it exits by itself and writes every file it names (list them with their sizes). A script that can't reach its screen: fix the script; a screen bug: report it with its reproduction, don't fix the screen.

## Commit
One commit, `M9-Qc: QA scripts through the menus: the main menu, Custom Game, replays, the editor's leaving dialog, Quit`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Code** (only scripts and the README; a harness bug goes in your report), **the screens**, **the design**.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`; screenshots and replays never committed.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave cargo or game runs going when you report.

## Report
At most 8 lines: each script, whether it ran to its end, the files it wrote (sizes); where the replays come from; anything found (harness or screen). Then **Handoff**, at most 5 lines, for the Director: the exact commands (from a worktree), and what each shot should show.
