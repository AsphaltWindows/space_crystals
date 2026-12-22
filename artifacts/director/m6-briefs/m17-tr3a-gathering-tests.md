# Task M17-TR3a: why the gathering tests fail at 32 frames a second, other than their ticks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Your base is master with the turn in place's commit on top (not yet on master): cherry-pick it, seed your build cache from the worktree it was built in, and build, in the background:
`git cherry-pick 0d7d092f8 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac0027370c4be39ec/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`): a behaviour holds the same seconds at 32. Your base has the walkers' turn by the fastest sequence with a turn in place, once begun, finished in place (`systems/units.md > StrideMovement > Rules`, Turning; `Mover::turns_in_place`). A question to the design is open on whether a curve may become a turn in place partway (built: it may); if a test of yours turns on it, say so in your report. Read each group's design sections as you need them (cite them by location).

## What you do
Run each test first (`--ignored`, by name) and take what you see then, not what is written here.
Each test below was re-timed for 32 frames a second, still failed for a reason other than its ticks, and was ignored with what differs (its `#[ignore = "fails at 32 frames a second: ..."]`). For each group, find the cause in the sim (trace with prints in the test or a scratch test, never committed), and class it:
- **a value still at 16**: a bare tick count, speed a tick or factor a tick in the sim's code or defs where the design gives seconds (the rule: through `secs`, `per_sec`, `per_sec2`, as the switch converted the rest): convert it;
- **a per-tick rule whose effect a second depends on the tick's length**, where the design means a rate a second (a decay, a share or a chance a tick: `movement::share_a_tick` and `movement::creep_speed` are how the switch made two such rules hold a second): make it hold a second;
- **the finer step changing a marginal scene** (a tie broken the other way, a threshold crossed a tick sooner): re-derive the test's expectation from the rule, never loosen it, and un-ignore it;
- **a behaviour the design leaves open at 32**: a question for the design: describe it (what the rule says, what happens, the options) in your report; never decide it.
A fix in the sim's code is minimal and has its tests: un-ignore each test it fixes, and run every target the code touches (a fix moves other tests: re-derive each moved one from the rule, or report it).

## Your groups, in this order
1. **A Recruit's loop at a patch** (`crates/sim/tests/recruit_gathering/crowds.rs`, about 96, `three_recruits_on_a_long_sides_middle_patch_keep_up_with_a_short_sides_end`): a Recruit loops round another one mining 11 su from its spot and never gets back in. A fault, not a figure: find where its going round (or its spot's choice) cycles, fix it minimally in the sim with a test of its own, and un-ignore the test if its bounds then hold (they are placeholders: what strides give).
2. **The Recruits' figures** (`factions/cults/economy.md > Economy check`; `crates/sim/tests/recruit_gathering/trips.rs` about 23: a trip at a gap of 1 tile 54 ticks, 18.5% under the formula, outside its 16% band; `crowds.rs` about 39: the gain of a Storage a tile closer 0.6603 per Recruit with four, over the band's 0.66). Their bands are placeholders pinned to what strides give, and the design asks for the figures to be measured again and reported. For each, trace where the trip's time goes (the legs, the turns at each end, the mining and unloading). A value or a rule still at 16: fix it. A figure the design's own rules move (the turn by the fastest sequence at 32): never re-pin or widen the band; report the figure with its cause, and leave the test ignored with the figure in its ignore line.
3. **The Agents and the Drones** (`crates/sim/tests/agent_gathering/jam.rs` about 181: an Agent waits 2891 ticks, outside `WAITS`; `crates/sim/tests/gathering_pass_through.rs` about 140 and 167: the Drone gets round a parked one 9 and 8 times in the minute, under the 10 asserted; `crates/sim/tests/gathering_soak.rs` about 235 and 257: 24 Drones give 28.99 a second, under the 31 asserted). Look first for one cause behind the Drones' three (a hover vehicle: its going round a parked one, its queue at a patch). Classes as above.

## Goals, in this order (one commit of your own on top of the cherry-picked one, `M17-TR3: <what you fixed>`, amended after each group)
1. Each group: its cause and class; the fix and its tests where the class is yours to fix.
2. **The checks**, once each at the end: every target your fixes touch, whole (`cargo test --workspace --test <target> --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`; `sim_economy`, `sim_syndicate`, `sim_movement` and whatever your fix touches), and `cargo test --workspace --lib --no-fail-fast` when the sim's code changed; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`. The golden games fail on your base (they are re-recorded later): never re-record one.

## Running beside you
Other agents work in their own worktrees: the Arena's placing, and the infantry's attack tests (on the same base as yours). Your cargo runs wait for the build lock while theirs run. Edit no test outside your groups but those your fix moves.

## Commit
Your one commit on top of the cherry-picked one, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Amend only your own commit, never the cherry-picked one. When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Code under test**: the sim's code is yours only for a cause classed as a value still at 16 or a per-tick rule, the fix minimal and with its tests. The turn in place (`Mover::turns_in_place`, `crates/sim/src/movement/stride.rs`) is not yours: a test that turns on it goes in your report. **The defs**, any number in them. **The goldens.** **Tests outside your groups** but those your fix moves.
- **The design.** A gap goes in your report. No question numbers, change-entry numbers or phase names in code or comments, and no history words ("now", "was", "before", "no longer", "at 16"): cite design locations only, never quote. Comment lines at most 120 characters.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.
- **The design's numbers**: each value keeps its seconds; never retune one to pass a test, and never widen or re-pin a band.

## Report
At most 14 lines: for each group, the cause, its class, and the fix (files, functions) or the figure for the design (the measure, where the time goes, the band); each test un-ignored, or still ignored and why; the checks, each green or not; your commit's hash.
