# Task M17-TR2: why vehicle and air tests fail at 32 frames a second, other than their ticks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.


**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Master has the switch to 32 frames a second, its tests re-timed, the infantry's new damage and attack phases (`systems/units.md > Infantry relationships`), the golden games re-recorded and the infantry's start jitter (off in tests). Seed your build cache, then run group 1's tests as they fail now, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3131067560df867c/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_air airfield -- --ignored 2>&1 | grep -E '^test |panicked|left|right|test result' -A3 | head -60`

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

## Goals, in this order (one commit of your own, `M17-TR2: <what you fixed>`, amended after each group)
1. Each group: its cause and class; the fix and its tests where the class is yours to fix.
2. **The checks**, once each at the end: every target your fixes touch, whole (`cargo test --workspace --test <target> --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`; `sim_air`, `sim_syndicate`, `sim_construction` and whatever your fix touches), and `cargo test --workspace --lib --no-fail-fast` when the sim's code changed (its golden test fails: the goldens' phase's); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Another agent finishes the infantry's turn in place in its own worktree (`crates/sim/src/movement/`, `mover.rs`, the stride and crowd tests): its fixes don't touch vehicles or aircraft; a golden your fix moves is re-recorded later, not by you. Edit no test outside your groups but those your fix moves. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
Your one commit on top of your base, its message ending with:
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
