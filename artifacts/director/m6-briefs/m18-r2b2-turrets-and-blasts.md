# Task M18-R2b2: round infantry, step 2 (cont.): turrets and blasts measure a circle, and the full run's list

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phase's commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick 69278c208 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac07a886833d82cce/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
- `systems/units.md > Infantry by faction`: infantry Silhouettes are near-circles, LightInfantry 27 su across (radius 13.5), HeavyInfantry 41 su across (radius 20.5). Each infantry unit's design file gives its own (`grep -n -i 'silhouette' FILE`):
  - the Peacekeeper, Rocketman, Field Engineer and Drone Operator (`factions/gdo/units/`), and the Drone Operator's drone, 27 su (`drone_operator.md`);
  - the Recruit, Militant, Gunner and Disciple (`factions/cults/units/`);
  - the Agent, Guard and Grenadier (`factions/syndicate/units/`);
  - the Legionnaire in both forms, the Slinger in both forms (the Rifle form's Physical profile is the Missile form's) and the Psion (`factions/colonists/units/`).
  The design files are the list.
- The Director's call: a true circle.
- A round Silhouette is the same at every facing (`systems/units.md > UnitCollision > Silhouette Rotation`). Collision, crushing, range measurement and proximity use it (`systems/combat.md > AttackAttributes > Range Measurement`). Area damage (`systems/combat.md > AoEDamage`): a unit's damage share = Attack Damage × (unit overlap area / AoE area); effective armor = FullArmor × (unit overlap area / unit total area); the overlap fraction = unit overlap area / unit total area.

## What is done (commit `69278c208`, WIP: it builds; no tests run)
- **`Footprint::Round { d }`** (`defs.rs` about 393) and `ObjectDef::radius()`. `silhouette()` gives a round unit's bounding square; a round Silhouette never turns. `Shape::silhouette` (`shape.rs` about 114) builds a circle for it.
- **17 kinds are round** (16 def literals; the Slinger (Rifle) takes `..SLINGER_DEF`):
  - 27 su: the GDO four, the Drone Operator's drone and the Cults four;
  - 41 su: the Syndicate three, both Legionnaires, the Slinger (Missile) and the Psion.
  The def tests pin `Footprint::Round` and cite their design files. Two shape tests were updated: `an_objects_shape_is_its_footprint_or_its_silhouette`, and `only_a_silhouette_...`, which now takes the Colonists' Drone as its square.
- **The client** has two arms added so the workspace compiles (`editor/objects.rs`: the `tile_size` match and `spawn_rect`). Nothing more there.
- **The callers were checked**: only `sim/holding/carriers.rs` about 352 needs a change. The rest stand:
  - the size class stays 1 for 27 and 41, so `mover.rs` 88 is unchanged;
  - `patches.rs` 108 takes half the length, which is the radius;
  - popups, the gate's footprint check, evacuation, release and entries use `Shape::bound_half` boxes, which for a round unit is its bounding square. That is conservative, and popups matches invariant I2.

## Goals, in this order (amend the commit after each; stop at the end of goal 3)
1. **Turrets and carriers measure a circle.**
   - A public `Shape::radius() -> Option<f32>` (`Form` stays private).
   - `carriers.rs` about 352: a round unit's passenger circle takes its own radius, not its bounding square's half-diagonal.
   - `combat::turret::Span::of` (about 153): a circle's bearings are its centre's ± `math::asin(r / distance)`. A turret inside the circle is treated as the rectangle's case is for a turret inside its box.
   - Add a lib test: a circle at distance 2r spans 30° each side.
2. **The blast's share of a round target** (`combat/area.rs`, `strike` about 170).
   - A round target's overlap area is the lens where the blast's circle and its own meet, and its total area is π r².
   - `lens(c1, r1, c2, r2)`:
     - each circle's segment beyond the chord is r² (π/2 − asin(x / r)) − x √(r² − x²), with x = (d² + r1² − r2²) / (2d) for the first circle and d − x for the second;
     - one circle wholly inside the other gives the smaller's area; circles apart give 0.
     - Use only `math::asin` and `math::sqrt`: the module stays deterministic.
   - Update the module docs.
   - Lib tests:
     - wholly inside gives π r², and apart gives 0;
     - two equal circles r apart give (2π/3 − √3/2) r²;
     - a small circle centred on a large one's edge is close to half its area.
   - `infantry_wholly_inside_...` (`combat/area/tests.rs` about 189) pins the Guard's old 36 × 36 square. Move it to the round Guard's area (π × 20.5², about 1320.25; the last phase worked out damage 26.3, and 25.3 after armour). Its doc gives the reason, citing the design.
3. **The full run's list.** Run `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`. Group the failures by program in your report. **Move no other test and re-record no golden**: the next phase sorts them, each with its reason.

## Checks, once each at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --lib shape`; `cargo test --workspace --lib area`; `cargo test --workspace --lib turret`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M15-AP2b12** (the approach to a firing position: `crates/sim/src/orders/`, `mover.rs` around `Mover::way`, `mover/`, `movement/follow.rs`, `movement/wheeled.rs`, `paths/checks.rs`, `tests/approach.rs`, `docs/movement.md`). Its commit also changes `combat/turret.rs` near the top and in `attrs_of`; yours there is `Span::of` alone. The contact step's work (`movement/collide/contact.rs`) is parked: don't edit it. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M18-R2b: the infantry round` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Move any other test or re-record a golden** (the next phase), **the client** beyond what compiling needs (M18-R3), **any number but the Silhouettes**, **the contact step's rules**, **the approach's files**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: `Span::of` and the lens share, with their tests; carriers; the full run's failures by program (a count each, and the names where there are few); the checks (each, green or not); any gap.
