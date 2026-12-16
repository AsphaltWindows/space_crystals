# Task M18-R2b3: round infantry, step 2 (cont.): the shared causes behind the failures

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phases' commit, seed your build cache from its worktree (built at its code, tests included) and build, in the background:
`git cherry-pick fd2215264 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0e60a53392747ad3/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
- `systems/units.md > Infantry by faction`: infantry Silhouettes are near-circles, LightInfantry 27 su across (radius 13.5), HeavyInfantry 41 su across (radius 20.5). Each infantry unit's design file gives its own (`grep -n -i 'silhouette' FILE`):
  - the Peacekeeper, Rocketman, Field Engineer and Drone Operator (`factions/gdo/units/`), and the Drone Operator's drone, 27 su (`drone_operator.md`);
  - the Recruit, Militant, Gunner and Disciple (`factions/cults/units/`);
  - the Agent, Guard and Grenadier (`factions/syndicate/units/`);
  - the Legionnaire in both forms, the Slinger in both forms (the Rifle form's Physical profile is the Missile form's) and the Psion (`factions/colonists/units/`).
  The design files are the list.
- The Director's call: a true circle.
- A round Silhouette is the same at every facing (`systems/units.md > UnitCollision > Silhouette Rotation`). Collision, crushing, range measurement and proximity use it (`systems/combat.md > AttackAttributes > Range Measurement`). Area damage (`systems/combat.md > AoEDamage`): a unit's damage share = Attack Damage × (unit overlap area / AoE area); effective armor = FullArmor × (unit overlap area / unit total area); the overlap fraction = unit overlap area / unit total area.

## What is done (commit `fd2215264`, WIP)
- **The defs.** `Footprint::Round { d }` and `ObjectDef::radius()`. `silhouette()` gives the bounding square, a round Silhouette never turns, and `Shape::silhouette` builds a circle. 17 kinds are round:
  - 27 su: the GDO four, the drone and the Cults four;
  - 41 su: the Syndicate three, both Legionnaires, both Slingers and the Psion.
- **`Shape`** answers every method for a circle (`shape.rs`, tested), including the public `Shape::radius()`. `corners()` is unreachable for a circle.
- **`Span::of`** takes a circle's tangent bearings, **area damage** takes the lens (`combat::area::lens`), and **carriers** take the radius.
- fmt, clippy and `design_citations` are green.
- **321 tests fail**, none moved yet. The Director's grouping by panic site is `target/groups.txt`, from the run's whole log `target/full_out.txt`; both came with the cache. Regroup a new log with `python3 /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/group_failures.py LOG`.

## Goals, in this order (amend the commit after each; stop at the end of goal 5)
For each failure: find its cause. **A bug the circle exposes is fixed in the code**, with a test where none covers it. **A test that pins an old square's number** moves to the design's, its doc giving the reason and citing the design. **A behaviour the design may not want** (a unit that can't fit where it used to, a crowd that jams) goes in your report with its numbers; leave that test failing.
1. **Saved rules** (3): `tests/rules.rs` 295 ("the saved rules change Peacekeeper's footprint, which this build's rules don't") and 314, and `ruleset::tests::only_numbers_change_without_a_new_game`. Check how the ruleset's form carries `Footprint::Round`, and whether a saved fixture pins the old footprint.
2. **Spawns measure a circle** (30 `invalid scenario ... its box overlaps another unit's`).
   - The check in `paths/misplaced.rs` (about 55 to 66) judges two units' overlap, and a unit on blocked tiles or footprints, by bounding boxes. For a round unit, judge by its `Shape`.
   - Run the 30 again and list those still invalid: their layouts are too tight for the design's diameters. **Don't respace them**; a later phase does that.
3. **The invariants** (`testing.rs` 189: 9 tests; plus `invariants_overlap::two_units_that_come_to_overlap_break_i1`, `scenarios::units_start_on_open_ground_and_apart` and `placement::tests::occupants::tiles_under_ground_units`).
   - I1 (overlap) breaks in the crushing soak and the Seekers' soak. Find whether the checker (`testing/invariants/overlaps.rs` about 94 and 152) and the collision disagree on a circle, or the collision lets circles overlap.
   - I2 (an unexplained move) breaks for evacuees (Recruits, `holding::evacuation`) and a boxed-in Peacekeeper (`movement_yield::give_up`). Find the move nothing accounts for.
4. **The rest on the code's side**:
   - `combat::phases::tests::damage_by_distance` (2): "it never hit". Why does a shot at a round target never land?
   - `movement_yield` (5): "there is no object ##".
   - `vehicle_assembly::mortar` (2) panics on `corners()` of a round target, in the test's helper (`tests/vehicle_assembly/mortar.rs` about 282; `tests/air/strafing.rs` about 25 too). Measure it through `Shape` instead.
5. **The full run again.** Run `cargo test --workspace --no-fail-fast > target/full_out.txt 2>&1`, regroup it, and report the count by program and the ten largest sites.

## Checks, at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M15-AP2b13** (the approach to a firing position: `crates/sim/src/orders/approach*`, `orders/engage.rs`, `mover.rs` around `Mover::way`, `mover/`, `movement/follow.rs`, `movement/wheeled.rs`, `paths/checks.rs`, `tests/approach.rs`, `docs/movement.md`). If a fix of yours falls in one of those files, keep it small and name it in your report. The contact step's work (`movement/collide/contact.rs`) is parked: don't edit it. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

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
At most 12 lines: each goal's causes and fixes (code or test, with the count each cleared); the layouts still too tight; the behaviours for the design, with their numbers; the full run's count by program and its largest sites; the checks.
