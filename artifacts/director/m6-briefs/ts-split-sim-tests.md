# Task TS: Split the `sim` test program by area

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **This is a refactor of `crates/sim/tests/`. Your budget is 60 tool calls, a hard limit.**

## Where things stand
- **One program:** `crates/sim/tests/sim.rs` is a single test program of about 225 modules and 1,600 tests. `crates/sim/Cargo.toml` lists it with `perf`, `rules` and `reach_inset`, under `autotests = false`.
- **Its cost:** an edit to one test file rebuilds the whole program, in 8.6 s on a quiet machine. A new worktree compiles it as one 60-second unit.
- **The safety net:** `crates/sim/tests/test_programs.rs` fails when a test file is in no program, or in two.

## Goal
1. **Split `sim` into about ten programs by area.**
   - **Shape:** each is a `[[test]]` named `sim_<area>`, with its root at `tests/sim_<area>.rs` listing its modules as `sim.rs` does: `mod foo;`, or `#[path = "foo/main.rs"] mod foo;`.
   - **Suggested areas:**
     - movement and navigation;
     - behaviours and combat;
     - economy and gathering;
     - construction, placement and production;
     - vision;
     - aircraft and carrying;
     - one per faction, for the tests of its units and structures (the folders named for one);
     - the game: start, end, scenarios, determinism, invariants, and the meta tests like `design_citations` and `test_programs`;
     - the goldens, alone.
   - **Balance:** keep the programs within about a factor of two of each other in lines, and merge an area that would be tiny.
   - `perf`, `rules` and `reach_inset` stay as they are.
2. **Shared helpers:** if a module uses another program's code, move that code into `sc_sim::testing` if it's general, or into the one program that uses it.
3. **References:**
   - update every `--test sim` to its new program: `grep -rln -- '--test sim' crates docs ARCHITECTURE.md`;
   - move `sim.rs`'s doc (how to filter, the one-process rules) to one place: `docs/architecture/sim-scenarios-and-tests-setup.md`, with a one-line pointer in each root.
4. **Measure** on your branch:
   - **The rebuild after a test edit:** append `#[test] fn probe() {}` to a test file, time `cargo test --workspace --test sim_<area> --no-run`, then revert.
   - **Where:** in a middle-sized program and in the largest.

## Tests
- **Count first:** before you change anything, count the tests that pass and are ignored in `sim` on master.
- **Same tests after:** `cargo test --workspace --no-fail-fast` passes the same tests across the new programs.
- `test_programs` passes.
- **The full gate,** green.

## Don't
- Don't change any test's code, beyond moving shared helpers.
- Don't change the `perf`, `rules` and `reach_inset` programs, or the client's.
- Don't edit anything under `artifacts/`.

## Report
At most 8 lines:
- the programs, each with its tests and lines;
- the helpers you moved;
- the timings;
- the gate's result.
