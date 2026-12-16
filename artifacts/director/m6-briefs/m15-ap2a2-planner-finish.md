# Task M15-AP2a2: the approach planner: build it, its tests green, a bound on its search, the start turn, its cost (finishing M15-AP2a)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the Range work's commit and the earlier phase's, seed your build cache from the earlier phase's worktree (built at the Range work's code) and build, in the background:
`git cherry-pick 631c98f0b dd94afece && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a26cca05d33f9118f/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`
The second commit, `WIP M15-AP2: the approach planner`, is yours: amend it. Never amend the Range commit.

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm` (4: Approach to a firing position: a unit whose turret's arc is less than a full turn plans the fastest way to a position and heading from which its target is in Range, beyond MinRange and within its arc, the end heading part of the plan; it needn't face the target squarely; turning in place is part of the same calculation; moving targets likewise, with Pursuit braking), `> Can't aim from where it stands` (the fallback); `systems/units.md > TurretAttributes` (the arc; within the arc means any part of the target's shape); `systems/combat.md > Range Measurement` (from the attacker's centre to the target's shape). The units: `factions/colonists/units/lancer.md`, `talon.md`, `demolisher.md`; `factions/syndicate/units/laser_battery.md` (mobile); `factions/cults/units/hand_of_heaven.md`. How it is planned, and its cost, are the Director's (below).

## What is done (the earlier phase's commit, WIP, never compiled)
- `crates/sim/src/orders/approach.rs` (declared `#[allow(dead_code)] mod approach;` at `orders.rs:48`): `plan(base: &Base, attack, turret, target: &Target, map, grid: &NavGrid, leash: Leash) -> Option<Plan>` (about line 95); `Plan` (81: `to`, `None` for a turn in place, else a tile's centre; `heading`, `turn`, `ticks`); `search()` (127; it also returns the tiles expanded; its loop about 184): the turn in place first, then one Dijkstra over the grid, no corner cutting, stopped once the cheapest drive left costs more than the best total; ties to the turn in place, then the lower tile index. `Base::of(&Unit)` for the next phase.
- `combat::turret::turn_into_arc` (`turret.rs:123`): the least base turn that brings part of the target into the arc, aiming `Combat::facing_tolerance` (1 degree) inside the arc's edge. `Leash::allows` is now `pub(super)` (`orders/aim.rs`); nav's `NEIGHBOURS` is `pub(crate)`, re-exported in `nav.rs`.
- `crates/sim/src/orders/approach/tests.rs`: seven tests (a Lancer turning in place, `expanded == 1`; a Laser Battery passing a Factory; a wall at x 20, y up to 44; a Seeker, which can't turn in place, with the Lancer's weapon; boxed in, `None` with `expanded <= 25`; a Hand of Heaven's MinRange; near against far, a 10x ratio) and `the_planner_s_cost` (about 199, `#[ignore]`, the grid built outside the timer). Their numbers were worked out by hand, not run.

## Goal, in this order (amend your commit after each; stop at the end of goal 5)
1. **Build**: fix what fails to compile. Read `approach.rs` and `tests.rs` in parts; nothing else whole.
2. **The tests green** (`cargo test --workspace --lib approach`): for a test that fails, work out by hand what the algorithm gives there. Where the planner is wrong, fix the planner; where the hand count was wrong, fix the number and say why in the test's doc. A bound moved to the value observed, without the reason, is not a fix.
3. **A bound**: `plan` takes the most its caller will pay, as `nav::Search::astar_within` does (a drive in ticks); past it, `None`, the search stopping there, so that a search for a target out of reach never covers the whole map. A test: a band beyond the bound gives `None`, expanding no more than the tiles within it.
4. **The start turn**: the turn from the unit's facing to its first step's direction counted in that drive's cost (seed the search's first steps with it: at its TurnRate for a base that turns in place; at its MaxSpeed over its MinimumTurnRadius for one that can't), so that of two band tiles the same drive away the one ahead wins. A test of it.
5. **The cost**: run `the_planner_s_cost` once (`cargo test --workspace --lib approach -- --ignored --nocapture`), with a case with no band within the bound added; the tile counts in the module doc's last paragraph, the figures in your report.

## Checks, once each at the end
- `cargo test --workspace --lib approach`: green;
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings` (the dead-code allowance written as the codebase writes them: `grep -rn 'expect(dead_code\|allow(dead_code' crates/sim/src | head -3`);
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M18-R1n** (the Range work's goldens and replays: `crates/sim/tests/golden/`, the client's recorded replays). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the planner module, its tests, and the small changes listed above.

## Commit
Your commit on top of the Range commit, `WIP M15-AP2: the approach planner`, amended as you go; keep `WIP ` (the next phase wires it in). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Wiring it in** (the next phase's: `close_in`, `aim.rs`, `turns_hull_to_aim`), **the goldens**, **pursuit braking**, **full-arc turrets and infantry**, **the client**, **the computer players**, **the Range commit** (never amend it).
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: what failed to build and what you fixed; each test (green; any number changed, and why); the bound and the start turn as built; the cost (tiles and microseconds per plan, by unit and distance, in the open, behind a wall, with no band within the bound); the checks; any gap.
