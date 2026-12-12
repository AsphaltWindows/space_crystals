# Task M9-C1: the Custom Game screen, and the main menu as the game's start (design changes 0569, 0575)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then the M9 plan, `/home/iv/dev/space_crystals/artifacts/director/m9-plan.md`: the adoption note and M9-C1. Don't read `ARCHITECTURE.md` whole (grep it) or other briefs. This is a client phase. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.**

## Your first command
Your worktree starts at origin/master (the setup roll, M9-S1, merged). Bring in M9-U1 (the menus' widgets, one commit; the Director is gating it: if the gate finds something, he tells you), seed your build cache from its worktree, then build, in the background:
`git cherry-pick 2193f718 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1e01f10482ed9ed4/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
- `core/game_flow.md > Custom Game` (Players, Player names, Map, Start positions, Starting and leaving) and `> Main menu`.
- The names (0575, `artifacts/designer/changes/0575-leaving-is-a-defeat-and-player-names.md`): **Player 1** and **Player 2 (computer "rush")**, the chosen profile in quotes.

## As built
- **The screens (M9-A1, A2):** `crates/game/src/front_end.rs` (`AppScreen`, its `CustomGame` state), `front_end/main_menu.rs` (its Custom Game button, greyed today), `front_end/launch.rs` (`Launch { scenario, player, ai: Vec<AiSlot>, recording, restarts }`, `start_game(world, Launch)`, `quit_to_menu`); `docs/architecture/front-end.md`.
- **The setup roll (M9-S1):** `GameSetup::skirmish(&map, &[FactionChoice], seed) -> Result<GameSetup, SetupProblem>` (`crates/sim/src/scenario/setup.rs`): Random factions and distinct random slots from the seed you give it (draw it from the clock here, in the client); on `Err`, show `SetupProblem`'s text; the scenario is `Scenario { map, setup }`; keep the setup in the `Launch` (Restart and the replay reuse it).
- **The widgets (M9-U1):** `front_end/widgets.rs` and its example screen `front_end/gallery.rs` (`--widgets`). U1's handoff: spawn widgets under the screen's full-surface root, as `gallery.rs` does, and give the screen `Modal`; place each with `WidgetBox::new(x_from_centre, y, w, h)` (percent of surface height); read `MessageReader<WidgetEvent>`, your system `.after(use_widgets)` if a click must act in the same frame (as `main_menu.rs`); a marker component of yours beside a widget to find it again; `ListRow::unavailable(text, reason)` for a greyed row; a dropdown's popup opens below its box, so leave room under it.
- **The computer's profiles:** `sc_ai::Profile::ALL`. **The maps:** `maps/` (and the map loader and its validation, which the `--map` flag uses: `crates/game/src/cli.rs`).

## Goal
1. **The Custom Game screen** (`front_end/custom_game.rs`, a map list module beside it if it grows): Player 1's row (its name, a faction dropdown: GDO, Colonists, Syndicate, Cults, Random); Player 2's row (its name with the chosen profile, a faction dropdown, a profile dropdown); the map list (every map in `maps/` with two or more start positions; a map that can't be played, as one that fails the loader's validation, greyed with its reason and not selectable); the selected map's name and description; **Start** (greyed until a map is picked; builds the setup with the roll, then the `Launch`, and calls `start_game`) and **Back** (to the main menu). The main menu's Custom Game button now opens it.
2. **The main menu is the game's start** (the M9 plan's adoption note, item 2): a launch with no flag that picks a game, the editor or a replay opens the main menu. Today's default game stays one flag away: a new `--game` starts it directly, and each flag that picks a game today (`--scenario`, `--map`, `--factions`, `--ai`, `--player`, and the other game flags in `menu_conflicts`' list) implies it. `--menu` stays accepted, with nothing left to do. Update every doc and script that starts a game with a bare `cargo run` (grep `docs/` and `scripts/`), and the CLI's help text.
3. **Leaving:** Quit in a game started here returns to the main menu (A2's), and Restart replays the same rolled setup.

## Tests
`crates/game/tests/front_end/` (beside A1's and U1's):
- Start with Random factions reaches `InGame` with each Random resolved, distinct slots, and the computer player using the chosen profile; Quit returns to the main menu, and a second Start from there works;
- Back returns to the main menu; Start is greyed with no map; an unplayable map is greyed, can't be picked, and shows its reason (a test map that fails validation);
- the rows show "Player 1" and "Player 2 (computer "rush")", the profile following the dropdown;
- the CLI: no flag gives the main menu; `--game` and `--map` give a game; `--menu` still parses.
- **One screenshot** of the screen with a map picked (`cargo run -- --screenshot ...` with the flags that open it, or a QA input script): look at it, and save it as `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/qa/m9-c1-custom-game.png` for the Director (never in the repo).
- **The docs:** `docs/architecture/front-end.md` (the screen, the start flags).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (if the playtest docs must change, re-bless them with `UPDATE_DOCS=1` and then revert `docs/playtest/placeholders.md`, which must not change). No golden may move. Not the seed sweep or `ai_games`.

## Running beside you
- **The M8 phases** (the Psion's mechanics: `crates/sim`; `crates/game/src/command_ui/`, `hud/`, `combat_effects/`, `kinds/colonists/`). Keep out of those; your only sim use is calling `GameSetup::skirmish`.

## Commit
One commit, `M9-C1: the Custom Game screen; the main menu as the game's start (0569, 0575)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The replays** (saving, the list, the viewer: M9-R phases) and the editor's entry (M9-E1).
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset --hard`, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit (the cherry-picked U1 stays as it is).
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the screen and its parts; the map list and what greys a map; the start flags; the tests and checks; the screenshot's path; anything left. Then **Handoff**, at most 5 lines, for M9-R1 (where the `Launch` is built: the names and profiles it holds) and M9-R2.
