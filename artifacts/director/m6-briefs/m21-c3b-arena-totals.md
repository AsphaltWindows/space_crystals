# Task M21-C3b: the Arena's cost totals

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and run the Arena's client tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4d546bee44a920b6/target target && cargo test --workspace --test game arena:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "Setup", its part "Running cost totals" (about 6 lines). Yours: each side's running totals on the setup screen, the army's and the research's, the research never added into the army (`core/arena.md > Running cost totals`).

Already in master: the sim's totals, `ArenaSide::totals() -> ArenaTotals { army, research }` (`crates/sim/src/scenario/arena.rs`), each a `Price { crystals, supplies, flux, recruits }` (`sc_sim::economy::Price`; the army counts occupants and each Cults unit's augmentations); the setup screen, each side's part of the right panel switching between its Units and its Research (`crates/game/src/editor/arena/layout.rs`).

## What the Director decided (technical; line numbers drift: code from them, trace only what then fails)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`.
- **Where**: each side's part of the right panel shows its totals under its faction, in view whichever of Units and Research is shown: the army in Space Crystals, then its Supplies, Flux and Recruits each as its own figure when not zero; the research the same way, on its own line. Refreshed from `ArenaSide::totals()` when the document changes, as `rebuild_side_kinds` and `rebuild_side_research` refill their parts (`G/editor/arena/layout.rs`).
- **The words**: the resources named as the game's HUD names them (find how: `grep -rn 'Supplies\|Flux' crates/game/src/hud | head`).
- **Not yours**: each object's settings (occupants, a caster's energy, a Cults unit's augmentation: the next phase), moving and turning objects, the sim.

## Goals, in this order (amend your commit after each)
1. **The totals** on the screen.
2. **The tests** (`T/arena/totals.rs`, registered in `T/arena/main.rs`; the sides as `crates/sim/tests/arena/prices.rs` sets them up): 6 Peacekeepers for one side and 4 Guards for the other, the second side's Laser Weapons at level 2: the totals read 420 and 500, and the second side's research shows apart, the army's 500 unchanged (`core/arena.md > Running cost totals`); a Psion's Flux and a Disciple's Recruit each shown as its own figure; Undo of a placement and a faction change update the totals.
3. **The docs**: `docs/architecture/map-editor.md`'s Arena part (the totals); `docs/playtest/game-flow.md`'s Arena (the totals; its list of what isn't there yet updated).
4. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-C3b: the Arena's cost totals`. Its message ends with:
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
- the totals: where they show and when they refresh;
- anything done otherwise than decided, and why;
- the tests; the docs; the checks, each green or not;
- any gap.
