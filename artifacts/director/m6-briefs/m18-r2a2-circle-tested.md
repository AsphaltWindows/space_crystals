# Task M18-R2a2: round infantry, step 1: a circle in `Shape` built and tested (finishing M18-R2a)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phase's commit, seed your build cache from its worktree (built at master's code) and build, in the background:
`git cherry-pick 5571b804a && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a640a5750042b6b13/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
- `systems/units.md > Infantry by faction`: infantry Silhouettes are near-circles, LightInfantry 27 su across (radius 13.5), HeavyInfantry 41 su across (radius 20.5). Each infantry unit's design file gives its own (`## Silhouette - near-circle, ...`). The GDO Drone Operator's drone is a 27 su near-circle too (`factions/gdo/units/drone_operator.md`).
- "Near-circle" means a circle at space-unit resolution or a close polygon. That is the Director's call: **a true circle**, a centre and a radius, in the same continuous geometry as the rectangles.
- Collision, crushing, range measurement and proximity all use the unit's shape. A round one is the same at every facing (`systems/units.md > UnitCollision > Silhouette Rotation`; `systems/combat.md > AttackAttributes > Range Measurement`).

## What is done (commit `5571b804a`, WIP: only `crates/sim/src/shape.rs`, **never compiled, no tests**)
- **The representation.** `form: Form` replaces `axis`: a private enum, Rect | Oriented(Vec2) | Circle, at line 68. `Shape` stays `Copy`. `Shape::circle` (104) stores the radius as `half = splat(r)`. A rectangle's arithmetic is unchanged, only re-matched on `form`.
- **Each method answers for a circle**:
  - `bounds` is the square around it;
  - `overlaps` is strict: `|Δc| < r1 + r2` for two circles, `overlaps_circle` (464) against a rectangle or a point;
  - `gap` and `distance_to` are the distance less the radius;
  - `covers` is the open disc;
  - `nearest_point`, `extent_toward` (r) and `nearest_to` (297) need no corners;
  - `clear_on` and `tile_contact` are exact past the bounding square.
- **`sweep`** (336) dispatches to `swept_by` (476). That sweeps the circle's centre against the standing shape grown by the radius: a larger circle, or two grown rectangles (`crossing`, 507) plus the four corner circles (`crossing_circle`, 563, a quadratic safe from cancellation). A moving rectangle against a circle uses `-d`. **The normal's sign is left open**: make it follow the rectangles' sweep convention (read `sweep`'s doc) and say so in its doc.
- **`corners`** (533) is `unreachable!` for a circle, and its doc says so. Outside `shape.rs`, `combat::turret::Span::of` (`turret.rs` 159) would panic on a round target. That is the next phase's (it needs the tangent bearings). Leave it, and list it in your report.
- **The module docs** have the paragraph on round Silhouettes (29).

## Goals, in this order (amend the commit after each; stop at the end of goal 2)
1. **It builds**: fix what the build reports. Clippy with `-D warnings` is clean.
2. **Lib tests** in `crates/sim/src/shape/tests.rs` (move the module's existing tests there only if they're inline and in the way). The setups the last phase used are at about lines 82 to 95 and 250 to 278 of `shape.rs` (`near`, `seeker`, the grid). Its numbers, worked out by hand, each to assert exactly or within 1e-4:
   - **Head-on, two circles**: a light circle (r 13.5) at (500, 500) moving (20, 0) against a heavy one (r 20.5) at (544, 500) gives t = 0.5, normal (-1, 0) or its sign by the convention.
   - **A graze**: the same pair with centres 34 apart sideways, at (500, 500) and (550, 534), moving (100, 0), gives None. At 33 apart it hits at about 0.41815.
   - **A corner**: a heavy circle at (568, 568) − (13.5, 60) moving (18, 80) gives t = 0.5, normal (−9, −40)/41 by the convention.
   - **Tiles**, on the map `....\n.M..\n....\n....`:
     - a heavy circle at (44, 55.5) moving (0, 8) is clear, though its box overlaps tile (1, 1); its `tile_contact` is 0.5;
     - a light circle at (30, 96) moving (41, 0) meets the face at 0.5, and moving (−33, 0) meets the map's edge at 0.5.
   - **Also**:
     - touching is free (`overlaps` false, `gap` 0) for circle–circle and circle–rectangle;
     - `gap`, `distance_to`, `range_to`, `covers` and `nearest_point` each against a rectangle and a circle;
     - a `should_panic` test for `corners`;
     - a scene turned about the circle (offsets 3-4-5) changes nothing;
     - a circle at any facing is the same shape.
   If a hand-worked number disagrees with the code, find which is wrong and say so in your report.

## Checks, once each at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --lib shape`; `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --test sim_golden` (green: nothing moves); `cargo test --workspace --test sim_movement` (green).

## Running beside you
**M15-AP2b10** (the approach to a firing position: `crates/sim/src/orders/`, `mover.rs`, `mover/`, `movement/follow.rs`, `paths/checks.rs`, `combat/turret.rs`, `tests/approach.rs`, `docs/movement.md`). Edit none of those; yours is `shape.rs` and its tests. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
The cherry-picked commit is yours: amend it; subject `M18-R2a: a circle in Shape, for round infantry` once done (WIP until then). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Any unit's shape** (the defs), **the collision's callers** (`movement::space`, crushing, the sidestep, area effects, `turret.rs`), **the client**, **a golden**, **a number**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the build's fixes; the normal's convention; the tests (each hand-worked number: agreed or not, and which was wrong); `corners`' callers; the checks (each, green or not).
