# Task M21-S3: the Arena's prices: a kind's price and each side's totals

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and run the sim's Arena tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a517f3826584fc91b/target target && cargo test --workspace --test sim_game arena:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "Setup", its part "Running cost totals" (about 6 lines). Yours, in the sim: what each side's army and research cost (`core/arena.md > Running cost totals`): the army (the objects placed, their occupants, and each Cults unit's augmentations) in Space Crystals, Supplies, Flux and Recruits, each its own figure; the research apart. Showing them is the client's next phase.

Already in master: the Arena part of a scenario (`crates/sim/src/scenario/arena.rs`: `ArenaStart`, `ArenaSide { faction, techs, objects }`, `ArenaObject { kind, at, facing, orientation, occupants, energy, augmentation }`) and its rules; its tests in `crates/sim/tests/arena/` (`started`, `started_without` in `main.rs`).

## What the Director decided (technical; line numbers drift: code from them, trace only what then fails)
`S/` is `crates/sim/src/`.
- **A kind's price**: one public lookup, `price(kind) -> Option<Price>` with `Price { crystals, supplies, flux, recruits }` (its home and names yours, said in the docs), generalising the private `recipe_of` (`S/hp_restoration/repair.rs` about 82 to 89), which then calls it: the makers' recipes (`Recipe`, `S/defs/structures/production.rs` about 129 to 146: `ProductionDef::recipes`, a structure's `constructs` and `warp_in`), sites (`SiteDef::price`, `S/defs/structures.rs` about 73 and 290) and expansions (`ExpansionDef::cost`, about 261 to 266). A Cults unit's Recruits: `ArmyResource::CultsUnitControl.cost_of(kind).max(1)` (`S/production/queue.rs` about 89 to 95). `None` for a kind nothing makes.
- **A technology's price**: `TechDef::cost` and `supplies` (`S/defs/research.rs` about 581 to 585). **An augmentation's**: `augment_recipe` (`S/defs/structures/production.rs` about 53 and 151 to 157).
- **A side's totals**: `ArenaSide::totals() -> ArenaTotals { army: Price, research: Price }`: the army is every placed object's price, its occupants' and each augmented Cults unit's augmentations; the research is its technologies' (the Temple's augmentation levels among them), never added into the army.
- **Not yours**: the client (showing the totals), any number in the defs, the Arena's rules.

## Goals, in this order (amend your commit after each)
1. **The price lookup**, `recipe_of` calling it; unit tests (a unit from a producer, a structure from its site or constructor, an expansion, a Cults unit's Recruit, a kind nothing makes).
2. **A side's totals**; unit tests.
3. **The tests** in `crates/sim/tests/arena/` (the `sim_game` program's `arena` module: `cargo test --workspace --test sim_game arena::<filter>`), each naming the design location it checks: 6 Peacekeepers total 420 Space Crystals; 4 Guards total 500, and side 2's Laser Weapons at level 2 is priced apart in its research, the army's total unchanged (`core/arena.md > Running cost totals`); a Psion's Flux; a Disciple's Recruit; an occupant counted in its side's army; an augmented Cults unit's augmentations counted in the army. And one rule test not yet covered: in an Arena fight, a Rocketman fires at a unit 7 grid units away with no other unit near (`core/arena.md > Vision and energy`).
4. **The docs**: the architecture doc that describes the Arena's part of a scenario (`grep -rln 'Scenario::arena' docs/architecture`): the prices and the totals.

## Checks, once each at the end
- The full run: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`; green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-S3: the Arena's prices: a kind's price and each side's totals`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The client**, **the computer players**: other phases'. **Any number** in the defs. **The Arena's rules** and every other game's: unchanged.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the price lookup: where, what it covers, what returns `None`;
- the totals;
- the tests, each green or not; the docs;
- the checks, each green or not;
- any gap.
