# Task M18-R2b6: round infantry, step 2 (cont.): doorways, the contact step's width, and the rest on the code's side

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phases' commit, seed your build cache from its worktree (built at its code, tests included) and build, in the background:
`git cherry-pick e43709616 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad0656897774834fe/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
- `systems/units.md > Infantry by faction`: infantry Silhouettes are near-circles, LightInfantry 27 su across (radius 13.5), HeavyInfantry 41 su across (radius 20.5). Each infantry unit's design file gives its own (`grep -n -i 'silhouette' FILE`):
  - the Peacekeeper, Rocketman, Field Engineer and Drone Operator (`factions/gdo/units/`), and the Drone Operator's drone, 27 su (`drone_operator.md`);
  - the Recruit, Militant, Gunner and Disciple (`factions/cults/units/`);
  - the Agent, Guard and Grenadier (`factions/syndicate/units/`);
  - the Legionnaire in both forms, the Slinger in both forms (the Rifle form's Physical profile is the Missile form's) and the Psion (`factions/colonists/units/`).
  The design files are the list.
- The Director's call: a true circle.
- A round Silhouette is the same at every facing (`systems/units.md > UnitCollision > Silhouette Rotation`). Collision, crushing, range measurement and proximity use it (`systems/combat.md > AttackAttributes > Range Measurement`). Area damage (`systems/combat.md > AoEDamage`): a unit's damage share = Attack Damage × (unit overlap area / AoE area); effective armor = FullArmor × (unit overlap area / unit total area); the overlap fraction = unit overlap area / unit total area.

## What is done (commit `e43709616`, WIP)
- **The defs, `Shape`, the measures, the ruleset, spawns** are done as in the earlier phases: 17 kinds are round.
- **The 30 refused layouts** are too tight along an axis. A later phase respaces them (`target/spawn_by_prog.txt`).
- **The collision sees a circle**: `Body.radius`, and `Body::is_box()` routing round bodies to shapes in `collide.rs`.
- **Touching circles stand as touching boxes do.** `Shape::swept_by` treats a gap within `rounding(p, centre)` as touching. From a touch, a move that closes on the other shape (`Shape::closes_on`) meets it at t = 0, and a move that leaves or slides gets no contact. Its lib test passes.
  - This cleared the 4 `holding::evacuation` tests, both `pilgrim_drop` tests, `junkyard::destruction` and `holding::eject::eject_all_streams…`.
  - `HALF` in `tests/holding/main.rs` moved to the Recruit's 13.5, citing the design. The evacuation test's overlap now tests circles.
- **The goal 2 change is worked out but not applied**: in `collide/contact.rs` `sidestep`, match on `(oriented, radius)` and add the arm `(None, Some(radius)) if along != ZERO => StepAside { along_y, to: pos[axis], end: Some(pos + along.normalize() * 2.0 * radius) }`.
- The reruns' log is `target/g1_out.txt`. The last full log, `target/full_out.txt`, is from before the last three phases. Regroup a log with `python3 /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/group_failures.py LOG`.

## Goals, in this order (amend the commit after each; stop at the end of goal 5)
For each failure: find its cause. **A bug the circle exposes is fixed in the code**, with a test where none covers it. **A test that pins an old square's number** moves to the design's, its doc giving the reason and citing the design. **A behaviour the design may not want** (a unit that can't fit where it used to, a crowd that jams) goes in your report with its numbers; leave that test failing.
1. **Doorways and the stasis case.**
   - `sim_air`:
     - `entering::a_recruit_goes_in_only_by_the_doorway…` (`entering.rs` 276, at y 688.9; it fails with half 12 too);
     - `ten_recruits_file_in_one_after_another` ("9 are in at tick 130");
     - `eject::a_recruit_that_goes_in_during_the_stream_stays` (`eject.rs` 119: got (242, unit 10), wanted (259, unit 12));
     - `entering::ejected_recruits_go_round_to_side_b_and_back_in` (`entering.rs` 129: units 9, 8 and 13 not back in). This one is new since the collision's circle.
   - `sim_syndicate`: `sonic_grenade::spared::a_unit_in_stasis_is_spared` ("in stasis", `spared.rs` 32).
2. **The contact step's width for a round body**: apply the change above, a small change in the parked step's file; name it in your report. Add a lib test: a round unit's sidestep reaches its diameter along the face.
3. **The rest on the code's side**:
   - `combat::phases::tests::damage_by_distance` (2): "it never hit";
   - `movement_yield` (5): "there is no object ##";
   - the tests' own `corners()` on a round target: `tests/vehicle_assembly/mortar.rs` about 282, `tests/air/strafing.rs` about 25. Measure it through `Shape` instead.
4. **The geometry pins**: the 6 in `shape::tests` (the Peacekeeper's old half of 12: move them to the radius, 13.5), and `collide::turn::tests::in_a_game_a_long_unit_passes_a_48_su_gap...` (`turn/tests.rs` 355: the Guards' old corners; the round Guards, r 20.5 and 84 su apart, cut the Seeker's turn at arccos(40.5/42), about 15.4°). Each cites the design.
5. **The full run again.** Run `cargo test --workspace --no-fail-fast > target/full_out.txt 2>&1`, regroup it, and report the count by program and the ten largest sites.

## Checks, at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M15-AP2b17** (the approach to a firing position: `crates/sim/src/orders/approach*`, `orders/engage.rs`, `mover.rs` around `Mover::way`, `mover/`, `movement/follow.rs`, `movement/wheeled.rs`, `movement.rs` around `stopping`, `paths/checks.rs`, `tests/approach.rs`). Yours is the collision (`movement/space*`, `movement/collide*`, `movement/scratch.rs`). If a fix of yours falls in one of their files, keep it small and name it in your report. The contact step's work (`movement/collide/contact.rs`) is parked: there, only goal 2's small change. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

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
At most 12 lines: the doorways' and the stasis case's causes and fixes; the contact step's width; each other cause and fix (code or test, with the count each cleared); the behaviours for the design, with their numbers; the full run's count by program and its largest sites; the checks.
