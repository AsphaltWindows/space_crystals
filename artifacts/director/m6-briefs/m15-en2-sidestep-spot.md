# Task M15-EN2: infantry ordered in together all go in: the test that shows it, the make-way sidestep's spot, the two goldens (the second of three phases of M15-EN)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick c712390da && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab4fa8285cad295bc/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- Entering: `systems/controls/commands.md > Enter`; `systems/mechanics/garrisoning.md` (Door, Entering); boarding: `systems/mechanics/carrying.md > Loading`.
- The stuck rule: `systems/controls/command_behaviors.md > MovingToLocation > Failure` (24 frames without getting closer, three re-route attempts after waits, then the walk fails).
- Infantry's movement: `systems/units.md > StrideMovement` (Rules: the turn by the fastest sequence, curve or turn in place); `systems/units.md > UnitCollision` (Collision Response, Ground Collision: making way, the push-apart).
- `systems/controls/behaviors.md > Core principle: predictable, not optimal`.
- The make-way sidestep: `systems/units.md > UnitCollision > Ground Collision`, Friendly yielding (one short sidestep out of the way; its distance left open), Which side; `systems/controls/command_behaviors.md > MovingToLocation > Occupied target location`.

## What the last phase found (commit `c712390da`, WIP: a test and the two scripts, no code change)
- **The Bunker golden** (`crates/sim/tests/golden/bunker.rs`, its four Peacekeepers ordered in at `ENTER`, 420, the script restored): #5 goes in at 502 and #2 (shielded) at 598; **#3 and #4 end short of the door at 526**, their move `Arrived`, no re-route used: the occupied-target rule ends them (`movement/stuck.rs` `target_is_occupied`, through `after_move` about 215). The stuck rule's give-up never fires.
- **What jams them**: the golden's **idle Field Engineer** stands at (500, 384), on the door's stand spot. Asked to make way from tick 486 on, **each sidestep's spot lies inside the Bunker's wall** (`Sidestep::to`, fixed where it starts: (513.9, 364.4) at 486, again at 501, 509, 515, 523). Walked by `stride::walk_to` (`movement/yielding.rs` `sidestep`, about 312), it scrapes north along the wall, 19 su in 486 to 495, then 4 to 8 su each time; the straight sidestep before the last merge lost only the part into the wall, about 29 su the first time.
- Meanwhile **#4**, stuck from 499 at (473, 381) in a gap narrower than itself between the Engineer and #5, steps aside north (`step_aside`), away from the door (the side it is on: Which side), comes back, and ends `Arrived` at 525.
- **The test** `four_peacekeepers_side_by_side_ordered_in_together_all_go_in` (`crates/sim/tests/bunker/garrison.rs`, program `sim_gdo_colonists`), from the golden's spots (tiles (7, 8..11)): it **passes**, all four in at 71, 79, 87 and 96 (ordered at 2), as it lacks the Engineer.
- **The Bastion doesn't reproduce**: its riders board at 852, 858, 860 and 865, 52 to 65 ticks after `BOARD` (800); with `DRIVE` at `BOARD + 120` (restored) the golden's own asserts pass and only its hash differs. No Bastion test is needed.
- **The map**: `movement/yielding.rs` (`off_box` about 250, `clear_spot` about 269, `sidestep` about 312, `apply` about 383, `ask` about 163, `ask_ahead` about 203), `mover/sidestep.rs` (`Sidestep::new`), `movement/stride.rs` (`walk_to`).

## Goal, in this order (amend the commit after each; stop at the end of goal 4)
1. **The test shows the fault**: add the golden's idle Field Engineer where it stands (in the test's frame about (756, 704)) and its shielded Peacekeeper (shield raised at tick 2, as the golden's #2). It must fail as the golden does (two end short of the door). If it still passes, take more of the golden's setup until it fails, and say what was needed.
2. **The fix: a sidestep goes out of the way.** The make-way sidestep's spot is one the unit can stand on: clear of structures and impassable terrain, as well as of units (find what `clear_spot` and `off_box` check today). A side whose spot isn't clear gives way to the other side; with neither clear, the farthest clear point along its direction. Not by the stuck rule, the occupied-target rule, the side a moving unit steps aside to, or the orders' timing. Lib tests of the spot: an idle infantry unit beside a wall, asked to make way into it, steps to a clear spot and walks all of it; one with walls on both sides steps as far as it can. With the fix, the Bunker test is green (each one's tick measured; its bounds from the walk, checked by hand, its doc saying so). If two still end short of the door, trace the next cause and report it. `docs/architecture/movement-and-collision.md` (its make-way part) says how the spot is chosen.
3. **The two goldens**: re-record the Bunker's and the Bastion's (`SC_BLESS=1 cargo test --workspace --test sim_golden bunker`, then `cults_bastion`); their own asserts must pass.
4. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`: it cuts a whole run's later failures), then `grep -c FAILED` and `grep -c 'test result'` on it, and `grep FAILED` for the list. A failure outside the goldens: moved by the fix (checked by hand, its doc saying so) or a fault, reported. The goldens that move: list them by name, don't re-record them (the next phase does).

## Checks, once each at the end
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M18-R1c** (Range from the attacker's centre: `crates/sim/src/combat/`, most of `crates/sim/src/orders/`, `shape.rs`, their tests). Keep out of those but for `orders/enter.rs`. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the movement code, entering, their tests, the doc above and the two goldens.

## Commit
The cherry-picked commit is yours: amend it; its subject `M15-EN: an idle unit making way steps out of the way; infantry ordered in together all go in`, `WIP ` at its start until the goldens and checks are done (the next phase). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The stuck rule's numbers**, **orders sent apart** in a test or a golden, **a line ordered, a spot looked for or a unit held at the door**, **vehicles' and aircraft's movement**, **Range** (the other task's), **the client**, **the computer players**, **re-recording a golden** but the Bunker's and the Bastion's.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the test (what it needed to fail; its ticks after the fix); the fix (where, what); the lib tests of the spot; the doc; the two goldens (their asserts); the full run (the two counts; the goldens that move by name; any other failure and what you found); fmt and clippy; any gap.
