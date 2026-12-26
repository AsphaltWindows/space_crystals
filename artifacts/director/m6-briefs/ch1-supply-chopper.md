# Task CH1: the Supply Chopper's numbers, cargo and landing

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The GDO Supply Chopper gets its final numbers, a weighted cargo, a bigger body that squares up as it lands on its own structures, and a rule for its free copy at the Unit Control cap. The spec is `factions/gdo/units/supply_chopper.md` (read it whole), `factions/gdo/economy.md > SupplyTower` (Produces; On Placement), `factions/gdo/overview.md > Unit Control`, `systems/mechanics/carrying.md > Loading` and `systems/mechanics/aircraft_landing.md > Landed aircraft (every archetype)`.

| | Was | Set |
|---|---|---|
| Silhouette | 60 × 60 | **120 × 120**; SeparationRadius **128** |
| MaxHP; PointArmor (FullArmor) | 150; 1 | **175**; 1 (FullArmor by the area rule at 120 × 120, about 25.15) |
| SightRange | 5 | **7** |
| Forward, sideways thrust; drag; TurnRate | 230.4, 25.6 su/s²; 1.6/s; 160°/s | **380.16, 42.24** su/s²; 1.6/s; 160°/s (top speed **264** su/s) |
| UnitControlCost; cost; build time | 2; 100 Space Crystals; 10 s | unchanged |

- **Weighted cargo**: the Landing carrier's capacity counts each passenger's **UnitControlCost** against **4 places**, or **6 with Expanded Cargo Bay** (it was 4 → 8 infantry). This replaces the places-per-base table. A unit that doesn't fit in the places left stays outside (`carrying.md > Loading`). Unloading several vehicles uses the crowded rule as built: a passenger with no free spot stays aboard.
- **Squaring up**: landing on a **Supply Tower** or a **Supply Delivery Station**, it turns at its TurnRate to the nearest grid-aligned facing as it comes down, within its 1 s landing. On open ground it keeps its facing. Landed, it blocks ground units with its whole Silhouette, as built.
- **The free Chopper at the cap**: the Chopper that comes with a placed Supply Tower **always spawns** and counts toward Unit Control like any unit, **even past the cap of 200** (the count may read 201 or 202 / 200). Production then waits by the reservation rule as built: no unit starts while used Unit Control plus its cost would exceed 200.
- **Leave alone**: the Supply runs themselves; the Chopper's lore and look (still open, the Art Director's); every other unit's numbers; the cargo rules of other carriers.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the tests that touch the Chopper, its carrying and Unit Control as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af4eda9de66a95af0/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none -E 'test(/chopper|supply|carr|landing|unit_control|cargo|airlift/)' > target/ch1_base.txt 2>&1`

## The map
- **The def**: `crates/sim/src/defs/gdo/units/supply_chopper.rs` (footprint, HP, sight, `MovementAttrs::Drag`, `CarrierDef { capacity: 4, places: &[Places { base, places }] }`, its def test).
- **Carrying**: `crates/sim/src/carry.rs`, `crates/sim/src/holding.rs`; `CarrierDef`, `Places`, `CarrierArchetype::Landing` in `defs/units`. Expanded Cargo Bay in `crates/sim/src/tech_effects.rs` and `defs/gdo/labs_research.rs`.
- **Landing**: `crates/sim/src/landing.rs` and `sim/landing/` (the 1 s landing); the Supply runs in `crate::supply_run`, `sim/supply_run.rs`; landed invariants in `testing/invariants/landings.rs`.
- **The free Chopper**: `crates/sim/src/defs/gdo/structures/supply_tower.rs` (~59, the chopper it comes with); Unit Control in `crates/sim/src/economy/army.rs` (`unit_control_used` ~220, the cap ~202, `reserves` ~126) and `sim/resources.rs` (`unit_control` ~44).
- **Tests**: `crates/sim/tests/` (`autotests = false`; programs in `crates/sim/Cargo.toml`: the air scenes are in `sim_air`, `transport` among them); goldens in `sim_golden` (`gdo_airlift` carries units): re-record one your change moves with `SC_BLESS=1`, check it green without, and check its scene checks still hold. The client's tests in `crates/game/tests/` (the Unit Control readout may show over 200).

## Your goals, in this order (one commit of your own, `CH1: the Supply Chopper's numbers, cargo and landing`, amended after each)
1. **The base**: your first command's output.
2. **The numbers**: the table, with the def test updated.
3. **The weighted cargo**, with tests:
   - (a) two Raptors board one Chopper and a third stays outside;
   - (b) without the upgrade an Artillery Rig can't board; with Expanded Cargo Bay it boards alone and nothing else fits beside it;
   - (c) a Twister, a Raptor and one infantry board together;
   - (d) unloading several vehicles in a crowded spot leaves those with no free spot aboard.
4. **Squaring up**, with tests: landing on a Supply Delivery Station from a diagonal approach, it sits square in the station's footprint by the end of its landing; the same on a Supply Tower; landing on open ground to unload, it keeps the facing it arrived with.
5. **The free Chopper at the cap**, with tests: at 199 and at 200 Unit Control a placed Supply Tower's Chopper appears and Unit Control reads 201 or 202 / 200; queued units don't start until they fit again. The client's readout shows the count over the cap (a test).
6. **Speed and toughness**, with tests: a Chopper outpaces a Twister (240) and falls behind a Raptor (288), at about 264 su/s; a fresh Chopper shows 175 HP and sees 7 grid units.
7. **What moved**: re-stage the tests and goldens your change moves, keeping each claim.
8. **Docs**: `docs/architecture` where the Chopper, carrying or Unit Control are described.
9. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters. Measure it: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` must print no comment or doc line;
   - `git diff HEAD~1 -- crates docs | grep '^+' | grep -nE '\bQ[0-9]{4}\b|\bslices? [A-Z][0-9]'` finds nothing.

## Running beside you
Other agents work on master in their own worktrees: TP2 (the tracked vehicles' tight-spot check: the corner choice, the route search and the creep), CB2 (the Shield Battery's cabin: back to the front at rest; a target leaving range makes the cast an order). The Director merges, and re-records a golden that both you and another merge move. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch**, not the whole suite. `cargo fmt` runs at once, without the lane.

## Commit
Keep one commit of your own and amend it as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each later goal. The message gives:
- the numbers set;
- how the cargo is weighted, how it squares up, and how the free Chopper counts;
- the tests added;
- what was re-staged;
- the goldens re-recorded.

If the Director asks you to stop, amend what you have, start the subject with `WIP `, and report what is left.

## Don't
- **Out of scope**: the Supply runs, other carriers' cargo, other units' numbers, the sprites and the render tool, the design, `artifacts/`, `art/`.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave runs going when you report.

## Report
At most 10 lines:
- the base;
- the numbers;
- the weighted cargo, the squaring up and the free Chopper;
- the measured speed and landing turn;
- the tests added;
- what moved and the goldens;
- the checks.
