# Task M18-R2b18: round infantry, step 2 (cont.): the crowd's last gap, a test that depends on its neighbours, the lib run

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick d5c1967de && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4ae1e148f59bb611/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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

## What is done (commit `d5c1967de`, WIP)
- **Done as in the earlier phases**: the defs, `Shape`, the measures, the ruleset and spawns (17 kinds round); the collision sees a circle; touching circles stand as touching boxes do; yielding sizes its steps by circles, checks a spot along its way, and passes a request up to 10 units deep; the round sidestep's width; the Agent's legs reach with a circle (`legs::past_end`).
- **Builders off the corners**: `Sim::free_spot` (`sim/spot_work.rs` about 198) takes a row-0 spot only within reach, with its test; the waiting test's `ROOM_ROUND` (`spot_work/tests.rs` 159) is 19, its doc giving why (rooms of 35 su, the corners out of reach: 5, 4, 5 and 5 to a side).
- **The side at a round blocker** (`World::around`, `movement/collide/contact.rs` about 157): at a round blocker or for a round unit, measured across the move (`DEAD_CENTRE_SU`, line 61), with its test.
- **A round unit is in an entry path by its circle** (`EntryPath::reached_by_circle`, `network/paths.rs` about 181; `Sim::arrive_at_entry`), with its test (`holding::tests::a_round_unit_is_in_the_entry_path_by_its_circle`); the garrison test it was for passes.
- **A round unit slides round a tile's corner**: `World::round_corner` (`movement/collide.rs` about 331), tried first in rule 2 of `resolve_for` (about 407): up to the contact, then the rest of the move less its part along the line from the corner to its centre (`systems/units.md > UnitCollision > Collision Response`, item 3); on a tile's side or in a doorway, `None`, and the one-axis slide runs. With `Shape::tile_corner_contact` (`shape.rs` about 436; a side wins when a side and a corner are met at once) and `CORNER_LEAN` (about 102, a lean of 1e-3 off the corner against rounding). `World::along` (about 318) bisects even when the tile check finds nothing (a step ending on a contact could end a rounding inside the tile). Its test passes: `collide::tests::a_recruit_passing_a_tiles_corner_too_close_slides_round_it` (a Recruit 0.4 su too close arrives in 117 ticks, 116 with the tile gone; wedged for good without the slide).
- **The crowd test still fails, by a tick**: `recruit_gathering::crowds::ten_recruits_work_an_eight_patch_field…` (`crowds.rs` 109; `sim_economy`): "Recruit 17 delivered nothing for 321 ticks" (its bound 320; 682 before the slide). Not traced.
  - Seen before the slide, not explained: replanned at tick 215 to [(242.5, 252.25), (224, 288), (589.5, 269.5)], by tick 240 its `next` was 2, (224, 288) skipped (`follow.rs` 192 skips only a point within a step; `paths/checks.rs` 55 and 90 may).
  - To trace it: a test in `crowds.rs` that steps `field_at_work(10, 1)` and prints `t.pos(17)` and `format!("{:?}", object.mover)` at chosen ticks (deleted after).
- **Not run since the slide**: `cargo test --workspace --lib movement` and `--test sim_movement`.
- **The checks were clean** (last run before the entry reach and the slide) (fmt, clippy, `design_citations` 18 of 18; `--lib movement` the turn pin alone failing).
- **The full run** (in the last phase's worktree: `/home/iv/dev/space_crystals/.claude/worktrees/agent-a8f1ed4daa3eda0b0/target/full_out.txt`, its groups in `groups.txt` there, the failing tests in `fail_r2b14.txt`; read them by `grep`): 256 failures. By program: sim lib 35, reach_inset 7, sim_air 10, sim_combat 23, sim_construction 32, sim_cults 13, sim_economy 11, sim_gdo_colonists 14, sim_golden 47, sim_movement 27, sim_syndicate 30, client lib 1, client game 6.
- **The test-side list**: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m18-r2-test-side-list.md` (read it; don't fix what it lists). The goldens are a later phase's.
- **To look into a test**: edit it for the run, then put it back with `git show HEAD:<path> > <path>`.

## Your calls, made (the Director's, from the design)
- **A bound moves only with its cause**: Recruit 17's 321 ticks are a fault (a skipped waypoint, a wedge, a creep the stuck clock counts as progress) to fix in the code, or a wait the crowd explains (where it waits, for whom, and why the design's rules make it wait): only then does the test's bound move, its doc giving that reason.

## Goals, in this order (amend the commit after each; stop at the end of goal 3)
For each failing test, run it (with a longer bound or `--nocapture` where that shows more) and say whether it is **stuck** (never does it) or **slower or elsewhere** (does it, later or at another spot). **A bug the circle exposes is fixed in the code**, with a test where none covers it. **A test whose number or layout is the old square's** goes in your report for the test-side list (file, test, what to change and why), not fixed here. **A behaviour the design may not want** goes in your report with its numbers; leave that test failing.
1. **The crowd's last gap**: trace Recruit 17's 321 ticks (where it is, what it does, its mover's state, at chosen ticks) and say what holds it: fix it in the code with a test, or move the bound with its reason, as above. Then `cargo test --workspace --lib movement` (the turn pin the one failure expected) and `cargo test --workspace --test sim_movement`: say what moved since the slide (test-side, or code).
2. **A test that depends on its neighbours**: `sim::spot_work::tests::those_who_wait_further_out_move_in_as_room_frees` passes alone and fails in the full lib run ("the wall is full", 900 ticks). A test's game must not depend on what runs beside it: find what it shares with other tests (`slow_storage()`, `spot_work/tests.rs` 33, an override of the Storage's frames, which `recruits_off_the_corners_build_from_spots_within_reach` (283) uses too; a static; a cache), and make it its own.
3. **The lib run and the checks**: `cargo test -p sc_sim --lib --no-fail-fast` (list its failures by test: test-side or code, as above); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M15-AP2b30** (the approach to a firing position: `crates/sim/src/orders/approach*`, `orders/engage.rs`, `orders/attack_ground.rs`, `mover.rs` around `Mover::way`, `mover/`, `movement/follow.rs`, `movement/wheeled.rs`, `movement.rs` around `stopping` and `drive_open`, `paths/checks.rs`, `tests/approach.rs`). Yours is the collision (`movement/space*`, `movement/collide*`, `movement/scratch.rs`) and the code the circles expose. If a fix of yours falls in one of their files, keep it small and name it in your report. The contact step's work (`movement/collide/contact.rs`) is parked: no change there. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M18-R2b: the infantry round` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Re-record a golden** (a later phase), **respace a test's layout** (a later phase), **the client** beyond what compiling needs, **any number but the Silhouettes**, **the contact step's rules**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: Recruit 17's gap (what held it; the fix or the bound's reason); what moved in `sim_movement` and the movement lib tests since the slide (test-side, or code); the waiting test (what it shared, and the fix); the lib run's failures, each test-side or code; the checks.
