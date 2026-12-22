# Task M17-TR1b: the Assault Bike's min-range test re-timed at 32 frames a second

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take the work so far (one commit, `WIP M17-TR1: …`, yours to amend), seed your build cache from the last agent's worktree (its traces come with it, in `target/`), then run the test as it fails now, in the background:
`git cherry-pick b3dc38100 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a028ed3cec019041b/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_combat assault_bike_min_range -- --ignored 2>&1 | grep -E '^error|^test |panicked|left|right|test result' -A3 | head -30`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`): a behaviour holds the same seconds at 32. Read each group's design sections as you need them (cite them by location).

## What is known (checked by the last agent's traces)
- **The test**: `an_assault_bike_never_locks_an_enemy_inside_its_min_range_and_drops_one_that_comes_inside` (`crates/sim/tests/assault_bike_min_range.rs`: its doc about 52–65, its ignore about 67, the scene about 69–84, the loop and asserts about 87–126; in `sim_combat`), ignored and never re-timed: its ticks and its doc's distances are those of 16 frames a second; it fails at about 103 (BESIDE 473.4 su away at tick 46, where it expects 381 to 383).
- **Why the Bike is held at NEAR longer at 32 (the finer step, no fault)**: a vehicle probes one tick ahead at its approach speed (`movement/follow.rs` about 286 and 342): 6 su at 32 frames a second, 12 at 16, so the Bike's step aside starts 6 su later and it meets NEAR 2.1° into its veer (5.4° at 16). Its pressed creep (`movement/wheeled.rs` 219–260) holds the same per second at both rates, so it scrapes round NEAR until it has turned to −17°: pressed in ticks 13 to 79 at 32 (2.1 s), 6 to 32 at 16 (1.6 s); it gets free 0.44 s later. The design gives contact and a graze, no lookahead (`systems/units.md > UnitCollision`): the test is re-derived at 32, nothing in the sim changes.
- **The scene in seconds at 32**: the Bike's order at `secs(0.125)` (tick 4), BESIDE's at `secs(3.5)` (tick 112). BESIDE's gap 385.7 su at the end of tick 106 and 379.9 at the end of 107: the Bike locks it in tick 108. NEAR is inside the MinRange through tick 116 (99.2 su at 117). The drop and AHEAD's lock: in the trace `target/scratch_bike32.txt` (the same scene at 16: `target/scratch_bike16.txt`; `target/scratch_bike.txt` is an earlier, shorter run); grep it, never read it whole.

## Your goals, in this order (amend your commit after each)
1. **The test re-timed**: the orders in seconds as above; each tick and distance the test checks re-derived from the trace with its cause (the lock, the drop, AHEAD's lock, NEAR inside the MinRange); check that BESIDE still crosses ahead of the Bike (it is 0.44 s later than at 16): move BESIDE's order only if it no longer does, and say why. Its doc says what the Bike does at 32 (it scrapes round NEAR, held by its pressed creep, free about 2.1 s after it meets it) and each checked tick's cause. Un-ignore it; green.
2. **The checks**, once each at the end: `cargo test --workspace --test sim_combat --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (all green); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend: the subject `M17-TR1: the Assault Bike's min-range test re-timed at 32 frames a second` (no `WIP` if green); and report.

## Running beside you
Two agents work in their own worktrees: the infantry's turn in place, and golden games for the aircraft's drag. Neither touches this test. Your cargo runs wait for the lock while their builds run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit: the one you take, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Anything but this test** (the sim's code, any value, other tests, the goldens, the design).
- **Comments**: no question numbers, change-entry numbers, phase names or history words ("now", "was", "before", "no longer", "at 16"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the ticks the test checks, each with its cause; BESIDE's order moved or not; the checks; your commit's hash.
