# Task PI: find and fix the sim's slowdown since 2026-11-28

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 80 tool calls, a hard limit.**

## What was measured
- **The A/B** (the Director, 2026-11-29): `f0fd82ff` (2026-11-28) against `c7a3b101` (M6's end), both release perf binaries, pinned to CPU 2, alternated.
  - 7 rounds: `movement_perf::perf_500_units_on_256` +7.2% (0.518 to 0.555 ms a tick), `behaviours_perf::perf_500_units_under_the_behaviours` +6.3%, `structures_perf::four_bases_and_400_units` +5.9%.
  - 3 rounds: `vehicles_perf` +4 to +7%; `air_perf::perf_40_sparrows` +14% of 0.055 ms.
- **The stored binaries** are in the main checkout: `/home/iv/dev/space_crystals/target/perf/f0fd82ff` and `.../c7a3b101`.
- **In between:** 44 commits changed `crates/sim/src` (`git log --oneline f0fd82ff..c7a3b101 -- crates/sim/src`). Since then, three behaviour-preserving refactors merged (RT, RP, RG).
  - Among the 44: whole mechanics (the underground layer, mines, smoke blocking sight, the Specter, deploys, the Bastion), and the one `Object` constructor.
  - The slowdown is about even across scenes that use none of them, so look first for costs that every tick pays.
- **The refactors since** (behaviour-preserving, goldens unchanged), to measure too:
  - RP (`053be039`): one `Pool` for the energy and the tank (`crates/sim/src/pool.rs`).
  - RT (`9d323bdd`): one `ModeToggle` for the Riot Shield and Weapon Conversion (`crates/sim/src/toggle.rs`).
  - RG (the ground fields, `crates/sim/src/field.rs`): its report says the smoke's cell lookups in phase 5f (`vision::smoke`, `near` and `covers`) are now `BTreeMap` gets where they read a dense array before. Measure `smoke_perf` (once item 4 fixes it), `vision_perf` and `shroud_perf` across RG's commit, and if it costs, give the smoke copy its dense array back.

## Goal
1. **Find where the cost came from:**
   - Build release perf binaries at about six commits spread over the range, then narrow down where the jumps are. The slowdown may be spread over several commits.
   - Build: `cargo test -p sc_sim --release --test perf --no-run` in your worktree, at each commit (a detached checkout inside your own worktree is fine). Copy the `Executable` it prints to a folder of your own, named by the commit.
   - Measure: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/perfab.sh <cpu> <rounds> <binA> <binB> <tests…>`, which alternates A and B and prints each test's mean and the change. Use CPU 2, and at least 5 rounds for any figure you report.
   - Pick tests that exist, unchanged, in both binaries. `movement_perf::perf_500_units_on_256` and `structures_perf::four_bases_and_400_units` are the steadiest.
2. **Find why:**
   - Profile the slower binary against the faster on the costliest test: `perf record -g` (user space, `perf_event_paranoid` is 2) or `samply record`, then compare the top symbols.
   - Check, among others:
     - the size of `Object` then and now (`std::mem::size_of`): the objects live in one map that several phases walk each tick;
     - per-tick passes for mechanics that no object in the scene uses.
3. **Fix what costs without need:**
   - **No behaviour change:** the goldens pass without re-blessing.
   - Measure each fix with `perfab.sh` (7 rounds) against the binary before it, and keep only those that pay.
   - If a cost is the price of a mechanic the design asks for, leave it, and say what it costs.
   - If `Object`'s size is a cause, propose a guard (a test of its size) in your report, with the size you'd set.
4. **Fix `smoke_perf`** (test-only):
   - On master `smoke_perf::perf_smoke_four_walls_and_200_sources_on_128` panics, "the walls go up" (`crates/sim/tests/smoke_perf.rs`).
   - The Director's diagnosis: its walls do go up, but they come down after tick 200. Each layer's tank holds 20 s of Cover (`factions/syndicate/units/shadebringer.md > Placeholder stats`; the tank 200, drain 10 a second), and when it empties Cover goes off and the smoke expires, before the test's 600 measured ticks are done.
   - Keep the walls up for the whole measurement without changing the game: fewer measured ticks, or another way. Then make sure it runs and prints its timing.

## Checks
- **Quiet machine:** you run alone; the Director starts no other agent beside you.
  - Measure on CPU 2 only, one measurement at a time, and never while a build runs.
  - If `uptime`'s load is above 2 when you start a measurement, wait for it to fall, or say so in the report.
- **At the end:**
  - `cargo test -q -p sc_sim --lib`, `cargo test -q -p sc_sim --test sim_golden`, `cargo test -q -p sc_ai`;
  - the sim's programs whose code you changed;
  - `cargo test -q -p sc_sim --test sim_game design_citations`;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- **Not run by you:** the full suite. The Director gates at the merge.
- One cargo command at a time, in the foreground, with a timeout of at least 30 minutes.

## Commits
- **One commit:** `PI: the sim's tick cost back down (<the figure>)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Leave your worktree on your branch at the end, with the fix committed, not on a detached commit.
- Commit at each green step, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and report your measurements so far.

## Don't
- **Behaviour:** don't change it, nor the design's numbers. Don't re-bless any golden.
- **Determinism:** no clocks, threads or hash-map iteration order in the sim (`ARCHITECTURE.md > Determinism`).
- Don't edit anything under `artifacts/`. Don't write into the main checkout, `/home/iv/dev/space_crystals`, except to read its `target/perf/` binaries.
- Don't kill processes, and don't leave cargo runs or profiles going when you report.

## Report
At most 8 lines:
- where the cost came from: the commits and each one's share, measured;
- why: what the profiles showed;
- the fixes, each with its measured gain (7 rounds);
- what remains, and what it pays for;
- `smoke_perf`: fixed, and its timing;
- the checks;
- anything left, and a proposed size guard if `Object` was a cause.
