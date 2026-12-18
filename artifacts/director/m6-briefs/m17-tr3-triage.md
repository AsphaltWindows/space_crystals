# Task M17-TR3: why walkers' trip, crowd and path tests fail at 32 frames a second, other than their ticks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take the switch to 32 frames a second, gathered by the Director (thirteen commits: the switch, the values it missed and every test target re-timed; not yours, never amend them), seed your build cache and build, in the background:
`git cherry-pick bb9df48eb..d55920d8b && cp -a --reflink=always <SEED> target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`): a behaviour holds the same seconds at 32. Read each group's design sections as you need them (cite them by location).

## What you do
Each test below was re-timed for 32 frames a second, still failed for a reason other than its ticks, and was ignored with what differs (its `#[ignore = "fails at 32 frames a second: ..."]`). For each group, find the cause in the sim (trace with prints in the test or a scratch test, never committed), and class it:
- **a value still at 16**: a bare tick count, speed a tick or factor a tick in the sim's code or defs where the design gives seconds (the rule: through `secs`, `per_sec`, `per_sec2`, as the switch converted the rest): convert it;
- **a per-tick rule whose effect a second depends on the tick's length**, where the design means a rate a second (a decay, a share or a chance a tick: `movement::share_a_tick` and `movement::creep_speed` are how the switch made two such rules hold a second): make it hold a second;
- **the finer step changing a marginal scene** (a tie broken the other way, a threshold crossed a tick sooner): re-derive the test's expectation from the rule, never loosen it, and un-ignore it;
- **a behaviour the design leaves open at 32**: a question for the design: describe it (what the rule says, what happens, the options) in your report; never decide it.
A fix in the sim's code is minimal and has its tests: un-ignore each test it fixes, and run every target the code touches (a fix moves other tests: re-derive each moved one from the rule, or report it).

## Your groups, in this order
1. **A walker sent straight behind** (`systems/units.md > StrideMovement > Rules`, its turning; a question to the design is open on it, so decide nothing): at 32 a walker turns 45° a tick, and one sent behind turns part way in place, then walks the rest as a curve, since the curve arrives sooner (at 16 it turned on the spot). Ignored for it: `crates/sim/tests/stride*` (three), `crates/sim/tests/movement_collision/passing.rs`' corridor. **Measure the consequence** for the design's question: in your worktree, uncommitted, make a turn begun in place finish in place (the sequence chosen when a turn starts holds until the unit faces its way), run every test ignored at 32 in `sim_movement`, `sim_economy`, `sim_construction` and `sim_syndicate` (`cargo test --workspace --test <target> -- --ignored 2>&1 | grep -E '^test |test result'`, then the same without the change: compare), and report which pass only with it; then edit it back.
2. **Trips and crowds of walkers**, each against group 1's measure: `recruit_gathering/trips.rs` (a trip at a gap of 1 tile 54 ticks, 18.5 % under the formula, outside its 16 % band), `recruit_gathering/crowds.rs` (a gain of 0.6603 a Recruit, over the band's 0.66), `agent_gathering/jam.rs` (an Agent waits 2891 ticks, outside `WAITS`), `gathering_pass_through.rs`' two (9 and 8 loads a minute against at least 10), `gathering_soak.rs`' two (24 Drones give 28.99 a second against at least 31), `production/rally.rs` (the unit ends at the north wall, not the west), `popup/blocking.rs` (`it_waits_for_a_walker_crossing_it`: the walker 1.19 su off its line), `movement`'s `group_destinations` (a click's group converging) and `yielding` (a unit asked aside three times). For each: the turn of group 1, a value or a per-tick rule still at 16, the finer step changing a marginal scene, or another cause.
## Goals, in this order (one commit of your own, `M17-TR3: <what you fixed>`, amended after each group)
1. Each group: its cause and class; the fix and its tests where the class is yours to fix.
2. **The checks**, once each at the end: every target your fixes touch, whole (`cargo test --workspace --test <target> --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`; `sim_movement`, `sim_economy`, `sim_construction`, `sim_syndicate` and whatever your fix touches), and `cargo test --workspace --lib --no-fail-fast` when the sim's code changed (its golden test fails: the goldens' phase's); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
The goldens are re-recorded in other worktrees beside you, and your fixes land after them: a golden your fix moves is re-recorded later, not by you. Edit no test outside your groups but those your fix moves.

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
At most 16 lines: group 1's measure (each ignored test that passes only with a turn finished in place, and any that fails only with it); for each group, the cause, its class, and the fix (files, functions) or the question (the rule, what happens, the options); each test un-ignored, or still ignored and why; the checks, each green or not.
