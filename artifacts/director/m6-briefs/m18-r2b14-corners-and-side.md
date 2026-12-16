# Task M18-R2b14: round infantry, step 2 (cont.): builders off the corners, the side at a round blocker, the checks, and the full run

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phases' commit, seed your build cache from its worktree (built at the code before its last change) and build, in the background:
`git cherry-pick e1c5e5905 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0108be563e7545ca/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
- `systems/units.md > Infantry by faction`: infantry Silhouettes are near-circles, LightInfantry 27 su across (radius 13.5), HeavyInfantry 41 su across (radius 20.5). Each infantry unit's design file gives its own (`grep -n -i 'silhouette' FILE`):
  - the Peacekeeper, Rocketman, Field Engineer and Drone Operator (`factions/gdo/units/`), and the Drone Operator's drone, 27 su (`drone_operator.md`);
  - the Recruit, Militant, Gunner and Disciple (`factions/cults/units/`);
  - the Agent, Guard and Grenadier (`factions/syndicate/units/`);
  - the Legionnaire in both forms, the Slinger in both forms (the Rifle form's Physical profile is the Missile form's) and the Psion (`factions/colonists/units/`).
  The design files are the list.
- The Director's call: a true circle.
- A round Silhouette is the same at every facing (`systems/units.md > UnitCollision > Silhouette Rotation`). Collision, crushing, range measurement and proximity use it (`systems/combat.md > AttackAttributes > Range Measurement`). Area damage (`systems/combat.md > AoEDamage`): a unit's damage share = Attack Damage × (unit overlap area / AoE area); effective armor = FullArmor × (unit overlap area / unit total area); the overlap fraction = unit overlap area / unit total area.

- `systems/units.md > UnitCollision > Ground Collision`, Friendly yielding: a moving unit blocked by one of its owner's idle units has the idle unit take one short sidestep out of the way.
- `systems/units.md > UnitCollision > Ground Collision`, Which side: at a standing blocker a moving unit goes round on the side of the blocker it is already on; right first only when it is dead centre.

## What is done (commit `e1c5e5905`, WIP; its last change not yet built)
- **Done as in the earlier phases**: the defs, `Shape`, the measures, the ruleset and spawns (17 kinds round); the collision sees a circle; touching circles stand as touching boxes do; yielding sizes its steps by circles, checks a spot along its way, and passes a request up to 10 units deep; the round sidestep's width; the Agent's legs reach with a circle (`legs::past_end`).
- **The test-side list**: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m18-r2-test-side-list.md` (read it; don't fix what it lists).
- **Builders off the corners** (written, not built): a round unit sent to a corner of the builders' wall (a rectangle sized from the unit's box) stood sqrt(2)(r + 4) − r off the footprint (11.25 su for a Recruit, 14.15 for an Agent), out of its 8 su reach, and never worked. The fix: `Sim::free_spot` (`sim/spot_work.rs` about 198) takes a row-0 spot only where `within_reach(&shape.at(spot), at)` holds; its doc and `builders_wall`'s (about 34) say so. New test: `sim::spot_work::tests::recruits_off_the_corners_build_from_spots_within_reach` (end of `spot_work/tests.rs`).
  - The three stuck tests it should clear: `repair::agents::an_agent_repairs_its_tunnel_for_free_at_its_constructions_rate_at_every_tier` (`sim_construction`), `recruit_gathering::rules::a_right_click_on_an_own_storage_resolves_by_the_recruits_load` and `recruit_gathering::storages::a_storage_completed_beside_a_busy_patch_takes_the_next_returns` (`sim_economy`).
  - Check `sim::spot_work::tests::those_who_wait_further_out_move_in_as_room_frees`: its `ROOM_ROUND = 24` assumes 32 su rooms, and the corner spots are skipped now.
- **The side at a round blocker is chosen by float noise**: `repair::vehicles::one_recruit_repairs_a_seeker_from_60_to_120_hp_in_80_frames_and_two_in_40_for_19_crystals` (`repair/vehicles.rs` 45) is stuck. In `World::around` (`movement/collide/contact.rs` about 150) the side is the near-side offset `face.along(pos) - face.along(blocker.pos)`, which for two circles is always about 0: both centres lie on the contact normal. Recruit 4 hit Recruit 3 (standing at work at (855.75, 792.63)) in tick 20 and stepped 27 su back, north-west to (818, 800); it came back, arrived under Blocked near the target at (833.5, 777.3), touching Recruit 3, 25 su from the Seeker, and its Follow waits there for good. The other side would have put it in reach.

## Your calls, made (the Director's, from the design)
- **At a round blocker, or for a round unit, the side it is on is measured across its heading**: the side of the line along its heading that the blocker's centre lies on (the sign of the cross product of the heading with the way to the blocker's centre), as the design's Which side words it; dead centre (within rounding) goes right. A box against a box is measured as today. This is in the parked contact step's file: keep the change small, and name it in your report.

## Goals, in this order (amend the commit after each; stop at the end of goal 3)
1. **Builders off the corners**: build, then run the new test, the three stuck tests and the waiting test. A test that moves does so only with its reason.
2. **The side at a round blocker**, as above, with a lib test (a round unit heading just left of a round blocker's centre goes round its left; dead centre, right). Then the vehicle repair test.
3. **The checks and the full run.**
   - The checks: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --lib movement` (the turn pin the one failure expected); `cargo test --workspace --test sim_game design_citations`.
   - The full run: `cargo test --workspace --no-fail-fast > target/full_out.txt 2>&1`, regrouped with `python3 /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/group_failures.py target/full_out.txt > target/groups.txt`. Report the count by program, and each site that the test-side list doesn't cover.

## Running beside you
**M15-AP2b26** (the approach to a firing position: `crates/sim/src/orders/approach*`, `orders/engage.rs`, `mover.rs` around `Mover::way`, `mover/`, `movement/follow.rs`, `movement/wheeled.rs`, `movement.rs` around `stopping`, `paths/checks.rs`, `tests/approach.rs`). Yours is the collision (`movement/space*`, `movement/collide*`, `movement/scratch.rs`). If a fix of yours falls in one of their files, keep it small and name it in your report. The contact step's work (`movement/collide/contact.rs`) is parked: there, only goal 2's small change. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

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
At most 12 lines: the corner spots (the four tests, and the waiting test); the side at a round blocker (its fix, its test, the vehicle repair test); the checks; the full run's count by program; each site not on the test-side list (its test, stuck or slower if you looked, and its cause if you found it).
