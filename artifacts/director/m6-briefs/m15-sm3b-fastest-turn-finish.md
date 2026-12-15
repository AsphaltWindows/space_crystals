# Task M15-SM3b: infantry's fastest turn: the unordered moves walked, the tests, the goldens, the docs (finishing M15-SM3)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at nearly its code) and build, in the background:
`git cherry-pick 5a994656c && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a10c18162c67a3a68/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement > Rules` (Turning: standing or walking, a stride walker that changes direction takes the fastest sequence: it walks the curve, turning up to its TurnRate each frame then stepping, or it stops at once, turns in place without stepping and sets off with its stride at its first step; how fastest is found is ours) and (Unordered moves are walked too) and `> UnitCollision` (Friendly yielding; Units that already overlap > Idle units push apart): a StrideMovement unit's sidestep and its push-apart nudge are walked like any walk: it turns towards where it must go at its TurnRate, strides there, and ends facing that way. A yielding HoverVehicle keeps its behaviour. The design's frame numbers are at 16 frames a second.

## The map
- **The two moves**: `crates/sim/src/movement.rs` about 355 to 390: an idle unit that overlaps another moves off it (`separate::step`, `movement/separate.rs` about 33), and one asked to make way takes its sidestep (`yielding::sidestep`, `movement/yielding.rs` about 300), both at MaxSpeed times its speed factor with its facing kept; their doc comments carry `Placeholder (Q0275)` marks, the question now answered.
- **The stride's walk** (the pattern to follow): `stride::take(movement, mover)` (`movement/stride.rs`; called in `movement/follow.rs` about 189, and in `movement/doorway.rs` about 87 and 223, where a unit walks out of a doorway in strides, its last step trimmed to end where it comes clear); the turn walked as a curve (`follow.rs`' `walks_curve`; TurnRate 1440°/s, 90° a tick); `Mover::stride`, the phase, back to 0 when the unit stands (`movement::stand`, `Mover::stop`).
- **The turn today**: a stride walker always walks the curve (`movement/follow.rs` about 222 to 280: `walks_curve`, a local of `follow`, the turn before the step), from standing too, so a goal behind it costs a small loop.
- **Docs**: `docs/architecture/movement-and-collision.md` (the StrideMovement bullet, about 222: its sidestep and step off at MaxSpeed with the mark), `docs/playtest/placeholders.md` (generated).

## What is done (commit `5a994656c`, WIP, **never compiled**)
- `crates/sim/src/movement/stride.rs`: `Stride::step` calls `step_from(phase, speed_factor)` (about 61; the steps unchanged); `walks_curve` (about 112) decides between the curve (a rollout: each tick a turn of at most TurnRate, then the stride's step, until it heads at the waypoint; the rest at MaxSpeed times the speed factor) and a turn in place (the ticks its turn isn't done, then the whole distance at that speed; the tick its turn completes steps, as any tick that turns and steps does), ties to the curve, a rollout that turns a whole revolution without heading at the waypoint never arriving; `walk_to` (about 158), the tick's helper for the two unordered moves, not yet called (clippy fails until it is).
- `crates/sim/src/movement/follow.rs`: the phase saved before `stride::take` (about 189) and passed to `stride::walks_curve` (about 242); when the curve loses, the existing turn-in-place branch runs (`stand` puts the phase back to 0).
- **The design question Q0278 is open** (whether the turn's last tick steps; whether a walker ordered behind may curve at the 2 of 8 stride positions where that is quicker): the Director proceeds on what is built. Mark `walks_curve`'s doc comment `Placeholder (Q0278)` (allowed while the question is open), saying the two choices in a sentence, citing the design's location.

## Goal, in this order (amend the commit after each)
1. **Build** and fix what fails.
2. **The push-apart** (`movement/separate.rs` about 33; the earlier phase's edit there didn't apply: read the lines first): `separate::step` takes the unit's facing, whether it turned this tick, and its movement (its speed computed inside); it keeps its probe of four candidate ways; a StrideMovement unit walks (`stride::walk_to`) to the point where it comes clear (along the chosen axis, its position plus the clearance), its phase back to 0 once it no longer overlaps, its orientation turning towards the move when it turned; the `Placeholder (Q0275)` mark goes.
3. **The sidestep** (`movement/yielding.rs` about 303): `yielding::sidestep` takes the facing, whether it turned, and the movement; a StrideMovement unit walks to its sidestep's spot (`walk_to`), not moving while it turns in place; its phase back to 0 when the sidestep ends; the mark goes. Both callers in `movement.rs` (about 367 and 379) pass `&mut o.facing`, `&mut turned` and `movement`.
4. **Tests of the turn**: a standing Peacekeeper ordered to a point straight behind it turns on the spot (2 ticks at 16) and walks straight, with no loop; ordered slightly to its side, it walks off in a gentle curve; walking, ordered behind, it stops, turns in place and walks back; a path's sharp corner taken by whichever is quicker. `tests/stride.rs`' `a_u_turn_is_walked_as_a_small_loop` (about 82) pins the loop the rule removes from standing: it moves to the turn in place. Walking, the quicker sequence depends on the stride's position (for a walker ordered straight behind, the curve wins at 3/8 and 7/8 of its cycle): the walking test is at a position where the turn in place wins, and a second test pins the curve at one of those two.
5. **Tests of the moves**: a unit walked through a group of its own idle infantry: each one that makes way turns and takes the stride's steps aside (a Peacekeeper's 6.4, 6.4, 1.6, 1.6 su), never stepping sideways with its facing kept, and ends facing its move's way; a Recruit stopped overlapping another idle unit turns and walks off in strides until clear, ending facing its last move's way; a yielding HoverVehicle's move unchanged.
6. **The tests this moves**: `cargo test --workspace --no-fail-fast` to the end: a test that pinned a loop from standing, a glide or an about-turn's cost moves to what the rules give, checked by hand (the turn's ticks, the steps' sum), its doc comment saying so; a failure the rules don't explain is a fault: report it. **The gathering figures** (`factions/cults/economy.md > Economy check`; `grep -rln 'recruit_gathering\|agent_gathering' crates/sim/tests | head`): a lone Recruit at a 1-tile gap, the crowds (3 a patch, 5 on a 2-tile face, the 6 Recruits along a long side), the Syndicate Agents': report each before and after, against its target; the checks' placeholder band (16%) stays, never retune the Recruit; a test whose figure moves keeps its band.
7. **The goldens**: run them; any that moves (infantry turning in place, idle infantry making way or pushing apart): find which and why, then re-record it (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`) with the cause in your report.
8. **Docs**: the StrideMovement bullet (the turn by the fastest sequence; its sidestep and push-apart walked), `stride.rs`' module doc, `docs/playtest/placeholders.md` regenerated.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks);
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if the generated lists moved: `UPDATE_DOCS=1` and commit them).

## Running beside you
**M15-AP1c** (limited-arc turrets: `combat/turret.rs`, `combat/phases.rs`, `orders/`' turret callers, `orders/engage.rs`; it may move goldens where a turret unit attacks). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the stride walker's turn and its two unordered moves, their tests, the goldens they move and the docs above.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-SM3: infantry turn by the fastest sequence; they walk the make-way sidestep and the push-apart nudge`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Vehicles' yielding** (a HoverVehicle's sidestep stays), **the strides' rhythm** (`stride.rs`' steps and pattern), **the start jitter** (after the rate's switch), **infantry's shapes** (round, a later phase's), **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: what built and what you fixed; the two moves (how each is walked); the tests (each group, green or not; the moved ones, how many and why); the gathering figures (each before and after, against its target); the goldens (moved or not, which, why); the docs; the checks (each, green or not); any gap.
