# Task M18-R2b9: round infantry, step 2 (cont.): the round sidestep's test, the doorway crowds rerun, and shots that never land

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phases' commit, seed your build cache from its worktree (built at its code, tests included) and build, in the background:
`git cherry-pick 3d9a65e93 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a886030158ed1d139/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
- `systems/units.md > Infantry by faction`: infantry Silhouettes are near-circles, LightInfantry 27 su across (radius 13.5), HeavyInfantry 41 su across (radius 20.5). Each infantry unit's design file gives its own (`grep -n -i 'silhouette' FILE`):
  - the Peacekeeper, Rocketman, Field Engineer and Drone Operator (`factions/gdo/units/`), and the Drone Operator's drone, 27 su (`drone_operator.md`);
  - the Recruit, Militant, Gunner and Disciple (`factions/cults/units/`);
  - the Agent, Guard and Grenadier (`factions/syndicate/units/`);
  - the Legionnaire in both forms, the Slinger in both forms (the Rifle form's Physical profile is the Missile form's) and the Psion (`factions/colonists/units/`).
  The design files are the list.
- The Director's call: a true circle.
- A round Silhouette is the same at every facing (`systems/units.md > UnitCollision > Silhouette Rotation`). Collision, crushing, range measurement and proximity use it (`systems/combat.md > AttackAttributes > Range Measurement`). Area damage (`systems/combat.md > AoEDamage`): a unit's damage share = Attack Damage × (unit overlap area / AoE area); effective armor = FullArmor × (unit overlap area / unit total area); the overlap fraction = unit overlap area / unit total area.

## What is done (commit `3d9a65e93`, WIP)
- **Done as in the earlier phases**: the defs, `Shape`, the measures, the ruleset and spawns. 17 kinds are round. The collision sees a circle, touching circles stand as touching boxes do, and yielding sizes its steps by circles (`Body::extent`).
- **A yield spot is checked along its way** (`movement/yielding.rs`):
  - `spot` (about 518) takes a spot only if its way is clear as well as its end.
  - `clear_of` (about 537) counts units as `fits` does: idle blockers where they stand, sidestepping units where their sidestep ends.
  - `way` (about 554) sweeps the unit's shape with `space::contact` (`Shape::swept_by` for circles). It applies to every candidate, to the partial step and to each axis leg of `slid` (about 602).
  - Lib test `a_round_unit_whose_first_step_passes_through_a_busy_units_circle_takes_another_spot`; `--lib yielding` passes.
  - `slid` returns None when both its legs are clear but the straight diagonal is blocked, which may drop a usable step. It is left as it is unless a crowd below needs it.
- **The contact step's width for a round body** is in (`collide/contact.rs` about 253, the arm `(None, Some(radius))`), with docs in `contact.rs` and on `StepAside::end` (`mover/aside.rs`). `collide/contact/tests.rs` has `walk_as(body, …)`, with `walk` a wrapper over it.
  - **Its test fails on its oblique case, and the fault is the test's**: `a_round_unit_steps_straight_sideways_by_its_diameter` (`contact/tests.rs` about 277). The step, (-10, 25.08), is 27 su long and square to the contact normal where the circles meet. The test compares it with the line from where the step started, (220, 300), but the unit starts the step before it reaches contact.
  - The last phase's fix: `centres = (blocker - Vec2::new(blocker.x - ((2.0 * radius).powi(2) - 100.0).sqrt(), from.y)).normalize()`, so the normal is taken where the circles meet.
- **Not rerun yet**: the go-round (`holding::entering::ejected_recruits_go_round_to_side_b_and_back_in`, which jammed units 10, 7 and 3 in a column against the wall) and the eject stream (`holding::eject::a_recruit_that_goes_in_during_the_stream_stays`). The old traces are in `target/r6_go.txt` and `target/r6_ej2.txt`.
- **Test-side, for a later phase** (don't fix these): the stasis case's and the doorway test's refused spawns; the doorway check tied to a square; the file of ten Recruits at 27 su (6.75 ticks a Recruit); the eject test's fixed wait; `movement_yield`'s missing objects; the tests' own `corners()` on a round target; the geometry pins.

## Goals, in this order (amend the commit after each; stop at the end of goal 3)
**A bug the circle exposes is fixed in the code**, with a test where none covers it. **A behaviour the design may not want** (a crowd that jams however the steps are chosen) goes in your report with its numbers; leave that test failing.
1. **The round sidestep's test**: take its oblique case's normal where the circles meet (the fix above, or your own if it is wrong), and run `cargo test --workspace --lib movement`.
2. **The doorway crowds rerun.** Run the go-round and the eject stream with `--nocapture`, and report what each does, with its ticks.
   - If the go-round still jams, trace it (temporary prints, removed after) and find the cause. Fix a bug the circle exposes; `slid`'s dropped step is one suspect. A crowd that jams however the steps are chosen is the design's: report it with its numbers.
   - A fixed wait that's now the only miss is the later phase's.
3. **Shots that never land**: `combat::phases::tests::damage_by_distance` (2: "it never hit"). Find the cause: a hit test against a circle, or a target refused at spawn. Fix it, or name it for the later phase if it is the test's layout.

## Checks, at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --lib movement`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M15-AP2b19** (the approach to a firing position: `crates/sim/src/orders/approach*`, `orders/engage.rs`, `mover.rs` around `Mover::way`, `mover/`, `movement/follow.rs`, `movement/wheeled.rs`, `movement.rs` around `stopping`, `paths/checks.rs`, `tests/approach.rs`). Yours is the collision (`movement/space*`, `movement/collide*`, `movement/scratch.rs`). If a fix of yours falls in one of their files, keep it small and name it in your report. The contact step's work (`movement/collide/contact.rs`) is parked: there, only goal 2's small change. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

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
At most 10 lines: the round sidestep's test; the go-round and the eject stream (each, with its ticks, and any cause found and fixed); the shots that never landed; the behaviours for the design, with their numbers; the checks.
