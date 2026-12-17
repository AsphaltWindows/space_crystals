# Task M21-C1a3: the Arena's setup: placing and removing objects

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take the slice's work in progress (one commit: the menu entry and the setup screen, built, its tests green), seed your build cache from M21-C1a2b's worktree, and run the Arena's client tests, in the background:
`git cherry-pick bf78d2834 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a2df3315221f9cf19/target target && cargo test --workspace --test game arena:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, sections "Setup" (not its "Running cost totals") and "The fight" (its first four bullets). Yours: two sides, each with a faction (`core/arena.md > Setup`); placing each side's units and defensive structures by hand, and removing them (`> Setup`); the player chooses the side played, the combat AI plays the other in the mode chosen (`> The fight`); nothing moves until the player starts the fight (`> The fight`).

Already in master: the editor's Arena document (`EditorDoc::arena_setup`, `DocKind`, `arena()`, `edit_arena`), `AppScreen::ArenaSetup` reachable only from tests, entered by `enter_arena` (`G/editor/arena.rs`) with the editor's terrain tools, undo and a paused preview that shows the Arena part's objects; map-only actions refused there (`EditorAction::map_only`); `Scenario::arena`, its validation (`ArenaProblem`, `ScenarioProblem::arena_object`), `scenario::arena::placeable(kind)`; the combat AI (`sc_ai::{CombatAi, CombatMode}`, `CombatSlot`, `AiPlayers::fight`).

## What the Director decided (technical; from a survey of master before C0, line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `S/` is `crates/sim/src/`, `T/` is `crates/game/tests/`.
- **The menu**: `MainMenuButton::Arena` second (`G/front_end/main_menu.rs` about 28 to 51); `use_main_menu` (about 167 to 186) sets `AppScreen::ArenaSetup`. Five buttons re-centre to y 252, 306, 360, 414, 468 at 1280x720: update the QA scripts `qa/menus/main_menu.json`, `custom_game.json` and `quit.json` (their line 2: 279 to 252), `editor.json` (333 to 360), `replays.json` (387 to 414); "four" in `main_menu.rs` about 3, `T/front_end.rs` about 1 and 58, `docs/playtest/game-flow.md` about 13. The tests click through `MainMenuLayout`.
- **The screen** (new modules under `G/editor/arena/`): a toolbar of Select, Paint, Height, Fill, Place, Undo, Redo, Start and Main Menu; the left panel's Terrain and Height sections factored out of `G/editor/ui/layout.rs`' `spawn_palette` (about 174 to 200) so both screens build them, sharing `spawn_side_panel` (about 104) and `spawn_status_line` (about 300); a right panel with, per side, its faction, and for the fight, the side played and the AI's mode. The faction is an undoable document edit; changing it clears that side's objects and research in the same step (a design question is open on this: as built until answered). The side played and the AI's mode live in a resource outside the document (as `PlayTestSetup` does), side 1 and attack-move until chosen. The buttons are the editor's (`ui::button`, `G/editor/ui.rs` about 348, with `UiAction` and the `Activate` observer, about 91 and 129; the menus' widgets take no clicks on a world screen), queue new `EditorAction` variants (serde, so scripts can use them), and light through `UiState::is_lit` (about 159 to 187). Open to the Arena's screen what it needs of `EditorUiPlugin` (`style_buttons`, `show_by_mode`, `rebuild_presets`, `rebuild_preset_editor`, `update_status_line`, `show_overlays`); F1's help and the status line say the Arena's words, not the map's (`G/editor/ui/texts.rs` about 61 and 110 to 174).
- **Placing**: `EditorTools` (`G/editor/tools.rs` about 114) gains `side: PlayerId`; on an Arena document `SetKind` offers the kinds that are `placeable` (`S/scenario/arena.rs` about 145) and of the side's faction, and Place is open; `places_structure` (about 183) is true for units there, and `report_placing` (`G/editor/input.rs` about 92 to 96) reports units too. A click places: a candidate `ArenaStart` with the object added (at the snapped point, `snap_spawn`, `clamp_to_map`), validated by `Scenario::arena(..).validate()`; the problems whose `arena_object()` (`S/scenario/problems.rs` about 130) is the new object refuse it with "Can't place the X there: {problem}" (`ArenaProblem`'s Display, about 162 to 176) in the status line; otherwise `edit_arena` adds it, one undo step. `Selection` (`G/editor/state.rs` about 15) gains `ArenaObject { side, index }`; a click with Select picks the object under the pointer (a hit test as `spawn_at_point`, `G/editor/objects.rs` about 104, with `spawn_rect` and `footprint_tiles`); Delete removes it (`delete_selected`), one undo step.
- **Start**: enabled while the setup validates with no problem; as `build_launch` (`G/front_end/custom_game.rs` about 294 to 325) does: a `Launch` (`G/front_end/launch.rs` about 69 to 80) with `Scenario::arena(ground, start)`, the side played as the local player, `MenuRecordings`, and a combat AI for the other side in the chosen mode: `Launch`, `start_game` (about 125), its info (about 96 to 114) and `leave_game` (about 188) assume `ai: Vec<AiSlot>`; thread the combat slots through (`start_game` builds `AiPlayers::fight` for them). The Start action sets a request flag (as `PlayTestRequest` does) and an exclusive system calls `start_game`. The trap: `OnExit(AppScreen::ArenaSetup)` runs after `start_game` has put the fight's sim in place, so `close_editing` must leave that sim alone when a `Launch` exists; keep the setup (document and fight choices) in a resource that leaving the game doesn't clear, for the next phase's Edit.
- **Not yours**: dragging and turning objects, ghosts with verdicts, outlines of the selected object and of problems, a problems panel (the next batch); the results, Restart, Edit, Save and Load (C2); prices, research, energy, occupants, augmentations (C3); the map editor's behaviour on a map (its tests stay as they are).

## This batch: placing only
The first slice is cut in batches: the menu and the screen are done; **this one places and removes objects**; Start is the next batch's (leave `StartFight` as it is). Dragging, turning, ghosts with verdicts, outlines and a problems panel are a later slice's.

## What is done (the slice's commit, built, `cargo test --workspace --test game` green)
- The menu entry (`MainMenuButton::Arena`), the setup screen (`crates/game/src/editor/arena/layout.rs`: the toolbar with Place and Start shown but refused, the terrain panel, each side's faction buttons and a counts line, the Fight section), `ArenaFight` (`arena/fight.rs`), the faction edit (`arena.rs`' `set_side_faction`, marked `Placeholder (Q0304)`), the actions (`SetSideFaction`, `SetPlayedSide`, `SetCombatMode`, `StartFight` doing nothing), the Arena's status line and help; tests in `crates/game/tests/arena/` (`main.rs` with the shared helper `place`, `ground.rs`, `entry.rs`).

## The map for placing (M21-C1a2b's; line numbers at its commit)
- Take `SetTool(Tool::Place)` and `SetKind` out of `map_only` for an Arena document (`G/editor/actions.rs` about 203); `is_enabled` (`G/editor/ui.rs` about 213) then turns Place on.
- Each side's placeable kinds go in its panel, `spawn_sides` (`G/editor/arena/layout.rs` about 58), rebuilt when the side's faction changes, as `lists::rebuild_presets` rebuilds the presets; picking a kind sets the side and the kind, and the Place tool.
- `Selection` (`G/editor/state.rs` about 15) gains an Arena object case (`ArenaObject { side, index }`), with its arm in `selection_text` (`G/editor/ui/texts.rs` about 245); the status line's Place text (about 183) names the side, not an owner.
- Refusals go through `self.status.warn`, as `set_side_faction` does.
- C0's test `the_maps_own_actions_change_nothing` (`crates/game/tests/arena/ground.rs` about 121) expects `SetTool(Place)` and `SetKind(..)` to do nothing: drop those two lines once Place opens on the Arena.

## Goals, in this order (amend your commit after each)
1. **The palette**: each side's placeable kinds in its panel (`scenario::arena::placeable(kind)` and of the side's faction), rebuilt on a faction change; picking one arms Place for that side.
2. **Placing**: a click places, as decided above (the candidate validated, the new object's problems refusing it with its reason, otherwise one `edit_arena` step); `EditorTools.side`.
3. **Selecting and removing**: a click with Select picks the object under the pointer (`spawn_at_point`'s model, `spawn_rect`, `footprint_tiles`); Delete removes it, one undo step.
4. **The tests**, `crates/game/tests/arena/placement.rs` (registered in its `main.rs`): a side's palette lists its faction's placeable kinds and no other; placing a unit for each side, each shown in the preview with its player; a placement refused with its reason (an overlap, and a kind not placeable); select and delete; one undo across a terrain stroke and an object. C0's test adjusted as above.
5. **The checks**: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test game`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `WIP M21-C1a: the Arena's first playable slice: the menu, the sides, placing, Start` (the slice is finished by the next batches). Its message ends with:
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
- the palette, placing, selecting and removing: what you built, anything done otherwise than decided and why;
- the tests;
- the checks, each green or not;
- any gap;
- a map for the next batch (Start): where `StartFight`, the `Launch` and the kept setup go.
