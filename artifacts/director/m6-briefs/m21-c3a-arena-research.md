# Task M21-C3a: the Arena's research panel

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and run the Arena's client tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a997d4e6372fb5b21/target target && cargo test --workspace --test game arena:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "Setup" (its Research per side bullet). Yours: each side's research, the level of every level line and every one-off on or off (`core/arena.md > Setup`). The Cults' per-unit augmentation in that bullet is the next phase's.

Already in master: the sim's side of it: `ArenaSide::techs` (`crates/sim/src/scenario/arena.rs`), the technologies a side has completed from the start, each with the one it requires (`TechDef::requires`: a level line's lower levels), checked by `Scenario::arena(..).validate()` and given to the side's player when the fight starts. The setup screen (`crates/game/src/editor/arena/`), its saved files, and a faction change that clears the side's research.

## What the Director decided (technical; line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`, `S/` is `crates/sim/src/`.
- **A side's research list**: the technologies of its faction's structures' research lists (`StructureDef::research`, `ResearchDef::techs`, `S/defs/structures/research.rs` about 16), in their order. A level line (`TechDef::line`, `TechDef::level`; `ResearchLine::techs`, `S/defs/research.rs` about 439) is one row, its level 0 to 3; a one-off (`line: None`) is one row, on or off. A function gives it per faction, unit-tested for each faction (no technology twice; each line's levels together, level 1 first).
- **The edits**: setting a line's level N gives the side levels 1 to N of it and none above; turning a one-off on adds what it requires (`TechDef::requires`), turning one off removes what requires it, so a side's technologies always pass the sim's check. Each is one undoable document edit (`EditorDoc::edit_arena`, `G/editor/doc.rs` about 143), as `set_side_faction` (`G/editor/arena.rs` about 54) is, through new `EditorAction`s beside `SetSideFaction` (`G/editor/actions.rs`) that fit an Arena document only.
- **The screen** (`G/editor/arena/layout.rs`): each side's part of the right panel switches between its palette and its research (a Units and a Research button per side), so both sides stay in view at 1280x720. The research is rebuilt when the document changes, as `rebuild_side_kinds` (about 110) rebuilds the palette; the buttons of a line's current level and of the one-offs that are on are lit (`UiState::is_lit`). A line is named as the game's research panel names it (find how: `grep -rn 'ResearchLine' crates/game/src/hud | head`), a one-off by `TechDef::name`.
- **Not yours**: the cost totals (prices are a later phase), each Cults unit's augmentation, occupants and casters' energy (the next phase), moving and turning objects, the sim.

## Goals, in this order (amend your commit after each)
1. **The research list** per faction, unit-tested.
2. **The edits** (a line's level, a one-off on or off, with what it requires), undoable, unit-tested where the rule is pure.
3. **The panel**: each side's Units and Research switch, its research rows.
4. **The tests** (`T/arena/research.rs`, registered in `T/arena/main.rs`): side 2's Laser Weapons set to level 2 gives it levels 1 and 2, and level 0 none (`core/arena.md > Setup`); a one-off turned on with what it requires, and off; Undo and Redo; a faction change clears the research; a fight started from the setup gives each side's player its technologies; a setup saved and loaded keeps them (in a temporary `ArenaDir`, as `T/arena/files.rs` does).
5. **The docs**: `docs/architecture/map-editor.md`'s Arena part (the research panel, its rules); `docs/playtest/game-flow.md`'s Arena (setting research; its list of what isn't there yet updated).
6. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-C3a: the Arena's research panel`. Its message ends with:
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
- the research list and the edits' rules;
- the panel;
- anything done otherwise than decided, and why;
- the tests; the docs; the checks, each green or not;
- any gap.
