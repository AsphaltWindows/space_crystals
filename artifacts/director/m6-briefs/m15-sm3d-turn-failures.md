# Task M15-SM3d: infantry's fastest turn: two failing tests to explain and settle (the fourth of five phases of M15-SM3)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last one's worktree (built at its code) and build, in the background:
`git cherry-pick 821364faf && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad673cbd88e5ecf68/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement > Rules` (Turning: standing or walking, a stride walker that changes direction takes the fastest sequence: it walks the curve, turning up to its TurnRate each frame then stepping, or it stops at once, turns in place without stepping and sets off with its stride at its first step; how fastest is found is ours) and (Unordered moves are walked too) and `> UnitCollision` (Friendly yielding; Units that already overlap > Idle units push apart): a StrideMovement unit's sidestep and its push-apart nudge are walked like any walk: it turns towards where it must go at its TurnRate, strides there, and ends facing that way. A yielding HoverVehicle keeps its behaviour. The design's frame numbers are at 16 frames a second.

## What is done (commit `821364faf`, WIP)
- **The fastest turn**: `movement/stride.rs` (`walks_curve` about 116, marked `Placeholder (Q0278)`; `walk_to` about 162), `movement/follow.rs` (about 186 to 250).
- **The two unordered moves walked**: `separate::step` (`movement/separate.rs` about 39; `overlapping` about 116) and `yielding::sidestep` (`movement/yielding.rs` about 307; `apply` about 374, `can_yield` about 82, `ask` about 127, `ask_ahead` about 187); `Sidestep::new` (`mover/sidestep.rs` about 30: its ticks from the distance over the speed, plus a tuning's slack).
- **`sim_movement`: 169 green, 2 failing** (below). The tests moved and the new turn tests are in `tests/stride.rs` (helpers `facing` and `walk_to_arrival` about 82), `movement_collision/passing.rs`, `movement_separate.rs`, `movement_yield/yielding.rs`.

## Goal, in this order (amend the commit after each; stop at the end of goal 3)
1. **The sharp corner**: `a_path_s_sharp_corner_is_taken_by_the_quicker_sequence` (the end of `tests/stride.rs`, map `WALL_END`): its x = 156 case passes; its x = 146 case finds the unit, after tick 131, at (664.41, 102.39) heading for the goal (650, 230), the corner (672, 96) dropped 7.59 su from it (its step 6.39), where `follow`'s within-a-step rule (`follow.rs` about 192) would keep it. A likely cause is an existing rule: the staggered check of phase 5c that moves the steering waypoint on to the farthest one in sight (`follow.rs` about 121's doc; find it). Confirm the cause. If it is that rule (or another existing one), keep the rule: test the corner where nothing else moves the waypoint (a lib test in `src/movement/tests.rs` on a hand-made path, `walking(path)` about 14, if the tick it calls runs `follow` alone), each case's stride phase at the corner and its two sequences' arrival times in its doc, one where the curve wins and one where the turn in place does; the integration test goes or keeps only what holds by the rules. If it is a fault of the new turn's code, fix it.
2. **The crowd**: `movement_crowds.rs` about 135 (`eighteen_walk_through_eighteen_idle`): the farthest shove is 120 su against its bound of 96 (unit 24; unit 30 83 su, unit 22 70). Trace unit 24 tick by tick with a temporary probe (removed before you commit): each request made to it (the tick, the asker, the direction, the distance, the depth, granted or refused), each sidestep (its start and end tick, position, distance left, ticks left; each tick's `walk_to` step and where it got to), and every other move of it (the push-apart, others' shuffles). Then add up how far each mechanism moved it. Leads: requests granted one after another as each sidestep ends (a turn in place delays its first step, so the walkers come closer and ask again); the spot `pos + dir * left` drifting sideways when a step is taken off the direction; the push-apart walking to a spot that moves on each tick while it still overlaps. If the cause is a fault of the new moves, fix it there and say how; if it is what the rules give, move the bound, its doc giving the cause and the numbers. Report which.
3. **`TestSim::face`'s doc** (`crates/sim/src/testing.rs` about 255) still says a walker sent the other way walks its U-turn as a small loop: say what it does now (from standing, an about-turn is turned in place; walking, by the quicker sequence). `yielding::sidestep`'s `#[allow(clippy::too_many_arguments)]`: `#[expect(clippy::too_many_arguments, reason = "...")]` as `movement.rs` has them.

## Checks, once each at the end
- `cargo test --workspace --test sim_movement` and `cargo test --workspace --lib movement::` (first among the checks);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M15-AP1e** (limited-arc turrets: a failing test, a golden's scenario) or the Director's merge of it, then **M18-R1** (Range measured from the centre: `combat/`, `orders/`). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the stride walker's turn and its two unordered moves, and their tests in `sim_movement` and the lib.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-SM3: infantry turn by the fastest sequence; they walk the make-way sidestep and the push-apart nudge` (the last phase writes the moves' tests, runs everything, and does the goldens and the docs). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Vehicles' yielding** (a HoverVehicle's sidestep stays), **the strides' rhythm** (`stride.rs`' steps and pattern), **the start jitter** (after the rate's switch), **infantry's shapes** (round, a later phase's), **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the corner (the cause; what the test is now, each case's phase and result); the crowd (the cause, each mechanism's share of unit 24's 120 su; fixed, and how, or the bound moved, to what and why); the doc; the checks (each, green or not); any gap.
