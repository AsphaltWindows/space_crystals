# Task M15-TL2b: the turret keeps its lock through the back-off: the tests and the checks (finishing M15-TL2)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick 883695a9a && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aaf26f1fe46268897/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange` (on an explicit Attack whose target is inside the weapon's MinRange, a unit that can move backs off to MinRange + 1 grid unit, never beyond Range, then attacks); `systems/controls/commands.md > TurretCommandState > When a lock ends`: a base backing off from its Attack's target is still engaging it, so **the turret keeps its lock on that target through the back-off**, can't fire while the target is inside MinRange, fires the moment the unit is clear, and ignores other enemies passing through its arc meanwhile.

## What is done (commit `883695a9a`, WIP; it builds; the 11 lib tests of `orders::turret` were green before it)
- **The cause the earlier phase was sent to find is none**: the back-off starts on time. In the walking scene it starts in tick 29 (A 92.6 su off at tick 28's end); with A inside MinRange from the start, in tick 2, the order's first tick, its goal (192, 320). The unit only seemed to stand: its base turns in place first (the test turret unit turns 5° a tick: about 162°, ticks 29 to 61; 180°, ticks 2 to 37), then drives (from tick 61, from tick 38). The ignored test failed only on its lock assert in tick 29.
- **The lock**: `orders/engage.rs` `backing_off_from(&ActiveOrder)` (about 514: an Attack's target while it backs off); `too_close` locks the turret on the target as a back-off starts (about 600; its doc about 553); `orders/run.rs` (about 113) passes it to `turret::run(&mut unit, backs_off, world)`; `orders/turret.rs`: `keeps` holds `Some(id) == backs_off`, its doc citing both design locations. Phase 5e unchanged: the base engages nothing while it backs off.

## Goal, in this order (amend the commit after each)
1. **The tests**, in `crates/sim/src/orders/turret/tests.rs` (the ignored test at about 485; the helpers `field`, `turret_unit`, `turret`, `toward`, `locked`, `shots`, `gap`; the order's back-off read as `matches!(orders.current..state, Behaviour::Attack(s) if s.backing_off.is_some())`):
   - the ignored test un-ignored and renamed for what it shows, with an enemy C added that walks through the arc in reach and beyond MinRange only during the back-off (say east along y = 180 from x = 40): the lock on A from the back-off's first tick (the first that sees A inside MinRange) and every tick through it; C never locked; the unit ends farther from A than it stood; every shot at A from beyond MinRange; the first after the back-off at most MinRange + 1 grid unit from its centre to A's edge;
   - with A, a standing Drone, inside MinRange from the start (52 su off, at (370, 320)): the back-off from the order's first tick, the lock on A from then, the base turning in place and then driving, A clear in the tick the gap passes MinRange, the first shot when the attack sequence allows it after that, each tick checked by hand;
   - an Assault Bike beside `crates/sim/tests/assault_bike_min_range.rs` (its arc 40°; it can't turn on the spot): probe first what its turret does as it backs off from an Attack's target inside its MinRange; assert the design (its turret on the target through the back-off, firing on it the moment it is clear, another enemy crossing its arc ignored) as far as its arc lets it, and say in the test's doc what its arc allows.
2. **The rest**: the full run (below); each test the kept lock moves, its cause shown and its doc saying so; a failure the change doesn't explain is a fault: report it. The goldens: for each that moves, a check you drop before committing, printing the tick of each lock kept through a back-off; the golden's first such tick at or before the tick its harness names (and after the checkpoint before it); re-record (`SC_BLESS=1`); a script's assert that moves: a tick-exact one to its tick, its doc saying what happens then; an outcome that is its scenario's point kept by the least change of setup, one beside its point taking the new outcome, each with its reason; a game's end as its `VERSUS_END` doc says. The client's replays as the goldens.

## Checks, once each at the end
- the full run: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`;
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --test game playtest_docs`.

## Running beside you
**M15-CS1** (the contact step: `movement/collide/contact.rs`, its tests and the goldens it moves). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the lock through the back-off, its tests and the goldens it moves.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-TL2: a unit backing off from an Attack's target inside MinRange keeps its turret's lock on it`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **How far it backs off**, **when it starts**, **the turn before it drives**, **an Attack Ground's back-off** (a design question is open on it: leave it as built), **the turret's scan otherwise**, **damage**, **the approach planner**, **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the tests (each, green or not, and what the Assault Bike's arc allows); the tests and goldens the kept lock moved (each, why); the checks (each, green or not); any gap.
