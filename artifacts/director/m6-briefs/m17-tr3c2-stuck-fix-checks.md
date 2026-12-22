# Task M17-TR3c2: a unit no longer borrows a blocker's progress from a later leg: the checks and the tests it moves

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Your base is master with two commits on top, neither yet on master: the turn in place's, then the fix's (WIP, the agent's before you; it becomes yours: amend it). Cherry-pick them one at a time, seed your build cache from the fix's worktree, and run the movement target, in the background:
`git cherry-pick 0d7d092f8 && git cherry-pick 2dcea497e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac85d7342eb1aee1c/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_movement --no-fail-fast 2>&1 | grep -E '^error|^test .* FAILED|test result' | head -20`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > MovingToLocation > Failure` (Stuck: a unit whose best remaining distance hasn't improved for its stuck time is stuck) and `> Occupied target location`. `core/scale.md > SimulationFrame`: 32 frames a second; every time in the design is in seconds.

## The fix (written, its unit test green)
`crates/sim/src/movement/stuck.rs`: `leg_began(mover)` (the tick the unit's leg began; none once it has had a counted repath); `shared_progress(blocker, mover)` takes over a leading blocker's progress only if the blocker's leg began no later than the waiter's last repath (or is unknown). `Body::leg_began` (`crates/sim/src/space/body.rs`, set in `scratch.rs`'s `body_of`; the test `Body` literals carry `leg_began: None`). Unit test: `a_unit_behind_one_on_a_later_leg_keeps_its_own_clock_and_is_stuck_in_its_stuck_time`. It ends a Recruit's endless loop at a patch (`recruit_gathering/crowds.rs`, about 96, ignored with its figures: middle 3.27 against end 3.57, under its placeholder bound, measured again with the Recruit's design values). It acts beyond that Recruit: in that test alone it refused a borrowed clock 1040 times and gave 9 occupied-target arrivals.

## Your goals, in this order (the fix's commit, amended after each)
1. **Whole targets**: `sim_movement`, `sim_economy`, `sim_syndicate`, `sim_construction`, `sim_combat` (`cargo test --workspace --test <target> --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`), then `cargo test --workspace --lib --no-fail-fast`. The golden games fail on your base (TT's; re-recorded later): never re-record one, and ignore their failures (`sim_golden`, the client's replay).
2. **Each test the fix moves** (it fails here and passes on the turn in place's commit alone): find what the fix changed in its scene (a unit found stuck sooner, an occupied-target arrival); a test that pins what the rule gives, re-derive it from the rule (its terms in the comment, never the run's value plus a margin); a test whose scene the fix makes wrong by the design, report it (the fix may have a fault). List every moved test in your report.
3. **The Agents' jam**: run `agent_gathering::jam` with `--ignored` (`crates/sim/tests/agent_gathering/jam.rs`, about 181: an Agent waited 2891 ticks, outside `WAITS`). Un-ignore it if it passes on the fix; else report what it shows.
4. **The `stuck_ticks` doc** (`crates/sim/src/tuning/movement.rs`): its time as the code has it, in seconds.
5. **The checks**: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters (the ignore line at `crowds.rs` about 96 is 157: shorten it, its two figures kept), no history words.

Then amend (no `WIP` if every target but the goldens is green) and report.

## Running beside you
Other agents work in their own worktrees: the Arena's Tunnels, and five walkers' tests on the turn in place's commit. Your cargo runs wait for the build lock while theirs run.

## Commit
Your one commit on top of the cherry-picked one, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Amend only your own commit, never the cherry-picked one. When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Code under test**: the fix is written; change it only where a moved test shows a fault in it (say so in your report), and the `stuck_ticks` doc. Not the turn in place's code (`Mover::turns_in_place`, `crates/sim/src/movement/stride.rs`), not `approach_point`. **The defs**, any number in them. **The goldens.** **Tests** but those the fix moves and the Agents' jam.
- **The design.** A gap goes in your report. No question numbers, change-entry numbers or phase names in code or comments, and no history words ("now", "was", "before", "no longer", "at 16"): cite design locations only, never quote. Comment lines at most 120 characters.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.
- **The design's numbers**: each value keeps its seconds; never retune one to pass a test, and never widen or re-pin a band.
- **Other tests ignored at 32**: the Recruits' figures (`recruit_gathering/trips.rs` about 23, `crowds.rs` about 39) wait for the Recruit's design values and are measured again then; the Drones' tests are another task.

## Report
At most 12 lines: each target's result; every moved test, its cause and what you did (re-derived, or reported); the Agents' jam; the doc; the checks; your commit's hash.
