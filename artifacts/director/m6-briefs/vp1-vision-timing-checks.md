# Task VP1: the vision timing tests' own checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
Two ignored timing tests in `crates/sim/tests/vision_perf.rs` (a module of the `perf` test target) fail their own result checks on master. Wall time is not the problem:
1. `perf_vision_500_units_on_256`, at its first `assert_eq!` (about line 119): at tick 3, a fresh `Vision` built from the objects differs from the sim's running vision.
2. `perf_vision_500_units_and_four_scans_on_256`, at `assert_eq!(scans, 4, …)` (about line 222): 8 scans are active at tick 131, where it expects 4.

For each, find whether the running vision or the test is wrong, then fix that. A running vision that differs from what the rules give would be a fault the sim's invariants miss. That matters far more than the timings.

**Leads** (the Director's reading, unverified: check them, don't trust them):
- The game runs at 32 ticks a second. The Radar Station's Scan lasts 8 seconds, 256 ticks (`vision/scans.rs`, module doc), while the test's batches are `SCAN_TICKS` = 128 ticks apart, so two batches would overlap.
- A tile that leaves all of a player's sight lingers, Visible, for the fog delay (`vision/linger.rs`). A fresh build has no history, so it can't hold those tiles.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run both tests as they are, in release, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a55bb11abf42a2861/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test -p sc_sim --release --test perf vision_perf -- --ignored --nocapture --test-threads=1 2>&1 | grep -vE '^\s+(Compiling|Fresh)' | tail -60 > target/vp1_base.txt`

## The design (cite locations, never quote)
- `core/vision.md > Visible > Fog delay`: the delay.
- `factions/gdo/structures/radar_station.md`, the Scan's line: its radius and its 8 seconds.

## The map
- `crates/sim/src/vision.rs` (`Vision::new`, `update`, `remember`, `PartialEq`), `vision/linger.rs` (the delay's tiles and their ends), `vision/scans.rs` (a scan's stamp, its end, its withdrawal), `vision/check.rs` (the invariants that compare the running vision with the rules).
- The test file's constants (`SCAN_TICKS`, `BATCHES`, `STATIONS`, `SCANNED`) and its module doc.
- Read the Scan's duration from the defs (`AreaAbility::Scan`'s row) rather than writing a literal.

## Your goals, in this order (one commit of your own, `VP1: the vision timing tests' own checks`, amended after each)
1. **The base**: your first command's output, both failures as they stand.
2. **Each failure's cause**, as one of:
   - **A stale test**: name the assumption from before 32 ticks a second, and show that the rules give what the running vision holds (for the fresh build: every tile that differs is one the fog delay holds, and nothing else differs).
   - **A fault in the running vision**: a tile state, scan or lingering tile it holds that the rules don't give. Trace it to the code that makes it.
3. **The fix**:
   - For a stale test: derive it from the rules again, with checks as strong as before. The batch spacing comes from the Scan's duration as the defs give it, so four scans are active at a time. The fresh build is compared where the rules say it must match (every tile that doesn't linger, say, with the lingering ones checked against the delay's own record), not dropped.
   - For a fault: fix it only if the fix lies in one function and a lib test beside it shows the fault and the fix. Otherwise stop there, amend what you have with `WIP ` at the start of the subject, and report the trace: the Director will brief it.
4. **The timings**: both tests green in release. Report each one's printed worst tick and 99th percentile against the target in the module doc.
5. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure (if you changed the sim, not just the test);
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
Other agents work on master in their own worktrees: every unit's way back to its route (`paths/checks.rs`, `paths/serve.rs`, `mover.rs`, `tuning/movement.rs`), a wide vehicle leaving a doorway past an idle friend (`movement/yielding.rs`, `movement/doorway.rs`), and recipes' Alloys cost (`Recipe`, `sim/producers.rs`, `economy/price.rs`), being merged. The Director merges. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while. A release build takes its own cache (`target/release`): expect the first run to take a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 3, and amend after each goal after it. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the two tests**, but a fault's fix as goal 3 allows. No assertion on wall time.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines:
- the base;
- each failure's cause: a stale test (its assumption) or a fault (its trace);
- the fix;
- the timings;
- the checks;
- your commit's hash.
