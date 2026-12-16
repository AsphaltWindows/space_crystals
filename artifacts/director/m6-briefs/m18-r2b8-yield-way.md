# Task M18-R2b8: round infantry, step 2 (cont.): a yield spot checked along its way, and the contact step's width

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phases' commit, seed your build cache from its worktree (built at its code, tests included) and build, in the background:
`git cherry-pick a194357a1 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6b6a851f916af87f/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
- `systems/units.md > Infantry by faction`: infantry Silhouettes are near-circles, LightInfantry 27 su across (radius 13.5), HeavyInfantry 41 su across (radius 20.5). Each infantry unit's design file gives its own (`grep -n -i 'silhouette' FILE`):
  - the Peacekeeper, Rocketman, Field Engineer and Drone Operator (`factions/gdo/units/`), and the Drone Operator's drone, 27 su (`drone_operator.md`);
  - the Recruit, Militant, Gunner and Disciple (`factions/cults/units/`);
  - the Agent, Guard and Grenadier (`factions/syndicate/units/`);
  - the Legionnaire in both forms, the Slinger in both forms (the Rifle form's Physical profile is the Missile form's) and the Psion (`factions/colonists/units/`).
  The design files are the list.
- The Director's call: a true circle.
- A round Silhouette is the same at every facing (`systems/units.md > UnitCollision > Silhouette Rotation`). Collision, crushing, range measurement and proximity use it (`systems/combat.md > AttackAttributes > Range Measurement`). Area damage (`systems/combat.md > AoEDamage`): a unit's damage share = Attack Damage × (unit overlap area / AoE area); effective armor = FullArmor × (unit overlap area / unit total area); the overlap fraction = unit overlap area / unit total area.

## What is done (commit `a194357a1`, WIP)
- **Done as in the earlier phases**: the defs, `Shape`, the measures, the ruleset and spawns. 17 kinds are round. The collision sees a circle, and touching circles stand as touching boxes do.
- **Yielding sizes its steps by circles**:
  - `Body::extent(dir)` (`movement/space.rs` about 164) gives a round body's radius in every direction, and a box's extent otherwise.
  - `ask` (`yielding.rs` about 162, its lane about 195) and the lane search (`collide/lanes.rs` about 86) size their steps with it.
  - `Request::goal` is an `Option<Shape>` (`goal_of`, about 127); `spot`'s goal depth uses `depth_in` (about 138).
  - Lib test `a_round_unit_touching_a_round_mover_on_a_diagonal_steps_aside_by_the_circles` (`yielding/tests.rs`, at the end). `--lib yielding` passes, 7 of 7.
  - `make_way`, `clear_spot` and `off_box` (about 299) stay on boxes: they work on footprints, and the step they give still clears a circle.
- **The go-round jam, the last phase's reading of the trace** (`target/r6_go.txt`, which came with your cache, from tick 215):
  - Test: `holding::entering::ejected_recruits_go_round_to_side_b_and_back_in` (`tests/holding/entering.rs` about 100).
  - Unit 10 is asked aside by unit 11, and `spot` (`yielding.rs` about 515) picks the straight step south. Its end clears unit 7's sidestep end by 0.5 su, but the way there runs through 7's circle, and the sidestep (`world.shuffle`) moves along the axes.
  - So units 10, 7 and 3 jam in a column against the wall, redoing the same blocked sidesteps every few ticks.
- **The eject stream** (`holding::eject::a_recruit_that_goes_in_during_the_stream_stays`, `eject.rs` about 92) is likely the same: unit 8's yield step west is blocked by unit 9, which touches it on the diagonal.
- **Test-side, for a later phase** (don't fix these): the stasis case's and the doorway test's refused spawns; the doorway check tied to a square; the file of ten Recruits at 27 su (6.75 ticks a Recruit); the eject test's fixed wait; `movement_yield`'s missing objects; the tests' own `corners()` on a round target; the geometry pins.

## Goals, in this order (amend the commit after each; stop at the end of goal 2)
**A bug the circle exposes is fixed in the code**, with a test where none covers it. **A behaviour the design may not want** (a crowd that jams however the steps are chosen) goes in your report with its numbers; leave that test failing.
1. **A yield spot is checked along its way.**
   - `spot` takes a spot only if the way to it is clear, not just its end: the unit's shape swept from where it stands to the spot (`Shape::swept_by`) meets no other unit's shape. The same for the sidestep's move (`world.shuffle`), if it moves along the axes to a spot `spot` chose.
   - Add a lib test: a round unit asked aside, with a straight step whose end is clear but whose way crosses a third unit's circle; it takes another spot.
   - Rerun the go-round and the eject stream with `--nocapture`. Report what each does, with its ticks. A fixed wait that's now the only miss is the later phase's.
2. **The contact step's width for a round body**: in `collide/contact.rs` `sidestep` (its match at about 238), match on `(oriented, radius)` and add the arm `(None, Some(radius)) if along != ZERO => StepAside { along_y, to: pos[axis], end: Some(pos + along.normalize() * 2.0 * radius) }` (`Body.radius`, `space.rs` about 155 to 166). This is a small change in the file of the parked contact step: name it in your report. Add a lib test: a round unit's sidestep reaches its diameter along the face.

## Checks, at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --lib movement`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M15-AP2b18** (the approach to a firing position: `crates/sim/src/orders/approach*`, `orders/engage.rs`, `mover.rs` around `Mover::way`, `mover/`, `movement/follow.rs`, `movement/wheeled.rs`, `movement.rs` around `stopping`, `paths/checks.rs`, `tests/approach.rs`). Yours is the collision (`movement/space*`, `movement/collide*`, `movement/scratch.rs`). If a fix of yours falls in one of their files, keep it small and name it in your report. The contact step's work (`movement/collide/contact.rs`) is parked: there, only goal 2's small change. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M18-R2b: the infantry round` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Re-record a golden** (a later phase), **respace a test's layout** (a later phase), **the client** beyond what compiling needs, **any number but the Silhouettes**, **the contact step's rules** (goal 2's width alone).
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the yield spot's way and what it cleared (the go-round, the eject stream, with their numbers); the contact step's width; the behaviours for the design, with their numbers; the checks.
