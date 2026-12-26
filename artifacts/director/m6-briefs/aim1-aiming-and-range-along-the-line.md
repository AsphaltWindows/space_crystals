# Task AIM1: aiming turret then hull at the centre; range along the line of fire; the approach look-ahead

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
Three linked rules for every attacking unit. Each design section below is the spec; read each one whole.
- **Aiming: turret first, then hull; always at the centre** (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`, step 2's Aiming bullets; `systems/units.md > TurretAttributes`; `systems/mechanics/damage_ramp.md`):
  - A unit aims with its turret where the turret's arc allows. When the target is beyond the arc, it turns its hull to bring it back within reach. It re-plans its approach (step 4) only when the target leaves Range or the hull can't follow.
  - Units with no turret, or with a 0° turret, always aim with the hull.
  - While it attacks, the turret (or the hull) turns towards the target's **centre** every frame, at its own turn rate.
  - It **may fire** whenever its current line of fire (the turret's direction, or the hull's facing for a 0° or no turret) meets the target's shape within Range and beyond MinRange.
  - A unit on a plain Move keeps its hull on its path; only its turret fires (`systems/controls/behaviors.md > TurretAutonomousScanning`).
  - What a shot hits is unchanged.
  - A damage ramp (the Lancer's) resets when the line stops crossing the target; for a 0° weapon, that is its line straight ahead.
  - The Demolisher's TurnAngle 60 → **0**, with no turret TurnRate (`factions/colonists/units/demolisher.md > TurretAttributes`); only this value now, its other numbers come later.
- **Range along the line of fire** (`systems/combat.md > Range Measurement`, the Firing bullets and the reworded Big targets; `systems/controls/behaviors.md > TurretAutonomousScanning`):
  - Firing: cast a ray from the attacker's centre along its current aim. Its **first meeting with the target's shape** must be within Range and beyond MinRange. This replaces "nearest point within Range" for firing.
  - The approach (AttackingObject's firing positions) and auto-targeting use the ray **from centre to centre**, with the same test, so no unit picks or approaches a target it then can't fire at.
  - The rules cover every attack, melee (reach = radius + 8 su from the centre, along the line) and garrison occupants (from the garrison's centre).
  - **Unchanged** (they keep the nearest-point measure): ground-location targets, cast ranges, leashes, the Laser Battery's relay, sight.
- **Approach look-ahead** (step 4's bullet of that name): a **vehicle** closing on a target that is **not moving away** brakes from the frame in which, at current velocities, the target **will be in Range within the next 1/16 s**, and keeps braking to a stop.
  - It applies to step 3's stop and to Pursuit braking alike.
  - A target moving away keeps Pursuit braking as written, its Margin included. If the target starts moving away during the stop, Pursuit braking takes over.
  - Infantry, gliders and MinRange are unchanged.
  - Every vehicle's stop against buildings and standing units moves about one Margin nearer the edge of Range, and tests of stopping points shift by that much.

The method is yours: the ray-against-shape intersection (circles, rectangles and polygons in `shape.rs`), how hull aiming hands over to and from the turret, and how the approach planner's firing-position test changes. Keep the sim deterministic (no hash-order or float-order dependence).

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the combat, approach and aim tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a65380b6e94ec848e/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run -p sc_sim --no-fail-fast --show-progress none -E 'test(/approach|aim|combat|pursuit|ramp|target/)' > target/aim1_base.txt 2>&1`

## The map
- **Shapes**: `crates/sim/src/shape.rs` (`range_to` ~302, `nearest_point` ~323), `shape/polygon.rs`.
- **The arc and fire checks**:
  - `combat/turret.rs` (`in_arc` ~105, the turret's turning);
  - `combat/phases.rs` (`in_arc` ~413, the Aim/Firing phases);
  - `combat/targeting.rs` (`within_range` ~122, auto-targeting);
  - `combat/ramp*` (the damage ramp);
  - `combat/occupants*` (garrison occupants);
  - `orders/travel.rs` (`in_range` ~315);
  - `orders/world.rs` (`in_arc` ~251).
- **The approach**: `orders/approach.rs` (firing positions, its plan), `orders/aim.rs`, and Pursuit braking. Find it from `margin` in `orders/approach.rs` and `movement/`.
- **Tests**:
  - `crates/sim/tests/` (`autotests = false`): the programs and their modules are listed in `crates/sim/Cargo.toml`. The combat scenes are in `sim_combat`, the approach and pursuit scenes in `sim_movement`'s modules, the Demolisher in `sim_combat` (`demolisher.rs`).
  - Goldens: `sim_golden`. Re-record with `SC_BLESS=1`, then check green without it, and check each re-recorded golden's scene checks still hold.
- **The design-citation tests** (`sim_game`'s `design_citations`) fail on a comment that copies ten words of the design. The design's new Range Measurement and Aiming bullets are long, so phrase comments in your own words.

## Your goals, in this order (one commit of your own, `AIM1: aiming turret then hull at the centre; range along the line of fire; the approach look-ahead`, amended after each)
1. **The base**: your first command's output.
2. **Range along the line of fire**: the ray test and its use in firing, the approach and auto-targeting, melee and garrison occupants, with the unchanged measures kept. Tests:
   - (a) a round target: a Rocketman fires from the same distance as before;
   - (b) a long building at an angle: the unit stops a little closer than Range to the nearest corner, where the line to the centre enters farther away, and it never starts firing and then stops while re-centring;
   - (c) a target just beyond Range along the line to its centre: no fire; the unit moves closer first;
   - (d) melee reach along the line;
   - (e) a garrison occupant measured from the garrison's centre;
   - (f) a cast range and a leash keep the nearest-point measure.
3. **Aiming**: turret first, then hull; tracking at the centre every frame; fire permission by the line of fire; the plain Move unchanged; the ramp's reset by the line; the Demolisher's TurnAngle 0. Tests:
   - (a) a turret unit (a Lancer) whose target moves beyond its arc turns its hull to keep it, rather than stopping fire;
   - (b) a turret unit on a plain Move doesn't turn its hull towards targets, and its turret fires at what it can reach;
   - (c) sideways drift: a Demolisher attacking a building keeps firing while the building is anywhere on its forward line, and when nudged sideways by a collision it re-centres without its ramp resetting while the line still crosses the building;
   - (d) slow crossing: a Demolisher attacking an infantry unit walking across its front at range turns its hull to follow and keeps firing;
   - (e) fast crossing: a unit circling a Demolisher fast at close range slips off its line and resets the ramp;
   - (f) the aim homes on the centre while it fires on an edge.
4. **The approach look-ahead**. Tests:
   - (a) a Demolisher at full speed on a still Bunker begins braking just before the Bunker enters Range and stops about 30 su inside it, not about 50 (measure it, and give both numbers in a comment of yours, measured, not quoted);
   - (b) a vehicle chasing a fleeing target keeps following without stopping;
   - (c) an infantry unit stops the moment its target comes into Range.
5. **What moved**: re-stage every test your change moves, keeping each one's claim. Never weaken an assertion to pass; if a claim no longer holds, say which and why. Re-record the goldens that move.
6. **Docs**: `docs/architecture/combat.md` and `docs/architecture/tick-pipeline.md` where the order or the measure changes; module docs of what you touch.
7. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters. Measure it: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` must print no comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: **R4** (client drawing order and picking: `coords.rs`, `sprites/`, `selection/pick.rs`, the render tool); **CC1** (the Colonists' costs: `defs/colonists/`, `defs/research.rs`, `economy*`, `sim/producers.rs`, `sim/stage_upgrades.rs`, `command_ui/`, Colonists goldens); **TN1** (Tier 2+ Tunnel pairs: `network*`, `sim/network/`, the Syndicate's tunnel tests). The Director merges, and re-records a golden that both you and another merge move. The Designer is still settling the Demolisher (its size, beam and costs come in a later task). Don't change its other numbers. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch**, not the whole suite. `cargo fmt` runs at once, without the lane.

## Commit
Keep one commit of your own and amend it as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each later goal. The message gives:
- the ray test;
- the hull-aiming handover;
- the look-ahead;
- the tests added;
- what was re-staged and why;
- the goldens re-recorded.

If the Director asks you to stop, amend what you have, start the subject with `WIP `, and report what is left.

## Don't
- **Out of scope**: the client (beyond what a renamed sim function forces), any unit's numbers other than the Demolisher's TurnAngle, the design, `artifacts/`, `art/`.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave runs going when you report.

## Report
At most 12 lines:
- the base;
- the ray test and where it's used;
- the hull aiming;
- the look-ahead, with the Demolisher's measured stop;
- the tests added;
- what moved, and any claim that no longer holds;
- the goldens, and the checks.
