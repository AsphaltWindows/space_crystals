# Task M17-TR3d: why five gatherers' tests fail at 32 frames a second, other than their ticks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Your base is master with two commits on top, neither yet on master and neither yours: the turn in place's, then the stuck rule's fix. Cherry-pick them one at a time, seed your build cache from the fix's worktree, and build, in the background:
`git cherry-pick 0d7d092f8 && git cherry-pick 6694cf9ca && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ae0a16e10cfea77ba/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`): a behaviour holds the same seconds at 32. Your base has the walkers' turn by the fastest sequence with a turn in place, once begun, finished in place (`systems/units.md > StrideMovement > Rules`, Turning; `Mover::turns_in_place`). A question to the design is open on whether a curve may become a turn in place partway (built: it may); if a test of yours turns on it, say so in your report. Your base also has a fix to the stuck rule (`systems/controls/command_behaviors.md > MovingToLocation > Failure`): a unit waiting behind another keeps its own clock when the one ahead began a later leg (`crates/sim/src/movement/stuck.rs`, `shared_progress`, `leg_began`); its checks are green on every target. Read each test's design sections as you need them (cite them by location).

## What you do
Run each test first (`--ignored`, by name) and take what you see then, not what is written here.
Each test below was re-timed for 32 frames a second, still failed for a reason other than its ticks, and was ignored with what differs (its `#[ignore = "fails at 32 frames a second: ..."]`). For each test, find the cause in the sim (trace with prints in the test or a scratch test, never committed), and class it:
- **a value still at 16**: a bare tick count, speed a tick or factor a tick in the sim's code or defs where the design gives seconds (the rule: through `secs`, `per_sec`, `per_sec2`, as the switch converted the rest): convert it;
- **a per-tick rule whose effect a second depends on the tick's length**, where the design means a rate a second (a decay, a share or a chance a tick: `movement::share_a_tick` and `movement::creep_speed` are how the switch made two such rules hold a second): make it hold a second;
- **the finer step changing a marginal scene** (a tie broken the other way, a threshold crossed a tick sooner): re-derive the test's expectation from the rule, never loosen it, and un-ignore it;
- **a behaviour the design leaves open at 32**: a question for the design: describe it (what the rule says, what happens, the options) in your report; never decide it.
A fix in the sim's code is minimal and has its tests: un-ignore each test it fixes, and run every target the code touches (a fix moves other tests: re-derive each moved one from the rule, or report it).

## Your tests, in this order
1. **`crates/sim/tests/agent_gathering/jam.rs`** (about 181; `sim_syndicate`): the layout (sideways, 1 GU, 5 Agents) has an Agent wait 2215 ticks on your base (2891 without the stuck fix), outside `WAITS`. Its ignore line is stale (it says 2891, a history word and over 120 characters): whatever you find, rewrite it.
2. **`crates/sim/tests/gathering_pass_through.rs`** (`sim_economy`), two tests: about 140, `gathering_drones_go_around_an_idle_drone_parked_in_the_strip` (9 loads in the minute, under the 10 asserted), and about 167, `a_gathering_drone_bumps_into_an_idle_drone_parked_dead_in_its_way` (8 loads, under 10).
3. **`crates/sim/tests/gathering_soak.rs`** (`sim_economy`), two tests: about 235, `the_soak_of_24_drones_keeps_every_drone_delivering`, and about 257, `the_income_of_the_reference_field_grows_with_its_drones_up_to_saturation` (24 Drones give 28.99 a second, under the 31 asserted).
For each bound, find first where it comes from: a design figure (cite it), a derivation from the rule (its terms), or a measure at 16 frames a second (then it is the test's own figure: derive it from the rule at 32, or report what it rests on). A Drone that turns in place where it curved at 16 (`systems/units.md > StrideMovement > Rules`, Turning) makes a trip longer by the rule: that is a re-derivation, not a fault, once you have shown it (how many turns in place a trip, how long each).

## Goals, in this order (one commit of your own on top of the two cherry-picked, `M17-TR3d: <what you fixed>`, amended after each test)
1. Each test: its cause and class; the fix and its tests where the class is yours to fix.
2. **The checks**, once each at the end: every target your fixes touch, whole (`cargo test --workspace --test <target> --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`; `sim_movement`, `sim_syndicate`, `sim_construction`, `sim_economy` and whatever your fix touches), and `cargo test --workspace --lib --no-fail-fast` when the sim's code changed; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`. The golden games fail on your base (they are re-recorded later): never re-record one. Every target but the golden games is green on your base: a failure there is yours (re-derive it or report it).

## Running beside you
Other agents work in their own worktrees: the Arena's setup screen and its in-fight purchases, and three walkers' tests (on TT's commit too). Your cargo runs wait for the build lock while theirs run. Edit no test outside your five but those your fix moves.

## Commit
Your one commit on top of the two cherry-picked, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Amend only your own commit, never the first two. When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Code under test**: the sim's code is yours only for a cause classed as a value still at 16 or a per-tick rule, the fix minimal and with its tests. The turn in place (`Mover::turns_in_place`, `crates/sim/src/movement/stride.rs`) and the stuck fix (`crates/sim/src/movement/stuck.rs`) are not yours: a test that turns on either goes in your report. **The defs**, any number in them. **The goldens.** **Other tests** than your five, but those your fix moves.
- **The design.** A gap goes in your report. No question numbers, change-entry numbers or phase names in code or comments, and no history words ("now", "was", "before", "no longer", "at 16"): cite design locations only, never quote. Comment lines at most 120 characters.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.
- **The design's numbers**: each value keeps its seconds; never retune one to pass a test. A bound you change is derived from the rule (its terms in the comment), never the run's value plus a margin.

## Report
At most 14 lines: for each of your five tests, where its bound comes from, the cause, its class, and the fix (files, functions) or the question (the rule, what happens, the options); each test un-ignored, or still ignored and why (its ignore line rewritten); the checks, each green or not; your commit's hash.
