# Task M15-TL1: a turret's own lock is dropped inside MinRange: the tests (one phase)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the Range work's commit (Range and MinRange from the attacker's centre: on master soon), seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick d9c69a2ed && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1928d24d7ea669e6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`
Then make your own commit on top of it; never amend the Range commit.

## The design (cite locations, never quote)
`systems/controls/behaviors.md > TurretAutonomousScanning` (a target counts as within the arc when any part of it is; never one inside MinRange; an autonomous lock whose target comes inside MinRange is dropped and the turret scans again in that tick); `systems/controls/commands.md > TurretCommandState > When a lock ends`; `systems/controls/command_behaviors.md > AttackingObject` (Target inside MinRange: a lock the base holds while engaging backs off instead); `factions/syndicate/units/assault_bike.md`. The design's frame numbers are at 16 frames a second.

## What is built (no code change expected)
- `crates/sim/src/orders/turret.rs` `run` (about 23): a lock the base doesn't hold as its engaged target is kept only while `fireable` (about 60: seen, destructible, its domain, within Range and beyond MinRange by `World::within(.., Scan::Weapon, ..)`, within the arc by `combat::turret::in_arc` on the target's shape); else dropped, and `World::turret_pick` scans in the same tick. A lock the base holds (`Some(id) == engaged`: an Attack's target, what its idle auto-targeting acquired) is kept: its MinRange is the engagement's (back off).
- The lib tests beside it: `crates/sim/src/orders/turret/tests.rs` (the scan's order, the rotation from the turret, `a_turret_s_scan_skips_the_enemies_inside_its_min_range` about 161, the retention tests from about 189, a Move's scan, a Stop's): their helpers (`field`, `turret_unit`, `turret`, `toward`, `locked`, `shots`, `gap`).

## Goal, in this order (amend your commit after each)
1. **Lib tests** in `orders/turret/tests.rs`: (a) a turret unit on a Move whose own scan locked an enemy that then comes inside its MinRange (the enemy ordered to walk in): the lock dropped in the very tick the enemy's distance crosses MinRange, and in that tick the turret locks another valid enemy in its arc beyond MinRange, or nothing if there is none; (b) the same with the lock held by its base (an Attack on that enemy): kept, the base backing off as the engagement's rule has it (assert only that the lock stays and the unit moves away; its backing off has its own tests).
2. **An integration test with the real unit** (`factions/syndicate/units/assault_bike.md`), where the sim's Syndicate unit tests live (`grep -rln 'AssaultBike\|ASSAULT_BIKE' crates/sim/tests | head`): an Assault Bike driving on a Move past an enemy Bike that is inside its MinRange with part of it in its arc: it never locks that Bike, and it locks and fires on an enemy in its arc beyond MinRange; then that locked enemy driven inside its MinRange: dropped at once, the turret swinging to the other valid enemy. Each tick and distance it asserts checked by hand (Range and MinRange from the Bike's centre to the target's shape, `Shape::range_to`), its doc saying so.
3. **The checks** below.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`: no failures but three of the Range work's, being finished beside you (`sim_golden`'s `golden_syndicate_vs_gdo` and `golden_cults_vs_syndicate`, and the client's `replay::golden_games_play_back_in_the_client`); any other failure is yours to explain;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M18-R1p** (the Range work's last two golden games and its checks: `crates/sim/tests/golden/`). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the turret's tests above.

## Commit
One commit, `M15-TL1: a turret's own lock is dropped inside MinRange: the tests`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The code**: a test that fails on the code as built is a finding: report it with its trace, don't change the code. **The goldens**, **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the lib tests (each, green or not); the integration test (its scene, the ticks it asserts, green or not); any test failing on the code as built (its trace); the checks (each, green or not); any gap.
