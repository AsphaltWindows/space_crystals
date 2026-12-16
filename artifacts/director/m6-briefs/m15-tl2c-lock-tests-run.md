# Task M15-TL2c: the turret keeps its lock through the back-off: run its tests, the Assault Bike's, the full run (finishing M15-TL2)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick 6be39c499 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3589dc995bb154f8/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange` (on an explicit Attack whose target is inside the weapon's MinRange, a unit that can move backs off to MinRange + 1 grid unit, never beyond Range, then attacks); `systems/controls/commands.md > TurretCommandState > When a lock ends`: a base backing off from its Attack's target is still engaging it, so **the turret keeps its lock on that target through the back-off**, can't fire while the target is inside MinRange, fires the moment the unit is clear, and ignores other enemies passing through its arc meanwhile.

## What is done (commit `6be39c499`, WIP; the lock's code builds; the tests below not yet compiled)
- **The lock**: `orders/engage.rs` `backing_off_from(&ActiveOrder)` (an Attack's target while it backs off); `too_close` locks the turret on it as a back-off starts; `orders/run.rs` passes it to `turret::run(&mut unit, backs_off, world)`; `orders/turret.rs` `keeps` holds it. The back-off itself starts on time; a base that turns in place turns first, then drives.
- **Two tests written from probe readings, not yet compiled or run**, in `crates/sim/src/orders/turret/tests.rs`, with the helper `backing_off` (about 486): `an_attack_s_lock_is_kept_through_the_back_off_from_its_target_and_another_enemy_in_reach_is_ignored` (about 502: the walking scene and C, a Drone spawned at (40, 180) in tick 2 and sent east in tick 7; the probe: the back-off in ticks 29 to 74, C in reach about ticks 31 to 66, the first shot in tick 70 at 96.1 su) and `a_unit_whose_attack_s_target_is_inside_min_range_from_the_start_backs_off_its_turret_locked_on_it` (about 556: the turn in ticks 2 to 37 at 5° a tick, then 5 su a tick to (192, 320) in tick 59, the back-off over in tick 60; A clear and the first shot both in tick 46, then a shot every 4 ticks to tick 70).
- **The Assault Bike, probed** (its arc 40°; it can't turn on the spot): its target behind at (350, 400), the Bike at (400, 400) facing east: it backs off in ticks 2 to 20 driving straight on, its lock on A throughout, its turret at its arc's edge (20°) from tick 4; no shot in the back-off, though clear of MinRange from tick 9.

## Goal, in this order (amend the commit after each)
1. **The two tests**: `cargo test --workspace --lib orders::turret::`; fix what fails by the scene's facts, each tick checked by hand (if C's assert fails, move C's walk order, the tick-7 `order_at`, so that it crosses the arc in reach and beyond MinRange during the back-off).
2. **The Assault Bike's**, in `crates/sim/tests/assault_bike_min_range.rs`: the scene probed above, with C walking south from (680, 270) in tick 2 to cross its arc in about ticks 12 to 20: C never locked; A locked in every tick of the back-off; nothing fired in it; its doc saying that its 40° arc allows it no shot as it backs off.
2. **The rest**: the full run (below); each test the kept lock moves, its cause shown and its doc saying so; a failure the change doesn't explain is a fault: report it. The goldens: for each that moves, a check you drop before committing, printing the tick of each lock kept through a back-off; the golden's first such tick at or before the tick its harness names (and after the checkpoint before it); re-record (`SC_BLESS=1`); a script's assert that moves: a tick-exact one to its tick, its doc saying what happens then; an outcome that is its scenario's point kept by the least change of setup, one beside its point taking the new outcome, each with its reason; a game's end as its `VERSUS_END` doc says. The client's replays as the goldens.

## Checks, once each at the end
- the full run: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`;
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --test game playtest_docs`.

## Running beside you
**M15-CS1b** (the contact step: `movement/collide/contact.rs`, its tests). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the lock through the back-off, its tests and the goldens it moves.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-TL2: a unit backing off from an Attack's target inside MinRange keeps its turret's lock on it`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **How far it backs off**, **when it starts**, **the turn before it drives**, **an Attack Ground's back-off** (a later phase's), **the turret's scan otherwise**, **damage**, **the approach planner**, **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the tests (each, green or not, and what you moved in them); the tests and goldens the kept lock moved (each, why); the checks (each, green or not); any gap.
