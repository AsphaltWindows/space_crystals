# Task RM1: the Robo Portal machines corner first, with their numbers

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The Colonists' three Robo Portal machines, the Drone, the Observer and the Transporter, get their final numbers and a new shape: each flies **corner first**, its square Silhouette **turned 45° to its facing** (a diamond whose corner leads), turning with the facing. The spec is `factions/colonists/units/drone.md` (Look; Silhouette; UnitBaseAttributes[HoverVehicle]; MaxHP, MaxShields, SightRange), `factions/colonists/units/observer.md > Placeholder stats` and `factions/colonists/units/transporter.md > Placeholder stats`. Read those sections whole, and `systems/units.md > Silhouette Rotation`.

| | Drone | Observer | Transporter |
|---|---|---|---|
| Silhouette | 36 × 36, turned 45° | 36 × 36, turned 45° | 48 × 48, turned 45° |
| HP + shields, armour | 30 + 10, 0 | 30 + 10, 0 | 50 + 10, 0 |
| Sight | 6 | 7 (unchanged) | 8 (unchanged) |
| Forward, sideways thrust (su/s²); drag | 345.6, 115.2; 2.4/s | 345.6, 115.2; 2.4/s | 288, 96; 2.4/s |
| Top speed; TurnRate | 192 su/s; 720°/s | 192 su/s; 720°/s | 160 su/s; 360°/s |
| SeparationRadius | — | 44 | 56 (unchanged) |

- The Drone's handling numbers are already these. Only its def's comment, which still speaks in per-frame terms, needs rewriting. The Observer and the Transporter change.
- **The diamond**: travelling straight, a 36 su one is about 51 su along and across (36 × √2), and a 48 su one about 68. Its area stays the square's. The Drone is a ground hover vehicle, so the diamond is its body in collision and in the ground pathing; it still passes one-tile gaps. The Observer and the Transporter are in the air: there the diamond is their shape wherever the air uses one (range measurement, the click, selection, separation if it uses the shape).
- **The client**: the selection outline, the click and the placeholder drawing show the diamond. The sprites come later from the Art Director.
- The method is yours. Polygon Silhouettes already exist (`Footprint::Trapezoid`, `Oval`, `RoundedRect`, `RoundedTrapezoid`, each with an `outline`), and they go through `Shape::polygon` and `movement::space`. A footprint of that kind for the turned square is one way to do it.
- **Leave alone**: every other square Silhouette (it stays axis-aligned as it is); every cost, build time and prerequisite (another agent has just set them); the Transporter's energy and Transport spell; the Observer's stealth and detection.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the tests that touch these units and shapes as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad3bef33bc098e43b/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none -E 'test(/drone|observer|transporter|silhouette|shape|robo_portal|gather/)' > target/rm1_base.txt 2>&1`

## The map
- **The defs**: `crates/sim/src/defs/colonists/units/{drone,observer,transporter}.rs`, each with its own def tests.
- **Footprints**: `crates/sim/src/defs.rs`:
  - `pub enum Footprint` (~405);
  - `ObjectDef::silhouette` (~792), `outline` (~825), `area` (~839), `silhouette_turns` (~866), `half_extents`.
- **Shapes**: `crates/sim/src/shape.rs` (`Shape::silhouette` ~149, `Shape::polygon`), and `crates/sim/src/movement/space.rs` (`Space::of`, `shape_at`), the moving body in collision.
- **Drag movement**: `crates/sim/src/movement/drag.rs` and `movement/drag/tests.rs`.
- **The client**: these read `half_extents` and draw or hit-test boxes (grep `half_extents()` in `crates/game/src`):
  - `selection/pick.rs` (the click, ~102);
  - `selection/markers.rs` (the selection outline, ~240);
  - `object_render/units.rs` (the placeholder body, which turns only if `silhouette_turns`, ~26–31);
  - `path_overlay.rs` (frames `Shape::silhouette`).
- **Tests**:
  - `crates/sim/tests/` (`autotests = false`; programs in `crates/sim/Cargo.toml`): `sim_gdo_colonists` holds `transporter`, `sim_economy` holds the gathering scenes, `sim_movement` holds `oriented`;
  - goldens in `sim_golden`. A Colonists golden may move with the Drone's shape: re-record with `SC_BLESS=1`, check green without it, and check its scene checks still hold;
  - the client's tests in `crates/game/tests/`.

## Your goals, in this order (one commit of your own, `RM1: the Robo Portal machines corner first, with their numbers`, amended after each)
1. **The base**: your first command's output.
2. **Toughness and sight**: the table's HP, shields and sight, with the def tests updated.
3. **Movement**: the Observer's and the Transporter's thrusts, drag and TurnRate, and the Observer's SeparationRadius. Tests, measured in the sim:
   - (a) a Drone reaches about 90% of 192 su/s in about 1 s;
   - (b) an Observer keeps pace with a Drone (192 su/s) and turns as fast;
   - (c) a Transporter travels at 160 su/s, turns a half-circle in 0.5 s, and drifts to a stop in about 1 s, as a Drone does.
4. **The diamond**, in the sim, with tests:
   - (a) a Drone moving east has a corner leading east, and its shape is about 51 su along and across;
   - (b) it turns with the facing (facing north-east, its sides lie along the axes);
   - (c) a Drone drives through a one-tile gap between two structures;
   - (d) a Drone's collision against a wall uses the diamond, not the box around it (a point inside the box but outside the diamond doesn't touch);
   - (e) the Observer's and the Transporter's shapes are their diamonds (68 su along for the Transporter);
   - (f) the area, and so FullArmor, stays the square's.
5. **The diamond in the client**: the selection outline, the click and the placeholder body, with a test each (a click just off the diamond, inside the old box, misses it). Add a screenshot of a selected Drone moving east to `target/rm1_drone.png` and give its path in the report.
6. **What moved**: re-stage the tests and goldens your change moves, keeping each claim.
7. **Docs**: the Drone's def comment in per-second terms; `docs/architecture` where the Silhouette footprints are described (find it with grep).
8. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters. Measure it: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` must print no comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: R4 (the client's sprite layers: raised barrels drawn over units, and a click on a raised barrel, in `selection/pick.rs` among others: keep your change there to the Silhouette test), AIM1 (aiming and range along the line of fire, in the sim's combat), and CC1 (the Colonists' costs, including the `RECIPE` consts and their tests in `observer.rs` and `transporter.rs`: leave those to it). The Director merges, and re-records a golden that both you and another merge move. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch**, not the whole suite. `cargo fmt` runs at once, without the lane.

## Commit
Keep one commit of your own and amend it as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each later goal. The message gives:
- the numbers set;
- how the diamond is built and where it is used;
- the tests added;
- what was re-staged;
- the goldens re-recorded.

If the Director asks you to stop, amend what you have, start the subject with `WIP `, and report what is left.

## Don't
- **Out of scope**: costs, build times, prerequisites, other units' shapes or numbers, the sprites and the render tool, the design, `artifacts/`, `art/`.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave runs going when you report.

## Report
At most 10 lines:
- the base;
- the numbers;
- the diamond: how it is built and where it is used;
- the measured speeds, turns and stops;
- the tests added;
- what moved and the goldens;
- the screenshot's path, and the checks.
