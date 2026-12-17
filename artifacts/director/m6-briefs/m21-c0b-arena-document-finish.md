# Task M21-C0b: finish the editor's Arena document: the build, leaving, the tests, the docs

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M21-C0's work in progress (one commit, never compiled), seed your build cache from its worktree, format, and build, in the background:
`git cherry-pick 4e165e4bd && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a241389b2f771b82d/target target && cargo fmt --all && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "Setup" only. Yours: the Arena's ground is shaped with the map editor's terrain tools (`core/arena.md > Setup`). This phase builds what the setup screen stands on; the player sees nothing of it yet (no menu entry: the next phase adds the entry, the panels, placement and Start).

Already in master: `Scenario::arena(ground: MapDef, start: ArenaStart)` and `scenario::arena::ground()` (a blank 64 by 64 `MapDef`) in `crates/sim/src/scenario/arena.rs`; `ArenaStart { sides }`, `ArenaSide { faction, techs, objects }` (`ArenaSide::new(faction)`), `ArenaObject`; validation with `ArenaProblem`s; the combat AI and `AiPlayers::fight`.

## What the Director decided (technical; from a survey of master, line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `S/` is `crates/sim/src/`, `T/` is `crates/game/tests/`.
- **The document kind**: in `G/editor/doc.rs`, the fields `map`, `saved`, `undo`, `redo`, `open_edit` (about 22 to 39) hold a private `Content { map: MapDef, arena: Option<ArenaStart> }` (`PartialEq`), so one undo history covers strokes and objects, and the Arena's objects never go into `MapDef::spawns`. Every existing method keeps its signature (`new`, `following`, `replace`, `map`, `map_mut`, `edit`, `begin_edit`/`end_edit`/`cancel_edit`, `undo`, `redo`, `is_dirty`, `regenerate`, `mark_saved`): the editor's tests use `map()`, `path()`, `is_dirty()`, `can_undo()`, `undo_depth()` and `edit(|m: &mut MapDef| ..)` and stay unchanged. New: `enum DocKind { Map, Arena }`, `EditorDoc::arena_setup(before: u64, ground: MapDef, start: ArenaStart)`, `kind()`, `arena() -> Option<&ArenaStart>`, `arena_mut()` (inside an open edit, for drags), `edit_arena(|s: &mut ArenaStart| ..) -> Option<R>` (one undo step). Not a generic `EditorDoc<T>`: it would spread into every `Res<EditorDoc>`.
- **The screen**: `AppScreen::ArenaSetup` (`G/front_end.rs` about 28 to 44); `shows_world` (about 48 to 50) includes it (else `StepSim`, the sync and the world camera stay off); `AppScreen::edits_ground()` (Editor or ArenaSetup) and a run condition `editing`, built as `world_shown` is (about 60 to 62), in place of `in_state(AppScreen::Editor)` at `G/editor.rs` about 170 and `G/editor/overlay.rs` about 101, so the three `EditorSystems` sets (`G/editor.rs` about 179 to 204) and the overlay's `draw_overlay`, `draw_slopes`, `draw_locked`, `place_ghosts` run on both screens; `spawn_overlay` (`G/editor/overlay.rs` about 90, 114 to 171) on both screens' `OnEnter`, its `DespawnOnExit` taking the screen entered. `EditorUiPlugin` (`G/editor/ui.rs` about 87 to 124) stays the map editor's in this phase.
- **Map-only systems** get `.run_if(in_state(AppScreen::Editor))` inside the shared sets: `switch_play_test` (`G/editor.rs` about 192), `sync_problems` (about 197), `update_layout_preview` (about 199), `fields::commit_fields` (`G/editor/ui.rs` about 98), `place_slot_labels` (`G/editor/overlay.rs` about 98).
- **ClientMode**: the setup screen reuses `ClientMode::Editor` (`G/lib.rs` about 124 to 150; its doc about 129 says a map or an Arena setup): `is_game()` stays false there, which each of its call sites wants (the editor's input context, no HUD, no fog, no game selection or command UI); the screen and the `DocKind` tell the two apart. A new variant would count as a game in about 35 places.
- **Entering and leaving**: `enter_editor` (`G/editor.rs` about 219 to 262) and `leave_editor` (about 268 to 291) split into shared open and close helpers with one list of resources; the map-only ones go in at their defaults on the Arena's screen too (`NewMapDialog`, `PlayTestSetup`, `EditorFiles` without listing, `EditorProblems`, `PendingConfirmation`: the `Editor` param (`G/editor/actions.rs` about 216 to 238) and `UiState` need them, and a missing `Res` panics). New `G/editor/arena.rs`: `enter_arena` and `leave_arena` on `OnEnter`/`OnExit(AppScreen::ArenaSetup)`: a blank `arena::ground()` with two `ArenaSide::new(Faction::Gdo)`, the editor's insets, `ClientMode::Editor`, a paused `Sim::preview`, `reset_camera`, no `ConfirmClose`. Both kinds of document follow `EditorEntry.revision` (about 111 to 117), since `sync_preview`, `draw_slopes` and `draw_locked` keep `Local` revision caches across screens.
- **The kind's guards**: `EditorAction::map_only()` beside `allowed_in_dialog` (`G/editor/actions.rs` about 156 to 195), checked with the dialog checks at the top of `apply` (about 272 to 294) and before `PlayTest` (about 254 to 261). Map-only: `SetTool(Place | Start | CameraStart | Layout)` (the next phase reopens Place for the Arena), `SetKind`, `SetOwner`, `SelectSlot`, `SetLayout*`, `SetSpawnSettings`, `Save`, `Open`, `NewMap`, `EditNewMap`, `CreateMap`, `CancelNewMap`, `SetName`, `SetDescription`, `Resize`, `AddSlots`/`RemoveSlots`, `SetStart`, `SetCameraStart`, `RefreshFiles`, `SetPlayTest*`, `PlayTest`, `LeaveSave`/`LeaveDiscard`/`LeaveCancel`; the custom presets stay allowed (terrain). Branches on the kind: `sync_preview` (`G/editor.rs` about 323 and 324) builds `Scenario::arena(map, arena)` for an Arena document and compares the Arena part too; `select_at` (`G/editor/gesture.rs` about 264) grabs no slot markers on an Arena document; leaving (`G/editor/document.rs` about 274 to 282) leaves at once on an Arena document (no leave dialog); `draw_overlay`'s slot markers (`G/editor/overlay.rs` about 228 to 243) are the map's only.
- **The sim's preview**: `Sim::preview` (`S/sim/preview.rs` about 16 to 43) ignores `scenario.arena`, so placed objects wouldn't show; it does as `Sim::try_new` does (`S/sim.rs` about 174 to 193): `start_sides` (`S/sim/arena.rs` about 20) first, then each side's objects for its player, then `place` (about 32) once all are in, with no Starting Layouts.
- **Not yours**: the main menu's entry, the Arena's panels, placement, Start, anything the player sees; the map editor's behaviour on a map (its tests stay as they are).

## What is done (M21-C0's commit, never compiled: fix what the build finds, trace only what then fails)
- **The document kind** (`G/editor/doc.rs`): as decided; the five fields hold `Content`, `holding()` is the shared constructor; `DocKind`, `arena_setup`, `kind()`, `arena()`, `arena_mut()`, `edit_arena`; unit tests `an_arena_setups_strokes_and_sides_share_one_history` and `the_dirty_flag_and_cancelling_cover_an_arena_setups_sides`.
- **The sim's preview** (`S/sim/preview.rs`): `start_sides`, then each side's objects for its player (lenient `locate_oriented`), then `place` once all are in, no Starting Layouts; tests in `crates/sim/tests/arena/preview.rs` (`mod preview;` in its `main.rs`, program `sim_game`).
- **The screen and the gating**: `AppScreen::ArenaSetup`, `edits_ground()`, `editing` (`G/front_end.rs`); the sets and the overlay on `editing`, the map-only systems gated; `spawn_overlay` takes `Res<State<AppScreen>>` for its `DespawnOnExit`; slot markers drawn on a map only; `select_at` skips slots on an Arena document; `sync_preview` builds `Scenario::arena` and compares the Arena part.
- **Entering and leaving** (`G/editor.rs`): one list, `editor_resources()`, of (reset, remove) pairs, used by `open_editing` and `close_editing`; `enter_editor` adds the map's own resources and `ConfirmClose`; `EditorFiles` has a `Default` without a listing (`G/editor/state.rs`); `G/editor/arena.rs`: `enter_arena` (its first faction a placeholder constant, marked as the project marks them). Both screens' `OnExit` run the shared `close_editing` (no `leave_arena`: accepted).
- **The guards**: `EditorAction::map_only()` and `Editor::fits_doc()` (`G/editor/actions.rs`), checked after the dialog checks in `apply` and before `PlayTest`.

## Goals, in this order (amend your commit after each)
1. **The build**: fix what it finds (look first at the `Vec2` import in `doc.rs`' tests, `on_map.clone()` in `editor.rs`' `build`); then `cargo test --workspace --lib doc`, `cargo test --workspace --test sim_game arena::preview`, and the editor's client tests (`cargo test --workspace --test game editor`, `cargo test --workspace --test game map_editor`) green and unchanged; `cargo clippy --workspace --all-targets -- -D warnings` clean.
2. **Leaving an Arena document at once**: `G/editor/document.rs` about 274 to 282 (no leave dialog on an Arena document).
3. **The client's tests**: new `T/arena/main.rs` and `T/arena/ground.rs`, registered first in `T/game.rs` (`#[path = "arena/main.rs"] mod arena;`), entering through `NextState<AppScreen>` as `T/front_end.rs` about 74 to 76 does: strokes and Ctrl+Z on the ground; an object added by `edit_arena` shows in the preview with its player, and undoes; the map-only actions change nothing; leaving tears everything down, and a map editor opened afterwards starts fresh.
4. **The docs**: `docs/architecture/map-editor.md`, its Document and Entering sections.
5. **The checks** (below), and `WIP ` dropped from the subject.

## Checks, once each at the end
- The full run, first: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`; again at the end, green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-C0: the editor's Arena document and the setup screen behind it`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **What the player sees** (the menu, the Arena's panels, placement, Start), **the Arena's types and rules**, **prices**, **the AI**: other phases'. **Any number** in the defs.
- **The map editor on a map**: unchanged; every editor test keeps its expectations.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the document kind and its tests;
- the sim's preview and its tests;
- the screen, the gating, the guards: anything done otherwise than decided, and why;
- the client's tests;
- the docs;
- the checks, each green or not;
- any gap.
