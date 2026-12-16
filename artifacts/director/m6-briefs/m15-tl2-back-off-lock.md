# Task M15-TL2: a unit backs off from an Attack's target inside MinRange, its turret keeping the lock

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from the worktree the last phase was gated in (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa346924d69668a74/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange` (on an explicit Attack whose target is inside the weapon's MinRange, a unit that can move backs off to MinRange + 1 grid unit, never beyond Range, then attacks; one that can't move, or can't back off, gives the order up with its feedback); `systems/controls/commands.md > TurretCommandState > When a lock ends` (a turret keeps a lock while its base engages that target, or else while it can fire at it): a base that backs off from its Attack's target inside MinRange is still engaging it, so **the turret keeps its lock on that target through the back-off**, can't fire while the target is inside MinRange, fires the moment the unit is clear, and ignores other enemies passing through its arc meanwhile.

## What is wrong (found by the Director's last phase)
The lib test `an_attack_s_lock_is_kept_inside_min_range_and_the_base_backs_off` (`crates/sim/src/orders/turret/tests.rs`, `#[ignore]`d with its finding): a turret unit with an Attack on A, A walking inside its MinRange: in tick 29 (A 88 su off, inside) the base's engagement and the turret's lock both go to `None`, and **the unit never moves**, its order still Attack. A probe with A inside MinRange from the start: the unit backs off only **after about 35 ticks**, its lock `None` throughout. `orders::engage::too_close` (about 549) engages nothing while the unit backs off (its doc gives why: so that phase 5e doesn't aim at the target the moment it is in the band); the turret then drops the lock as inside MinRange (`orders/turret.rs` `run`, about 23; `fireable`, about 60).

## The map
- `crates/sim/src/orders/engage.rs`: `attack` (its call of `too_close`, about 460), `too_close` (549) and its doc (536 to 548), `back_off_spot`, `BackOff` (`back_off()`, `too_close`); `crates/sim/src/orders/attack_ground.rs` (about 92: the same rule for a location; keep it working).
- `crates/sim/src/orders/turret.rs` `run` and `fireable`; `crates/sim/src/combat.rs` `may_move`.
- Tests: `crates/sim/src/orders/turret/tests.rs` (the helpers `field`, `turret_unit`, `turret`, `toward`, `locked`, `shots`, `gap`); back-off tests elsewhere: `grep -rln 'TargetTooClose\|back_off\|backs off' crates/sim/tests | head`.

## Goal, in this order (amend your commit after each; stop at the end of goal 4)
1. **Why it doesn't move**: run the ignored test's scene with a throwaway print (the order's back-off state, `combat::may_move`, the mover's goal and status, each tick from 20 to 70), and the probe's (A inside MinRange from the start); find why no back-off starts in the first and why the second's starts about 35 ticks late. Fix it so the back-off starts in the first tick the attack sequence lets the unit move, as `too_close`'s doc says. Say the cause in your report.
2. **The lock**: the turret keeps its lock on the Attack's target while its base backs off from it, ignoring other enemies in its arc; phase 5e's aim unchanged (the reason the base engages nothing while backing off); the doc of the code that keeps it cites the two design locations above.
3. **The tests**: the ignored test un-ignored, renamed if need be, asserting the design: the unit backs off, the lock on A throughout, and it fires on A once it is clear, no farther than MinRange + 1 grid unit from its centre to A's edge; another enemy that passes through its arc beyond MinRange during the back-off never locked; the same with a real Assault Bike beside the existing `crates/sim/tests/assault_bike_min_range.rs` (its turret facing A as it backs off, firing on A the moment it is clear); the probe as a test (A inside MinRange from the start: the back-off's first tick, checked by hand from the attack sequence); the back-off of a unit without a turret and an Attack Ground's (existing tests) green.
4. **The rest**: the full run (below); each test the change moves, its cause (a back-off that starts sooner, or a lock kept) shown and its doc saying so; a failure the change doesn't explain is a fault: report it. The goldens: for each that moves, a check you drop before committing, printing the tick of each back-off that starts sooner or lock kept; the golden's first such tick at or before the tick its harness names (and after the checkpoint before it); re-record (`SC_BLESS=1`); a script's assert that moves: a tick-exact one to its tick, its doc saying what happens then; an outcome that is its scenario's point kept by the least change of setup, one beside its point taking the new outcome, each with its reason; a game's end as its `VERSUS_END` doc says. The client's replays as the goldens.

## Checks, once each at the end
- the full run: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`;
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --test game playtest_docs`.

## Running beside you
**M18-PB1** (damage by distance's point-blank: `combat/damage.rs`, `combat/phases.rs`, `shape.rs`, the Lancer's tests, the goldens it moves). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the back-off, the turret's lock during it, their tests and the goldens they move.

## Commit
One commit, `M15-TL2: a unit backs off from an Attack's target inside MinRange, its turret keeping the lock`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **How far it backs off**, **the turret's scan otherwise** (its MinRange rule as built), **damage by distance**, **the approach planner** (`orders/approach.rs`), **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the cause of the missing and the late back-off, and the fix; the lock as built; the tests (each, green or not); the tests and goldens the change moved (each, why); the checks (each, green or not); any gap.
