# Task M18-R2b4: round infantry, step 2 (cont.): the collision sees a circle

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phases' commit, seed your build cache from its worktree (built at its code, tests included) and build, in the background:
`git cherry-pick e9c31e651 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab68e47443a231acd/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
- `systems/units.md > Infantry by faction`: infantry Silhouettes are near-circles, LightInfantry 27 su across (radius 13.5), HeavyInfantry 41 su across (radius 20.5). Each infantry unit's design file gives its own (`grep -n -i 'silhouette' FILE`):
  - the Peacekeeper, Rocketman, Field Engineer and Drone Operator (`factions/gdo/units/`), and the Drone Operator's drone, 27 su (`drone_operator.md`);
  - the Recruit, Militant, Gunner and Disciple (`factions/cults/units/`);
  - the Agent, Guard and Grenadier (`factions/syndicate/units/`);
  - the Legionnaire in both forms, the Slinger in both forms (the Rifle form's Physical profile is the Missile form's) and the Psion (`factions/colonists/units/`).
  The design files are the list.
- The Director's call: a true circle.
- A round Silhouette is the same at every facing (`systems/units.md > UnitCollision > Silhouette Rotation`). Collision, crushing, range measurement and proximity use it (`systems/combat.md > AttackAttributes > Range Measurement`). Area damage (`systems/combat.md > AoEDamage`): a unit's damage share = Attack Damage × (unit overlap area / AoE area); effective armor = FullArmor × (unit overlap area / unit total area); the overlap fraction = unit overlap area / unit total area.

## What is done (commit `e9c31e651`, WIP)
- **The defs**: `Footprint::Round { d }` for 17 kinds. 27 su: the GDO four, the drone and the Cults four. 41 su: the Syndicate three, both Legionnaires, both Slingers and the Psion.
- **`Shape`** answers every method for a circle, including `Shape::radius()` and `Shape::tiles(TileRect)`.
- **Measuring**: `Span::of` takes a circle's tangent bearings, area damage takes the lens, and carriers take the radius.
- **The ruleset** counts a round unit's diameter as structure (`ruleset/structure.rs` `KEPT`).
- **Spawns** (`paths/misplaced.rs`) judge a round unit by its circle. The 30 layouts still refused are too tight along an axis; a later phase respaces them (`target/spawn_by_prog.txt`).
- **Three tests moved** to the design's diameters: the scenarios' open ground, I1's overlap, and the occupants' tiles.
- **The I1 cause, found, not fixed**: the collision sees a round unit as its bounding square, while the checker sees a circle.
  - The movement's `Body` (`movement/space/body.rs`; `body_of` at `movement/scratch.rs` about 157) has no circle form.
  - `space.rs` `blocks()` (about 74) lets two units already overlapping by their squares pass through each other (rule 2). Their circles then come to overlap, though the checker's circles didn't the tick before.
- The last full run's log is `target/full_out.txt` and its grouping `target/groups.txt`, from before the phase that just ended. Regroup a new log with `python3 /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/group_failures.py LOG`.

## Goals, in this order (amend the commit after each; stop at the end of goal 4)
For each failure: find its cause. **A bug the circle exposes is fixed in the code**, with a test where none covers it. **A test that pins an old square's number** moves to the design's, its doc giving the reason and citing the design. **A behaviour the design may not want** (a unit that can't fit where it used to, a crowd that jams) goes in your report with its numbers; leave that test failing.
1. **The collision sees a circle.**
   - A round unit's `Body` carries its round form. These use the circle (`Shape::circle`):
     - `Body::shape_at` (`space.rs` about 150), `overlaps` (about 435) and `contact` (about 446);
     - `on_free_tiles` and the tile sweep (`collide.rs` about 91 and 136);
     - the shape branches (`collide.rs` about 234 and 269).
   - The `Body` literals in test files take the new field.
   - Add a lib test: two round units side by side, their boxes overlapping diagonally and their circles not, each moves freely.
   - Then run the invariant failures (`testing.rs` 189; 9 tests: the crushing and Seekers' soaks, the evacuees, the boxed-in Peacekeeper in `movement_yield::give_up`). Fix what remains, or report it.
2. **The rest on the code's side**:
   - `combat::phases::tests::damage_by_distance` (2): "it never hit";
   - `movement_yield` (5): "there is no object ##";
   - the tests' own `corners()` on a round target: `tests/vehicle_assembly/mortar.rs` about 282, `tests/air/strafing.rs` about 25. Measure it through `Shape` instead.
3. **Shape's pins** (6 in `shape::tests`, which pin the Peacekeeper's old half of 12): move them to the design's radius, 13.5, each citing the design.
4. **The full run again.** Run `cargo test --workspace --no-fail-fast > target/full_out.txt 2>&1`, regroup it, and report the count by program and the ten largest sites.

## Checks, at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M15-AP2b15** (the approach to a firing position: `crates/sim/src/orders/approach*`, `orders/engage.rs`, `mover.rs` around `Mover::way`, `mover/`, `movement/follow.rs`, `movement/wheeled.rs`, `movement.rs` around `stopping`, `paths/checks.rs`, `tests/approach.rs`). Yours is the collision (`movement/space*`, `movement/collide*`, `movement/scratch.rs`). If a fix of yours falls in one of their files, keep it small and name it in your report. The contact step's work (`movement/collide/contact.rs`) is parked: don't edit it. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M18-R2b: the infantry round` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Re-record a golden** (a later phase), **respace a test's layout** (a later phase), **the client** beyond what compiling needs, **any number but the Silhouettes**, **the contact step's rules** (its tests' `Body` literal takes the new field, nothing more).
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the collision's circle and what it cleared; each other cause and fix (code or test, with the count each cleared); the behaviours for the design, with their numbers; the full run's count by program and its largest sites; the checks.
