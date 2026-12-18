# Task M17-TR2b: why vehicle and air tests fail at 32 frames a second (the second part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.


**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take the work so far (one commit, yours to amend) and seed your build cache from the last agent's worktree; then run the drag's lib tests, in the background:
`git cherry-pick dac2d4c81 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af2e768e855e28a1d/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --lib movement::drag 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -40`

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

## Your groups, in this order
1. **A Hornet's thrust and drag a second** (`crates/sim/tests/airfield/`, the drift and braking tests; `a_destroyed_airfield_leaves_its_aircraft_unassigned`): at 32 a Hornet drifting to rest takes 102 ticks (3.2 s; 43 at 16, 2.7 s), and on its way home it reaches 0.4 su a tick by 0.625 s (1.0 at 16 by then). Both were re-timed past double to pass: find whether its drag (`v ← v × (1 − DragRatio)` a tick), its thrust or its turn holds the same a second at 32; if a rule a tick does not, make it hold a second (as `share_a_tick` does for the air push), then derive both tests' values from the rule.
2. **A slowed Shadebringer backing over its own trail** (`crates/sim/tests/sludge/slow.rs`, `the_shadebringer_is_slowed_backing_up_over_its_own_trail`): backing into its trail at its ReverseMaxSpeed of 1.5 su a tick, it moves 1.25 su in tick 225, above the slowed cap of 0.9.
3. **A Sparrow's chase** (`crates/sim/tests/cults_research/last_resort.rs`, `a_sparrow_catches_a_moving_aircraft_and_hits_air_only`): it catches the Pilgrim at (1527, 1166), not near (400, 975): its chase's turning or acceleration a second?

## What the commit has (group 1, done)
- **Cause**: the turn (`per_sec`), the thrust (`per_sec2`) and the drag a tick hold a second, and MaxSpeed is exact (a trace of the way home at 32 matched the rule tick for tick); the hold-still placeholder for a unit braking by drag alone (`systems/units.md > DragMovement`) was a speed limit a tick (Omni over F), half as much a second at 32: the drift's 102 ticks.
- **Fix** (a per-tick rule made to hold a second): `Drag::braking` (`crates/sim/src/movement/drag.rs`, about 279) holds a drag-only unit still once a frame's thrust would take what the drag leaves, through `creep_speed` on forward and omni as `starting` does; units braking with their thrust unchanged; the module's docs (43–47) and `coast`'s doc follow.
- **Tests**, derived from the rule: `drag/tests.rs`' `an_air_hovercraft_drifts_to_rest_by_drag_alone` 87 ticks (101 before); `airfield/braking.rs` 88 ticks (2.75 s); `airfield/assignment.rs`' `a_destroyed_airfield…`: its check at 0.625 s was marginal (the forward thrust starts after about a quarter turn, 0.69 s after the Rebase, and the omni thrust alone tops out at 16 su/s): now `secs(0.75)`, the speed past `per_sec(16.0)`. The 15 `sim_air` airfield tests green; the lib's drag tests not run yet (your first command).
- **Not changed, by the finer step**: the drag's keep a second, 0.185 at 16 and 0.194 at 32 (a drift of 81 su becomes 85.5); holding it as `share_a_tick` does would break MaxSpeed = (Omni + Forward) / DragRatio unless every thrust a tick changed too: keep.

## Your goals, in this order (amend your commit after each)
1. **Group 1 checked**: the lib's drag tests green (a failure: re-derive from the rule, or the fix's fault).
2. **Group 2**: `crates/sim/tests/sludge/slow.rs:71`, `the_shadebringer_is_slowed_backing_up_over_its_own_trail` (its ignore note: the slow doesn't cap the speed at once, 1.25 su a tick against a cap of 0.9 at tick 225): run it `--ignored` by name; its cause, class and fix as the classes above say.
3. **Group 3**: `crates/sim/tests/cults_research/last_resort.rs:184`, `a_sparrow_catches_a_moving_aircraft_and_hits_air_only`: the same; check whether the chase's turn or acceleration is still at 16.
4. **The checks**, once each at the end: `sim_air`, `sim_syndicate`, `sim_construction` whole (`--no-fail-fast`), `cargo test --workspace --lib --no-fail-fast` (its golden test may move with a Hornet coasting to rest: say so, don't re-bless it), `cargo test --workspace --test sim_golden --no-fail-fast` (list the goldens that move: they are re-recorded later, not by you), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, comment lines at most 120 columns.
5. **If your context allows, else report it**: a drag-only unit's approach still lands at a tick's thrust (`Drag::approach`, `braking_approach` with `hold = omni × PLANNED_BRAKE`): its final crawl before landing is about 0.4 s longer at 32. Make it hold a second as goal 1's fix does, with the landing reach in `drive` it depends on, and its tests derived.

Then amend: the subject `M17-TR2: …` without `WIP` if goals 1 to 4 are green, else with it; and report.

## Running beside you
Another agent finishes the infantry's turn in place in its own worktree (`crates/sim/src/movement/`, `mover.rs`, the stride and crowd tests): its fixes don't touch vehicles or aircraft; a golden your fix moves is re-recorded later, not by you. Edit no test outside your groups but those your fix moves. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
Your one commit: the one you take (`WIP M17-TR2: …`), amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Code under test**: your target's test files are yours; nothing under `crates/*/src/` is. **The defs**, any number in them. **The goldens.** **Tests outside your list.**
- **The design.** A gap goes in your report. No question numbers, change-entry numbers or phase names in code or comments: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.
- **The design's numbers**: each value keeps its seconds; never retune one to pass a test.

## Report
At most 14 lines: for each group, the cause, its class, and the fix (files, functions) or the question (the rule, what happens, the options); each test un-ignored, or still ignored and why; the checks, each green or not.
