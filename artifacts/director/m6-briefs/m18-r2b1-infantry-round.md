# Task M18-R2b1: round infantry, step 2: the infantry round, and every shape caller ready for a circle

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master, which has the circle in `Shape` (`crates/sim/src/shape.rs`: `Shape::circle`, and every method and pairing answering for one, tested in `shape/tests.rs`). Seed your build cache from the worktree that built it, and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0af18670f6c6509f/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
- `systems/units.md > Infantry by faction`: infantry Silhouettes are near-circles, LightInfantry 27 su across (radius 13.5), HeavyInfantry 41 su across (radius 20.5). Each infantry unit's design file gives its own (`grep -n -i 'silhouette' FILE`):
  - the Peacekeeper, Rocketman, Field Engineer and Drone Operator (`factions/gdo/units/`), and the Drone Operator's drone, 27 su (`drone_operator.md`);
  - the Recruit, Militant, Gunner and Disciple (`factions/cults/units/`);
  - the Agent, Guard and Grenadier (`factions/syndicate/units/`);
  - the Legionnaire in both forms, the Slinger in both forms (the Rifle form's Physical profile is the Missile form's) and the Psion (`factions/colonists/units/`).
  The design files are the list.
- The Director's call: a true circle.
- A round Silhouette is the same at every facing (`systems/units.md > UnitCollision > Silhouette Rotation`). Collision, crushing, range measurement and proximity use it (`systems/combat.md > AttackAttributes > Range Measurement`). Area damage takes the share of the target inside the blast (`systems/combat.md`, its area damage section: find it with `grep -n -i 'area' FILE`).

## The map
- `defs.rs`: `Footprint::Silhouette { w, h }` (about 388); `ObjectDef::silhouette()` (about 569) gives its width and height; `half_extents`; `silhouette_turns`. 46 def files use `Footprint::Silhouette`.
- `Shape::silhouette(kind, pos, facing)` (`shape.rs` about 85) builds a unit's shape.
- **Callers that build a box from the Silhouette's width and height rather than asking `Shape`**, each to check:
  - `sim/holding/evacuation.rs` 224, 244;
  - `sim/gate/debug.rs` 180;
  - `sim/producers/release.rs` 213, 225;
  - `sim/network/ejects.rs` 311;
  - `sim/holding/carriers.rs` 352;
  - `sim/popups.rs` 38;
  - `sim/landing.rs` 220;
  - `sim/network/entries.rs` 278;
  - `patches.rs` 108;
  - `testing/invariants/overlaps.rs` 94, 152;
  - `mover.rs` 88 (`nav::size_class`).
  Some only ask whether there is a Silhouette; leave those.
- **`combat::turret::Span::of`** (`turret.rs` about 159) takes a target's bearings from its corners. A circle has none: `corners` is unreachable for it. Give it the circle's tangent bearings.
- **Area damage**: `combat/area.rs` about 170 takes the overlap of the blast's circle with the target's bounding box, over the box's area. For a round target, take the lens where the two circles meet, over the target circle's area.
- **The contact step** (`movement/collide/contact.rs`) and crushing (`movement/crush.rs` `crushes`, about 63) measure through `Shape` (`extent_toward`, `overlaps`). Check that, and change nothing else there.

## Goals, in this order (commit after each; stop at the end of goal 3)
1. **The defs.**
   - A round Silhouette, a diameter: `Footprint::Round { d }` or as you see fit. `silhouette()` gives its bounding square, so callers that only size things work unchanged. It never turns.
   - Every infantry type and the drone take the design's diameter.
   - `Shape::silhouette` builds a circle for a round type.
   - Update the def tests that pin the old squares to the design's diameters, each citing its design file.
2. **The callers.**
   - Each one above that builds a box goes through `Shape::silhouette`, so a round unit is a circle there.
   - `Span::of` gets a circle's tangent bearings.
   - Area damage takes the lens share for a round target.
   - Add a lib test for each of the last two.
3. **The full run's list.** Run `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`. Group the failures by program in your report. **Don't move a test or re-record a golden**: the next phases sort them, each with its reason.

## Checks, at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --lib shape`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M15-AP2b11** (the approach to a firing position: `crates/sim/src/orders/`, `mover.rs` around `Mover::way`, `mover/schedule.rs`, `mover/hash.rs`, `movement/follow.rs`, `paths/checks.rs`, `tests/approach.rs`, `docs/movement.md`). `turret.rs` is yours, but only `Span::of`. Edit nothing else of theirs; `mover.rs` 88 is a one-line change of yours if it needs one. The contact step's work (`movement/collide/contact.rs`) is parked: don't edit it. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `WIP M18-R2b: the infantry round` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Move a test or re-record a golden** (the next phases), **the client** (M18-R3), **any number but the Silhouettes**, **the contact step's rules**, **the approach's files**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the representation; the units made round (a count, and any whose design line you couldn't find); the callers changed; `Span::of` and the lens share, with their tests; the full run's failures by program; the checks.
