# Task M17-TR2c: a drag-only unit's approach a second; then why the Assault Bike stops beside a Drone at 32 frames a second

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Master has the switch to 32 frames a second, its tests re-timed and the golden games re-recorded. Take the work so far on the vehicles' and aircraft's tests at 32 (one commit, `WIP M17-TR2: …`, yours to amend for goal 1), seed your build cache from the last agent's worktree (built for that commit), then run the drag's lib tests, in the background:
`git cherry-pick 33fe0e010 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6b61e38ddd463591/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --lib movement::drag 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## What the commit you take has (checked)
- **A drag-only unit holds still at a frame's thrust**: `Drag::braking` (`crates/sim/src/movement/drag.rs`, about 279–297) holds a unit braking by drag alone still once a frame's thrust takes what the drag leaves (`creep_speed`, as `starting`, about 147, does): the hold-still placeholder of `systems/units.md > DragMovement` was a speed a tick, half a second's at 32. Its tests: `drag/tests.rs` (11 green), `airfield/braking.rs`, `airfield/assignment.rs`.
- **The slowed Shadebringer** (`crates/sim/tests/sludge/slow.rs`, about 66): parked, it lays its last disc again, up to the patches' spacing behind its rear, so backing up it reaches 1.5 su a tick before its centre is in the trail and brakes by its Deceleration to the slowed cap; the bound re-derived from that rule, the test un-ignored.
- **The Sparrow's chase** (`crates/sim/tests/cults_research/last_resort.rs`, about 180): the test's setup counted ticks (each spawn and give runs one); re-timed in seconds, un-ignored.
- `sim_air`, `sim_syndicate` and `sim_construction` green; the lib whole, the goldens, fmt and clippy not run.

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`): a behaviour holds the same seconds at 32. Read each group's design sections as you need them (cite them by location).

## What you do
The failures named below were seen before the infantry's new damage and attack phases: run each test first (`--ignored`, by name) and take what you see then, not what is written here.
Each test below was re-timed for 32 frames a second, still failed for a reason other than its ticks, and was ignored with what differs (its `#[ignore = "fails at 32 frames a second: ..."]`). For each group, find the cause in the sim (trace with prints in the test or a scratch test, never committed), and class it:
- **a value still at 16**: a bare tick count, speed a tick or factor a tick in the sim's code or defs where the design gives seconds (the rule: through `secs`, `per_sec`, `per_sec2`, as the switch converted the rest): convert it;
- **a per-tick rule whose effect a second depends on the tick's length**, where the design means a rate a second (a decay, a share or a chance a tick: `movement::share_a_tick` and `movement::creep_speed` are how the switch made two such rules hold a second): make it hold a second;
- **the finer step changing a marginal scene** (a tie broken the other way, a threshold crossed a tick sooner): re-derive the test's expectation from the rule, never loosen it, and un-ignore it;
- **a behaviour the design leaves open at 32**: a question for the design: describe it (what the rule says, what happens, the options) in your report; never decide it.
A fix in the sim's code is minimal and has its tests: un-ignore each test it fixes, and run every target the code touches (a fix moves other tests: re-derive each moved one from the rule, or report it).

## Your goals, in this order
1. **A drag-only unit's approach a second** (amend the commit you take; its subject `WIP M17-TR2: …` until goal 3's checks): `Drag::approach` (`drag.rs`, about 162) holds at `omni × PLANNED_BRAKE`, a tick's thrust: its final crawl before it lands is about 0.4 s longer at 32 than at 16. Make it a frame's thrust (`creep_speed`, as `starting` and `braking` do), with the landing reach in `drive` (about 218: `reached`, from the tick's thrust) it depends on; derive the drag tests in `drag/tests.rs` from the rule; run them and `sim_air` whole.
2. **An Assault Bike beside a Drone** (a new commit of your own on top, `M17-TR1: <what you fixed>`, amended as you go; never amend the first again once this one exists): (`crates/sim/tests/assault_bike_min_range.rs`, `an_assault_bike_never_locks_an_enemy_inside_its_min_range_and_drops_one_that_comes_inside`): the Bike stops beside the Drone NEAR from tick 12 to 76, where at 16 it veered round it (the vehicles' un-sticking: `systems/units.md > UnitCollision > Collision Response (Un-sticking)`).
The un-sticking is in `crates/sim/src/movement/drag.rs` and `crates/sim/src/movement/collide/turn.rs` (grep `stick`); the Bike's test is `crates/sim/tests/assault_bike_min_range.rs` (about 67, in the program `sim_combat`).
3. **The checks**, once each at the end: `sim_combat`, `sim_air`, `sim_syndicate` and `sim_construction` whole (`cargo test --workspace --test <target> --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`); `cargo test --workspace --lib --no-fail-fast` (its golden test may move: say so, don't re-bless it); `cargo test --workspace --test sim_golden --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (list the goldens that move: re-recorded later, not by you); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 columns.

Then: each subject without `WIP` if its goal and the checks are green (but the goldens), else with it; and report.

## Running beside you
Another agent finishes the infantry's turn in place in its own worktree (`crates/sim/src/movement/` stride, follow, separate and yielding code, `mover.rs`): it doesn't touch vehicles; the Director merges both. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
Two commits: the one you take, amended for goal 1, then yours for goal 2, amended as you go; each message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The sim's code beyond the fix**: a minimal fix in `crates/sim/src/`, as "What you do" says, is yours, with its tests; nothing else there. **The defs**, any number in them. **The goldens.** **Tests outside your group** but those your fix moves.
- **The design.** A gap goes in your report. No question numbers, change-entry numbers or phase names in code or comments: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.
- **The design's numbers**: each value keeps its seconds; never retune one to pass a test.

## Report
At most 12 lines: goal 1's change and the tests it moved; goal 2's cause and class, the fix and the tests it changed or un-ignored; the goldens that move; the checks; both commits' hashes; what is left.
