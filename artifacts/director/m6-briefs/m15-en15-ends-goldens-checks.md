# Task M15-EN15: an idle unit making way steps out of the way; infantry ordered in together all go in: the two games' ends, the goldens, the checks (the last of fifteen phases of M15-EN)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at its code) and build, in the background:
`git cherry-pick c607e1e89 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-acbb3d69e1dc2c542/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- Entering: `systems/controls/commands.md > Enter`; `systems/mechanics/garrisoning.md` (Door, Entering); boarding: `systems/mechanics/carrying.md > Loading`.
- The stuck rule: `systems/controls/command_behaviors.md > MovingToLocation > Failure` (24 frames without getting closer, three re-route attempts after waits, then the walk fails).
- Infantry's movement: `systems/units.md > StrideMovement` (Rules: the turn by the fastest sequence, curve or turn in place); `systems/units.md > UnitCollision` (Collision Response, Ground Collision: making way, the push-apart).
- `systems/controls/behaviors.md > Core principle: predictable, not optimal`.
- The make-way sidestep: `systems/units.md > UnitCollision > Ground Collision`, Friendly yielding (one short sidestep out of the way; its distance and the yielder's side left open), Which side; Collision Response (a blocked move keeps the part along what blocks it); `systems/controls/command_behaviors.md > MovingToLocation > Occupied target location`.

## What is done (commit `c607e1e89`, WIP; it builds; its goldens are master's)
- **The make-way sidestep's spot** (`movement/yielding.rs`: `spot`, `slid`, `apply`'s `leaving` list, `sidestep`, `can_yield`): the candidates in order (the asked step on the mover's way's side, the step straight across, the asked step slid along what blocks it: tiles and units that wouldn't yield; then the other side's two), the last resort a bisection of the asked step, or of the step slid along the tiles alone; a spot clear of tiles and of every unit but those that would yield, a unit taking its own sidestep counted where it ends; out of the mover's goal box; a request passed on along a walker's way to its sidestep's end; a unit in a doorway never asked. Its lib tests (`movement::yielding`, 6) green.
- **Infantry ordered in together all go in**: the Bunker's and the Bastion's tests green; the two golden scripts restored (`gdo_bunker`: its four Peacekeepers ordered in one tick; `cults_bastion`: its Recruits ordered aboard in one tick, `DRIVE` at `BOARD + 120`).
- **The tests the rule moved**, each with its cause in its doc: the eject test (its gap bound 24), the portal test (as master's), the corridor test (`reach_inset`'s `no_room.rs`: the last Peacekeeper, pushed beyond its acquisition reach by a contact step in ticks 295 to 298, idle from 299), a request passed on (new), the soak (its eight-seed totals: the Hands 186 arrived and 81 failed, the Seekers 181 and 278; master's 175 and 100, 185 and 278).
- **The doc's make-way part** (`docs/architecture/movement-and-collision.md`), fmt and clippy clean, `design_citations` green.
- **The last full run**: only 10 goldens (`cults_altar`, `cults_bastion`, `cults_opening`, `cults_vs_syndicate`, `colonists_vs_gdo`, `gdo_bunker`, `gdo_labs`, `gdo_opening`, `syndicate_null_chamber`, `syndicate_vs_gdo`) and the client's `replay::golden_games_play_back_in_the_client` fail.
- **The proof**: with master's sidestep put back at three places in `movement/yielding.rs` (a throwaway, never committed), 65 of the 67 goldens pass against master's recordings; only `gdo_bunker` and `cults_bastion` fail (their scripts order the units in one tick). So the rule alone moves the other 8: `cults_altar`, `cults_opening`, `cults_vs_syndicate`, `colonists_vs_gdo`, `gdo_labs`, `gdo_opening`, `syndicate_null_chamber`, `syndicate_vs_gdo`.
- **The two goldens whose asserts fail, traced: rule effects on a game's end.** Both first diverge at a request passed on (master's next unit creeps in repeated ~1 su sidesteps; the rule gives it one), and the fights shift by a few ticks:
  - `cults_vs_syndicate`: no attacker stops attacking the Tunnel; the Gunners take the turret at 2526 (master's 2514) and the Tunnel from 2537 (2529); master's Tunnel falls on the game's last tick, 2778, so here it still stands then (its real fall tick not measured);
  - `syndicate_vs_gdo`: player 1 (the Syndicate) is defeated at 3010, not 3024, as its first Tunnel falls: 8 Peacekeepers reach it in place of 7.
- **The Director's decision**: each game's end moves as its own doc comment says (`crates/sim/tests/golden/cults.rs` about 39 to 43, `crates/sim/tests/golden/syndicate.rs` about 37 to 41: a change that moves the end fails the game's `expect`; set `VERSUS_END` to the tick it names). Nothing else in a script changes.

## Goal, in this order (amend the commit after each)
1. **The two games' ends**: `syndicate_vs_gdo`'s `VERSUS_END` (`syndicate.rs` about 41) to 3010, its doc's tick and clock (3:09) with it; `cults_vs_syndicate`'s (`cults.rs` about 43): first find the tick its Tunnel falls: raise `VERSUS_END` for one run (to 3200), and the harness's check (`harness.rs` about 65: the game ended before its last tick) names the tick the game ended; set `VERSUS_END` to that tick, its doc's tick and clock with it. Each game's own asserts then hold (read from its run).
2. **The goldens**: re-record the 10 (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`): the 8 the proof shows the rule moves and `gdo_bunker`, `cults_bastion` (their scripts' asserts hold: all four Peacekeepers inside the Bunker; the Recruits aboard the Bastion before `DRIVE`); then the client's replay (`cargo test --workspace --test game replay`): green.
3. **The checks** below, the full run first.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED` (0) and `grep -c 'test result'`;
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --test game playtest_docs`.

## Running beside you
**M18-R1m** (Range from the attacker's centre, on top of this commit: `reach_inset/attack_behind_friends/no_room.rs`, the checks; it records no golden). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the two `VERSUS_END`s, the goldens, the client's replay.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-EN: an idle unit making way steps out of the way; infantry ordered in together all go in`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **A script's units, orders or asserts** (only the two `VERSUS_END`s and their docs); **the rule's code** (`movement/yielding.rs`); **orders sent apart**; **Range** (the other task's); **the client's code**; **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the two ends (the ticks; the games' asserts); the goldens re-recorded (how many; the two scripts' asserts); the client's replay; the checks (each, green or not; the full run's two counts); any gap.
