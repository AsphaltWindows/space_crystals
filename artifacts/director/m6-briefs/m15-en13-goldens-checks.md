# Task M15-EN13: an idle unit making way steps out of the way; infantry ordered in together all go in: the goldens, the checks (the last of thirteen phases of M15-EN)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at its code) and build, in the background:
`git cherry-pick c607e1e89 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1886311bf2215ce6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- Entering: `systems/controls/commands.md > Enter`; `systems/mechanics/garrisoning.md` (Door, Entering); boarding: `systems/mechanics/carrying.md > Loading`.
- The stuck rule: `systems/controls/command_behaviors.md > MovingToLocation > Failure` (24 frames without getting closer, three re-route attempts after waits, then the walk fails).
- Infantry's movement: `systems/units.md > StrideMovement` (Rules: the turn by the fastest sequence, curve or turn in place); `systems/units.md > UnitCollision` (Collision Response, Ground Collision: making way, the push-apart).
- `systems/controls/behaviors.md > Core principle: predictable, not optimal`.
- The make-way sidestep: `systems/units.md > UnitCollision > Ground Collision`, Friendly yielding (one short sidestep out of the way; its distance and the yielder's side left open), Which side; Collision Response (a blocked move keeps the part along what blocks it); `systems/controls/command_behaviors.md > MovingToLocation > Occupied target location`.

## What is done (commit `c607e1e89`, WIP)
- **The make-way sidestep's spot** (`movement/yielding.rs`: `spot`, `slid`, `apply`'s `leaving` list, `sidestep`, `can_yield`): the candidates in order (the asked step on the mover's way's side, the step straight across, the asked step slid along what blocks it: tiles and units that wouldn't yield; then the other side's two), the last resort a bisection of the asked step, or of the step slid along the tiles alone; a spot clear of tiles and of every unit but those that would yield, a unit taking its own sidestep counted where it ends; out of the mover's goal box; a request passed on along a walker's way to its sidestep's end; a unit in a doorway never asked. Its lib tests (`movement::yielding`, 6) green.
- **Infantry ordered in together all go in**: the Bunker's and the Bastion's tests green; the two golden scripts restored (`gdo_bunker`: its four Peacekeepers ordered in one tick; `cults_bastion`: its Recruits ordered aboard in one tick, `DRIVE` at `BOARD + 120`).
- **The tests the rule moved**, each with its cause in its doc: the eject test (its gap bound 24), the portal test (as master's), the corridor test (`reach_inset`'s `no_room.rs`: the last Peacekeeper, pushed beyond its acquisition reach by a contact step in ticks 295 to 298, idle from 299), a request passed on (new), the soak (its eight-seed totals: the Hands 186 arrived and 81 failed, the Seekers 181 and 278; master's 175 and 100, 185 and 278).
- **The doc's make-way part** (`docs/architecture/movement-and-collision.md`), fmt and clippy clean, `design_citations` green.
- **The last full run**: only 10 goldens (`cults_altar`, `cults_bastion`, `cults_opening`, `cults_vs_syndicate`, `colonists_vs_gdo`, `gdo_bunker`, `gdo_labs`, `gdo_opening`, `syndicate_null_chamber`, `syndicate_vs_gdo`) and the client's `replay::golden_games_play_back_in_the_client` fail.

## Goal, in this order (amend the commit after each)
1. **The list**: `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moved).
2. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`: it cuts a whole run's later failures), then `grep -c FAILED` and `grep -c 'test result'` on it, and `grep FAILED` for the list. Only the goldens and the client's replay should fail. Any other failure: find why; one the rule explains (an idle unit making way, a request passed on, a step slid along a unit, units entering together), moved, checked by hand, its doc saying so; else report it.
3. **The goldens**: `cargo test --workspace --test sim_golden 2>&1 | grep -E 'FAILED|first differ|diverg|tick' > target/goldens.txt` and read each golden's first differing tick from it; for each, check that an idle unit is asked to make way there (its sidestep's spot chosen by the rule: the candidates, the clear test, the goal box), that a request is passed on, a step slides along a unit, or infantry are entering a building or boarding together. Then re-record those (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`, or all at once with no name). The two scripts the first phase restored: `gdo_bunker` (its four Peacekeepers ordered in one tick at `ENTER`, `ATTACK` and `FALL`: all four inside) and `cults_bastion` (its Recruits ordered aboard in one tick, all aboard before `DRIVE`): their own asserts hold, read from their run. Then the client's replay test (`cargo test --workspace --test game replay`): green once the goldens are.
4. **The checks** below, the full run first.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` as in goal 2: no failure;
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs`.

## Running beside you
**M18-R1l** (Range from the attacker's centre, on top of your commit: `combat/`, `orders/`, `shape.rs`, `movement/stuck.rs`, the sim's tests but the goldens; it records no golden). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the goldens, the client's replay, the generated list and the checks.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-EN: an idle unit making way steps out of the way; infantry ordered in together all go in`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The rule's code** (`movement/yielding.rs`, `movement/stuck.rs`, the entering code): a failure it doesn't explain goes in your report; **the stuck rule's numbers**, **orders sent apart** in a test or a golden, **vehicles' and aircraft's movement**, **Range** (the other task's), **the client's code**, **the computer players**.
- **The goldens' causes**: a golden whose first difference has none of the causes above near it isn't re-recorded: it goes in your report, with its first differing tick.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the full run (the two counts; any non-golden failure, what you found); the goldens (how many re-recorded; the two restored scripts' asserts; any whose cause you couldn't find, by name, with its first differing tick); the client's replay; the checks (each, green or not); any gap.
