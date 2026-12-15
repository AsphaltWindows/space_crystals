# Task M15-PB2: pursuit braking: the halted case, the tests, the goldens, the docs (finishing M15-PB)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phase read the movement code and wrote the rule: you have its map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick 7ba181dbb && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab19665df3a718ec6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`/home/iv/dev/space_crystals/artifacts/designer/design/systems/controls/command_behaviors.md > AttackingObject > Algorithm`, step 4's **Pursuit braking** (about 10 lines at its line 90; read it). Its Verification, as tests: a Seeker attacking a target fleeing at half its speed follows it without ever stopping, the target staying in Range and the turret firing throughout (its speed may flicker); the same Seeker against a standing target stops near Range as before; infantry and the Hand of Heaven behave as today.

## What the earlier phase did (commit `7ba181dbb`, building clean, no test run)
- **The rule**: `crates/sim/src/orders/engage.rs`, `close_in` (about line 105, before the old stop): when the target is in Range and in the turret's arc, `*state.chasing` is set, `pursues` (about 178: a turret, neither a glider nor a hull-aimer) and `steers_at` (about 184: the goal is `MoveGoal::Object` on this target, Moving, `detour_end == 0`, on the path's last leg), it locks the turret and drives on (returns `Closing::InRange`, the chase move kept) unless `rests_in_arc` and `keeps_braking` (about 194) both hold; then it sets `Mover::brake` for the tick, but a unit at rest with its target standing falls through to today's halt (so goldens with standing targets don't move).
- **`keeps_braking`**: the unit's step if it braked this tick (`movement::braking_step`, `movement.rs` about 146, from each model's coast maths: `Drag::braking`, `Wheeled::braking`, `Tracked::braking`, `Model::braked`), the target's shape moved by `View::motion`, the gap compared with `max_range` less the margin.
- **The margin**: `max_speed × speed_factor × rules().tuning.orders.pursuit_margin_ticks` (`tuning/orders.rs`, `secs(0.0625)`).
- **The target's velocity**: `View::motion` (`orders/world.rs`) is the target's `Mover::velocity`, its step over the last tick (`Object::prev_pos` is reset before the behaviours run); zero for a unit just appeared and for non-units.
- **`Mover::brake`**: a new field (`mover.rs`, `#[serde(skip)]`, left out of the hash in `mover/hash.rs`); phase 5d takes it in `movement.rs` (`held || brakes`, about 335: it waits, then coasts, goal and path kept) and passes it to `crush::drives`.
- **`Unit::movement: Option<MovementAttrs>`** replaces `Unit::max_speed` (`orders/world.rs`), set in `orders/run.rs` from `movement_ref`; the tests' literals in `orders/tests.rs` and `orders/gather/tests.rs` updated.

## Goal, in this order (amend the commit after each)
1. **`Mover::brake` is transient**: check that it is set and consumed within one tick (cleared after phase 5d, or set afresh every tick), so a save between ticks never holds it and the hash stays whole; fix it if not.
2. **The halted case.** The design's check runs every tick while the target is in Range, not only on the approach; the Director's call "only while steering straight at the target" meant no thrust along a detour, not that a halted unit stays halted. Today a unit halted against a standing target (the fall-through) stays halted when the target starts to flee, until it leaves Range: the stop-start the rule removes. Make such a unit, its target in Range and moving, run the same check, and when it fails set off toward the target as the out-of-range case does, its turret firing; the next tick it is a chaser on its approach. **Only when its way is straight**: if the move it would set off on is a detour or has more than one leg, it stays halted as today; **never alternating** between setting off and halting from one tick to the next (the earlier phase flagged this risk for a pursuer on a detour, unchecked). A unit halted against a standing target keeps today's halt.
3. **The margin's mark**: the question it cites is answered; write it `Placeholder (the design's)` (no question number).
4. **Tests**, in a new `crates/sim/src/orders/tests/pursuit.rs` (or beside the existing engage tests: `grep -rln 'fn .*attack' crates/sim/src/orders/tests* | head -3`), on `ScenarioBuilder`/`TestSim`; `sim_mut` sets a target's `mover.speed_factor` to make it flee at half the chaser's top speed (the Seeker: FixedTurnRadius, its top speed 8 su a tick, deceleration 1, Range 4 GU). Each test checks every tick, not only the end:
   - a Seeker after a target fleeing at half its speed, from out of Range: once in Range, it never stops (its speed above zero every tick), the target in Range every tick, the turret firing throughout (shots counted against its cooldown);
   - the same Seeker halted against a standing target that then flees at half its speed: it sets off before the target leaves Range, which it never does;
   - a standing target: it stops within Range, a little inside it (at most the margin plus its braking distance);
   - a fleeing target that stops: the chaser coasts in and stops within Range;
   - a Raptor (it can't turn in place) and a hover (drag movement; `grep -n 'Drag {' crates/sim/src/defs -r | head -3` for one with a turret) after a fleeing target: they follow without stopping;
   - infantry (a Peacekeeper) and the Hand of Heaven after a fleeing target: as today (they stop in Range);
   - a pursuer whose way to its target bends round an obstacle: no alternation between setting off and halting (count its status changes);
   - a save and load in mid-chase plays on as without it (`grep -rn 'fn .*save.*load\|round_trip' crates/sim/src/testing | head -3`).
5. **The goldens**: run them; those with vehicles attacking a moving target are expected to move. **Prove each moved golden moves for this rule** (the first differing tick, and a vehicle attacking a moving target near it), then re-record those (find how: `grep -rn 'SC_BLESS\|BLESS' crates/sim/tests | head -3`). A golden with no such chase that moves is a fault: find it, don't re-record it.
6. **Docs**: the `close_in` doc comment and the module doc (`engage.rs` lines 1 to 70: each case of the approach), and `docs/architecture/` where AttackingObject's approach is described (`grep -rln 'close_in\|AttackingObject' docs/architecture | head -3`): pursuit braking, the margin, the target's last step, the halted case. Cite design locations; never quote them.
7. **The subject** without `WIP `: `M15-PB: pursuit braking: a turreted vehicle follows a fleeing target without stopping`.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs` (the new placeholder joins the list; commit the list);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- The Director's merge gates, and at most one other phase outside the movement and attack code (the soak's tests, or the client), one build at a time beside you.

## Commit
The cherry-picked commit is yours: amend it. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` kept in the subject, and report what is left, as a map for the next agent.

## Don't
- **Infantry, gliders, hull-aimers** (unchanged), **the defs** (`crates/sim/src/defs/`), **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the brake's lifetime; the halted case (how, and the straight-way test); the tests (each, green or not); the goldens (which moved, the proof, re-recorded); the docs; the checks (each, green or not); any gap.
