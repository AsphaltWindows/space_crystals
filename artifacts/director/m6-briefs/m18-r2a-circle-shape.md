# Task M18-R2a: round infantry, step 1: a circle in `Shape`, no unit using it yet

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle worktree built at master's code, and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac38e0f77def2073b/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
- `systems/units.md > Infantry by faction`: infantry Silhouettes are near-circles, LightInfantry 27 su across (radius 13.5), HeavyInfantry 41 su across (radius 20.5). Each infantry unit's design file gives its own (`## Silhouette - near-circle, ...`). The GDO Drone Operator's drone is a 27 su near-circle too (`factions/gdo/units/drone_operator.md`).
- "Near-circle" means a circle at space-unit resolution or a close polygon. That is the Director's call: **a true circle**, a centre and a radius, in the same continuous geometry as the rectangles.
- Collision, crushing, range measurement and proximity all use the unit's shape. A round one is the same at every facing (`systems/units.md > UnitCollision > Silhouette Rotation`; `systems/combat.md > AttackAttributes > Range Measurement`).

## The goal (one goal; stop at its end)
Add a circle to `Shape` (`crates/sim/src/shape.rs`, 411 lines). Every method answers for it, and every pairing works: a circle with an axis-aligned rectangle, an oriented rectangle, another circle, and a point. **No unit uses it yet**: the defs, the collision's callers and the goldens are the next phase's, so nothing outside `shape.rs` moves.
- `Shape::circle(centre, radius)`. A field or an enum in place of `axis` is your call; `Shape` stays `Copy`.
- The methods (the module docs give each one's job):
  - `bound_half` and `bounds`: the square around it;
  - `overlaps`: strictly, so touching is free;
  - `gap`: 0 if they overlap, else the least distance between them;
  - `distance_to`, `range_to`, `covers`, `nearest_point`, `extent_toward`, `nearest_to`;
  - `sweep`: a moving circle against a standing shape, and a moving shape against a standing circle, the first touch along the move and its normal;
  - `clear_on` and `tile_contact`: a circle against a nav grid's blocked tiles, exact, not its box.
  - `corners` has no meaning for a circle. Make it unreachable there, or have its callers not ask; say which in its doc.
- The arithmetic uses only + − × ÷ and square roots, the same on every machine, as the module docs require. A rectangle's and an oriented rectangle's arithmetic stays exactly as it is: no square shape moves by a rounding.
- **Lib tests** (`shape.rs`'s tests module, or a `shape/tests.rs`), each with its exact numbers: each method and each pairing; touching isn't overlapping; a sweep that grazes, one that hits head-on, one that misses; a circle against a blocked tile's corner and its face; a circle turned (its facing changes nothing).
- The module docs: a paragraph on round shapes, citing the design.

## Checks, once each at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --lib shape`; `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --test sim_golden` (green: nothing moves); `cargo test --workspace --test sim_movement` (green).

## Running beside you
- **M15-AP2b9**, the approach to a firing position: `crates/sim/src/orders/`, `mover.rs`, `mover/`, `movement/follow.rs`, `paths/checks.rs`, `combat/turret.rs`, `tests/approach.rs`, `docs/movement.md`.
- **MC-2b**, the comment rule: `docs/playtest/`, `design_citations/`, a few test files.
Edit none of those; yours is `shape.rs`. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M18-R2a: a circle in Shape, for round infantry` (while unfinished: `WIP M18-R2a: ...`). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Any unit's shape** (the defs), **the collision's callers** (`movement::space`, crushing, the sidestep, area effects), **the client**, **a golden**, **a number**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the representation; each method's answer for a circle (one line for the lot, the hard ones named); the tests; the callers of `corners` and what they do with a circle; the checks (each, green or not).
