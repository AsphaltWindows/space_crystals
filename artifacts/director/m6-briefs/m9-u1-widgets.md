# Task M9-U1: the menus' widgets: button, dropdown, selectable list (for the Custom Game screen and the replay screens; 0569)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then the M9 plan, `/home/iv/dev/space_crystals/artifacts/director/m9-plan.md`: section 3's U1, C1, R2 and R3, and section 6, item 1. Then `docs/architecture/front-end.md`. Don't read `ARCHITECTURE.md` whole (grep it) or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A5 | head -40`). Start no timers or sleeps of your own. Compile after each widget.

## Your first command
Seed your build cache from M9-A2's finisher, then build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa078761067cb2a1e/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## Why
The next screens (`core/game_flow.md`) need a few widgets the client lacks: the Custom Game screen (M9-C1) has dropdowns (each player's faction: GDO, Colonists, Syndicate, Cults or Random; the computer's profile), a list of maps to pick from (a map that can't be played is listed greyed with its reason) and buttons (Start, Back); the replay list (M9-R2) is a list of rows to pick from, newest first, possibly longer than the screen; the replay viewer (M9-R3) has a bar of buttons. Build them once, here, so those phases only lay out screens.

## As built (your models)
- **The main menu** (M9-A1, `crates/game/src/front_end/main_menu.rs`): its buttons, the playtest menu's colours, an opaque root at the top `GlobalZIndex`, `DespawnOnExit`, and clicks hit-tested through `MainMenuLayout` with `modal_pressed(Select)`, so headless tests can click it.
- **The editor's UI** (`crates/game/src/editor/ui*`): rows of `bevy_ui_widgets::Button`s, each carrying an action queued on `Activate`, which tests queue directly.
- **The playtest menu** (`crates/game/src/playtest_menu*`): its own layout, since headless tests have no UI picking.
- `bevy_ui_widgets` is enabled (button, menu and popover, scroll); add no new crate.

## Goal
1. **One way to make a menu widget** that works with the mouse in a real window and can be clicked in a headless test, picked from the models above (say which and why). The main menu moves onto it, so there is one way.
2. **A button:** enabled or greyed; a click on an enabled one runs its action.
3. **A dropdown:** shows its current choice; a click opens its options over what is below it; a click on one picks it and closes the list; a click elsewhere closes it unchanged. Its value is readable and settable by the screen that owns it.
4. **A selectable list:** rows of text, one selected and shown so; a greyed row can't be selected and shows its reason; a list longer than its box scrolls (the mouse wheel).
5. **The look:** the HUD's and the playtest menu's colours and font; nothing the design doesn't name.
6. **A test-only screen** for QA: e.g. a flag or a QA option that shows one of each widget, so the Director can screenshot them (`--screenshot` already works on the main menu at tick 0).

## Tests
Client tests (`crates/game/tests/front_end*` or beside the widgets): clicking an enabled button runs its action and a greyed one doesn't; a dropdown opens, picks, and closes on a click elsewhere with its value unchanged; a list selects a row, refuses a greyed one and scrolls; the main menu's tests still pass. **The docs:** `docs/architecture/front-end.md` (the widgets, how a screen uses them).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations` (cite, don't quote); `cargo test -p space_crystals --test game playtest_docs`. No golden may move. Not the seed sweep or `ai_games`.

## Running beside you
- **The M8 phases** (the Psion's mechanics in `crates/sim`; the client's `command_ui/interface/conditions/probes.rs`). Keep out of `crates/sim` and `crates/game/src/command_ui/`.

## Commit
One commit, `M9-U1: the menus' widgets: button, dropdown, selectable list (0569)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Screens:** build no Custom Game, replay list or viewer screen (M9-C1, R2, R3).
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset --hard`, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the way widgets are made and clicked; each widget; the main menu's move; the QA screen and how to show it; the tests and checks; anything left. Then **Handoff**, at most 6 lines, for M9-C1 and M9-R2.
