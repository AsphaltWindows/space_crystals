# Task M18-R2b7: round infantry, step 2 (cont.): yielding sees circles, the contact step's width, and shots that never land

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phases' commit, seed your build cache from its worktree (built at its code, tests included) and build, in the background:
`git cherry-pick 113eb608d && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab8c76cd8a9690bbd/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
- `systems/units.md > Infantry by faction`: infantry Silhouettes are near-circles, LightInfantry 27 su across (radius 13.5), HeavyInfantry 41 su across (radius 20.5). Each infantry unit's design file gives its own (`grep -n -i 'silhouette' FILE`):
  - the Peacekeeper, Rocketman, Field Engineer and Drone Operator (`factions/gdo/units/`), and the Drone Operator's drone, 27 su (`drone_operator.md`);
  - the Recruit, Militant, Gunner and Disciple (`factions/cults/units/`);
  - the Agent, Guard and Grenadier (`factions/syndicate/units/`);
  - the Legionnaire in both forms, the Slinger in both forms (the Rifle form's Physical profile is the Missile form's) and the Psion (`factions/colonists/units/`).
  The design files are the list.
- The Director's call: a true circle.
- A round Silhouette is the same at every facing (`systems/units.md > UnitCollision > Silhouette Rotation`). Collision, crushing, range measurement and proximity use it (`systems/combat.md > AttackAttributes > Range Measurement`). Area damage (`systems/combat.md > AoEDamage`): a unit's damage share = Attack Damage × (unit overlap area / AoE area); effective armor = FullArmor × (unit overlap area / unit total area); the overlap fraction = unit overlap area / unit total area.

## What is done (commit `113eb608d`, WIP)
- **Done as in the earlier phases**: the defs, `Shape`, the measures, the ruleset and spawns. 17 kinds are round.
- **The collision sees a circle** (`Body.radius`, `Body::is_box()`), and touching circles stand as touching boxes do (`Shape::swept_by`, `Shape::closes_on`).
- **The last phase's diagnoses** (traces in `target/r6_*.txt`, which came with your cache):
  - **The go-round jam** (`holding::entering::ejected_recruits_go_round_to_side_b_and_back_in`, `entering.rs` about 100). After Eject All at tick 130, units come out at ticks 130, 133, 143, 156, 170, 187 and 206, then none. At tick 289, unit 11 is still in the doorway at (446.9, 384) (side C at x 448), blocked for 83 ticks. Units 10, 7 and 3 stand in front of the door, and their sidesteps barely move them. Suspect: `movement/yielding.rs` (`ask` about 150, `spot` about 503) sizes a yield step by `me.half + other.half` boxes, and circles touching on a diagonal block straight steps.
  - **The eject stream** (`holding::eject::a_recruit_that_goes_in_during_the_stream_stays`, `eject.rs` about 92). Unit 10, out at tick 242, takes 21 ticks to clear the doorway, so the late unit comes out at 263, not 259. Unit 8 stands on its way out at (754.5, 704). Its yield step west is blocked by unit 9, which touches it on the diagonal, and 9 is blocked by 11.
  - **Test-side, for a later phase** (don't fix these): the stasis case's and the doorway test's refused spawns; the doorway check tied to a square; the file of ten Recruits at 27 su (6.75 ticks a Recruit); the eject test's fixed wait.
- **The contact step's width for a round body is worked out**: in `collide/contact.rs` `sidestep` (match at about 238), add the arm `(None, Some(radius)) if along != ZERO => StepAside { along_y, to: pos[axis], end: Some(pos + along.normalize() * 2.0 * radius) }` (`Body.radius`, `space.rs` about 155 to 166).

## Goals, in this order (amend the commit after each; stop at the end of goal 3)
**A bug the circle exposes is fixed in the code**, with a test where none covers it. **A behaviour the design may not want** (a crowd that jams however the steps are sized) goes in your report with its numbers; leave that test failing.
1. **Yielding sees circles.**
   - A yield step (`movement/yielding.rs`: `ask`, `spot`, and whatever else sizes a step by `half` boxes) takes a round unit's circle: its width is the diameter, and a step is free where the circles clear, not the boxes.
   - Add a lib test: two round units touching on a diagonal; the one asked steps aside and clears the way.
   - Then rerun the go-round and the eject stream. Report what each does; a fixed wait that's now the only miss is the later phase's.
2. **The contact step's width for a round body**: apply the arm above, a small change in the parked step's file; name it in your report. Add a lib test: a round unit's sidestep reaches its diameter along the face.
3. **Shots that never land**: `combat::phases::tests::damage_by_distance` (2: "it never hit"). Find the cause: a hit test against a circle, or a target refused at spawn. Fix it, or name it for the later phase if it is the test's layout.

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
At most 10 lines: yielding's circles and what they cleared (the go-round, the eject stream); the contact step's width; the shots that never landed; the behaviours for the design, with their numbers; the checks.
