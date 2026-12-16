# Task M18-R2b16: round infantry, step 2 (cont.): the entry reach by circle, a crowd's slow Recruit, a test that depends on its neighbours

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phases' commit, seed your build cache from its worktree (built before its last change) and build, in the background:
`git cherry-pick 179efd863 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a9342d379a673990d/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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

## What is done (commit `179efd863`, WIP; its last change not yet built)
- **Done as in the earlier phases**: the defs, `Shape`, the measures, the ruleset and spawns (17 kinds round); the collision sees a circle; touching circles stand as touching boxes do; yielding sizes its steps by circles, checks a spot along its way, and passes a request up to 10 units deep; the round sidestep's width; the Agent's legs reach with a circle (`legs::past_end`).
- **Builders off the corners**: `Sim::free_spot` (`sim/spot_work.rs` about 198) takes a row-0 spot only within reach, with its test; the waiting test's `ROOM_ROUND` (`spot_work/tests.rs` 159) is 19, its doc giving why (rooms of 35 su, the corners out of reach: 5, 4, 5 and 5 to a side).
- **The side at a round blocker** (`World::around`, `movement/collide/contact.rs` about 157): at a round blocker or for a round unit, measured across the move (`DEAD_CENTRE_SU`, line 61), with its test.
- **The three tests failing since the side was measured across the move** (each passed with it switched off for a run):
  - `conversion::mid_attack::ten_sabres_fighting_all_convert…`: slower, a test bound (on the test-side list).
  - `garrison::entering::recruits_militants_gunners_and_disciples_go_in…side_b` (`sim_air`): the Recruit went in at (751.17, 724.07), its circle 12.69 su from the door spot but the box round it 7.37, so the 8 su reach admitted it. **The fix, written, not built**: `EntryPath::reached_by_circle` (`network/paths.rs` about 181), used for a round unit in `Sim::arrive_at_entry` (`sim/network/entries.rs` about 280). Its test's `HALF` is on the test-side list.
  - `recruit_gathering::crowds::ten_recruits_work_an_eight_patch_field…` (`crowds.rs` 23 and 109; `sim_economy`): slower: Recruit 17 goes 682 ticks without a delivery (the test's bound 320); income 13.88 a second. Not traced.
- **The checks were clean** (fmt, clippy, `design_citations` 18 of 18; `--lib movement` the turn pin alone failing).
- **The full run** (in the last phase's worktree: `/home/iv/dev/space_crystals/.claude/worktrees/agent-a8f1ed4daa3eda0b0/target/full_out.txt`, its groups in `groups.txt` there, the failing tests in `fail_r2b14.txt`; read them by `grep`): 256 failures. By program: sim lib 35, reach_inset 7, sim_air 10, sim_combat 23, sim_construction 32, sim_cults 13, sim_economy 11, sim_gdo_colonists 14, sim_golden 47, sim_movement 27, sim_syndicate 30, client lib 1, client game 6.
- **The test-side list**: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m18-r2-test-side-list.md` (read it; don't fix what it lists). The goldens are a later phase's.
- **To look into a test**: edit it for the run, then put it back with `git show HEAD:<path> > <path>`.

## Goals, in this order (amend the commit after each; stop at the end of goal 3)
For each failing test, run it (with a longer bound or `--nocapture` where that shows more) and say whether it is **stuck** (never does it) or **slower or elsewhere** (does it, later or at another spot). **A bug the circle exposes is fixed in the code**, with a test where none covers it. **A test whose number or layout is the old square's** goes in your report for the test-side list (file, test, what to change and why), not fixed here. **A behaviour the design may not want** goes in your report with its numbers; leave that test failing.
1. **The entry reach by circle.** Build; add a lib test beside `the_entry_path_is_the_middle_of_side_b` (`holding/tests.rs` about 45): a Recruit diagonal to the spot, its box within the reach but its circle beyond, is not in; one whose circle is within it is. Then run `cargo test --workspace --test sim_air garrison::` and `holding::`, and `--test sim_syndicate tunnel_network::`: say what the circle's reach moves (test-side, or code).
2. **The crowd's slow Recruit** (`recruit_gathering::crowds`, above): trace Recruit 17's 682 ticks. Wedged (then why stepping aside and switching sides after a second, `systems/units.md > UnitCollision > Ground Collision`, doesn't free it), or walking a long way round (then where, and why)? A bug: fix it, with a test; a fix in `movement/collide/contact.rs` (the parked contact step's file) kept small and named in your report. Else report its numbers for the test-side list.
3. **A test that depends on its neighbours**: `sim::spot_work::tests::those_who_wait_further_out_move_in_as_room_frees` passes alone and fails in the full lib run ("the wall is full", 900 ticks). A test's game must not depend on what runs beside it: find what it shares with other tests (`slow_storage()`, `spot_work/tests.rs` 33, an override of the Storage's frames, which `recruits_off_the_corners_build_from_spots_within_reach` (283) uses too; a static; a cache), and make it its own. Then `cargo test -p sc_sim --lib --no-fail-fast` and the checks (`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`).

## Running beside you
**M15-AP2b28** (the approach to a firing position: `crates/sim/src/orders/approach*`, `orders/engage.rs`, `orders/attack_ground.rs`, `mover.rs` around `Mover::way`, `mover/`, `movement/follow.rs`, `movement/wheeled.rs`, `movement.rs` around `stopping` and `drive_open`, `paths/checks.rs`, `tests/approach.rs`). Yours is the collision (`movement/space*`, `movement/collide*`, `movement/scratch.rs`) and the code the circles expose. If a fix of yours falls in one of their files, keep it small and name it in your report. The contact step's work (`movement/collide/contact.rs`) is parked: there, only goal 2's small fix, if it needs one. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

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
At most 12 lines: the entry reach (its test; what moved in the three programs, test-side or code); Recruit 17 (wedged or walking, its cause, and the fix or the test-side change); the waiting test (what it shared, and the fix); the lib run's failures by test (none to sort yet: list them); the checks.
