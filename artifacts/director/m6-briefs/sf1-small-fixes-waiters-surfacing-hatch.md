# Task SF1: patch waiters in order of arrival; surfacing fits by the turned Silhouette; two Agents free a hatch

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the gathering soak (ignored) and the surfacing tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock sh -c 'cargo test --workspace --test sim_economy gathering_soak --no-fail-fast -- --include-ignored 2>&1; cargo test --workspace --test sim_syndicate surfacing --no-fail-fast 2>&1' | grep -E '^test |^test result|panicked' > target/sf1_base.txt`

## Three small fixes

### 1. Workers waiting at a patch mine in the order they began to wait
`factions/colonists/units/drone.md > Patch Occupancy`, item 4, leaves to the implementation which of several Drones waiting at a patch mines next, as long as it is deterministic. The code gives a freed patch to the lowest id among the workers waiting there (`crates/sim/src/orders/gather/search.rs`, round line 61; `orders/gather.rs`' module docs, Waiting: every waiting worker looks round in the same ticks, every `Gathering::recheck_ticks`). In `crates/sim/tests/gathering_soak.rs`' ignored `the_soak_of_24_drones_keeps_every_drone_delivering`, Drone 24 loses every free-up for 1,492 ticks to lower-id waiters coming back from their looks round.
- **The rule (the Director's decision)**: the worker that has waited longest at the patch takes it, ties by id. A worker's wait begins when it starts waiting at that patch; one that leaves it (to look at another patch, or for any order) and comes back waits afresh. The tick its wait began is the worker's state: hashed and saved, as the gather state's other fields are.
- It holds for every worker that waits at a patch (check the Cults' and the Syndicate's gathering docs for a rule that says otherwise; if one does, keep that faction as it is and say so).
- **Tests**: a unit test beside the code (three workers waiting at a patch, the one that began first takes it; one that left and came back waits behind those that stayed); the soak re-derived from its terms and un-ignored, or kept ignored with a reason that says what fails and why, in the present tense.

### 2. Surfacing fits by the turned Silhouette
`systems/units.md > Underground Collision` (Surfacing): surfacing is refused where the unit's Silhouette would overlap. `Sim::check_unit_fits_facing` (`crates/sim/src/sim/gate/debug.rs`, round line 175) tests its Silhouette turned with its facing against the tiles and the units, but tests the blocking footprints by the turned Silhouette's bounding box (`box_overlaps_rect(pos, half, rect)`), which is stricter: in `crates/sim/tests/transport/surfacing.rs`' Enter test, the Subterranean Transport at (480, 480) facing south-east clears the Factory's corner by 9.3 su but is refused, and surfaces 271.5 su on.
- **The fix**: the turned Silhouette (`shape`) against each blocking footprint, as it is tested against the units (`Shape`'s overlap with a rectangle: find the one the code has, or add it beside `Shape::overlaps`).
- It is the check of every unit put on the map (paradrops, mirages, ejections: `grep -rn check_unit_fits_facing crates/sim/src`); each keeps its own rules otherwise.
- **Tests**: a unit test (a turned Silhouette beside a footprint's corner, its bounding box over the footprint but its outline clear: it fits; overlapping: refused); the Enter test re-derived (where it surfaces, from its terms).

### 3. Two Agents ordered away free the five facing the hatch
- **The rule** (`factions/syndicate/units/agent.md > Gathering rules`, Hatch jams): freeing a hatch's lock-up may take two Agents ordered away, as in the layout of five Agents facing the hatch with the patch 2 grid units from it (`LOCKS[2]`).
- **The test**: `crates/sim/tests/agent_gathering/jam.rs`' `ordering_one_agent_away_frees_the_hatch_locked_by_five_facing_it` (ignored) orders two Agents of the jammed group away, each as the other way-out tests order one (a move a few grid units off, clear of the patch and the hatch: `way_out`, given a second Agent), and asserts the other three deliver again within a bound measured, about 21 s, pinned with its margin, its doc comment saying it is a measure. It keeps the checks over the whole run that `way_out` makes, is renamed to say two Agents, and is un-ignored. The module docs' sentence on the way-out tests follows.

## Your goals, in this order (one commit of your own, `SF1: patch waiters in order of arrival; surfacing fits by the turned Silhouette; two Agents free a hatch`, amended after each)
1. **The base**: your first command's list.
2. **Fix 1** with its tests.
3. **Fix 2** with its tests.
4. **Fix 3**, the test.
5. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. A moved test: re-derive it from its terms (the arithmetic in its doc comment); a bound that is the test's own measure is measured again and pinned with its margin, its doc comment saying so. A golden game: record it (`SC_BLESS=1 flock …/build.lock cargo test --workspace --test sim_golden --no-fail-fast`, then again without `SC_BLESS`, green), then make sure its scene checks hold, or re-derive the one that rested on the old rule (say which; never open a `.json`); the client's replay (`crates/game/tests/replay.rs`' `golden_games_play_back_in_the_client`) recorded again the way its test says. Any other failure: find its cause; one your change doesn't explain is listed.
6. **Docs**: `orders/gather.rs`' module docs (Waiting) and the fit check's doc comment say the rules; `docs/architecture/` lines that say otherwise.
7. **The checks**, once each at the end: the whole workspace green (the command above); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
Other agents work on master in their own worktrees: the stuck rule and creeping turns (`movement/`, `mover.rs`, `nav/`), and the client's sprites with the render tool. The units' numbers and the Shadebringer are being merged into master. The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit as soon as fix 1 is in, and amend after each goal. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the goals**: no defs, no other rule, the AI, the design. A golden game only by its recording (goal 4), never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer", "at 16"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the base; each fix as built and its tests; the soak (un-ignored, or why not); the Enter test's spot; every other test that moved, its cause and what you did; the goldens recorded and their scene checks; the docs; the checks; your commit's hash.
