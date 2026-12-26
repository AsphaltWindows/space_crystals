# Task DE1: the Demolisher's numbers; the Lancer and the Raptor unarmoured

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The Demolisher gets its final numbers, the last treaded vehicle's pass, and the Lancer and the Raptor lose their placeholder armour. The spec is `factions/colonists/units/demolisher.md` (the Range constraint, TurretAttributes, AttackAttributes, Placeholder stats), `factions/colonists/units/lancer.md` and `factions/gdo/units/raptor.md` (their armour lines), `systems/mechanics/damage_ramp.md > Rules` and `systems/combat.md > Range Measurement`. Read the Demolisher's sections whole.

| Demolisher | Was | Set |
|---|---|---|
| Silhouette | 80 × 56 | **128 × 80** (one `LENGTH`, which its treads also turn by) |
| MaxHP + MaxShields | 400 + 200 | **250 + 20** |
| PointArmor (FullArmor) | 3 | **0** (so 0); Adaptive Plating's +1 a level kept |
| TrackWidth | 44 | **68** (treads 12 each) |
| Acceleration, Deceleration | 76.8, 256 su/s² | **160, 320** su/s² |
| ReverseMaxSpeed | 28 su/s | **160** su/s |
| Damage, ramp | 6, +1.2 a hit up to 18 | **2**, **+2 a hit, no cap** (2, 4, 6, …) |
| Aim, Firing, Cooldown, Reload | 0.125, 0.0625, 0.0625, 0.25 s | 0.125, 0.0625, 0.0625, **0.5** s (one hit every 0.75 s) |
| Energy Weapons a level | +1 | **+2**, added to every hit (level 1: 4, 6, 8, …) |
| Range, SightRange, MaxSpeed, BeaconCapacityCost | 8, 8, 160, 4 | unchanged |

- **Lancer** and **Raptor**: PointArmor 1 → **0** (FullArmor 0). Each keeps its +1 a level upgrade.
- **Aiming** is already in master: the Demolisher has no turret (TurnAngle 0), aims with its hull towards the target's centre every tick, and fires while its line straight ahead crosses the target's footprint; Range is measured along the line between centres to the target's edge; a vehicle closing on a target that isn't moving away starts its stop one look-ahead early. Read how before writing the tests: `crates/sim/src/combat/turret.rs` (`hull_turn` ~138), `combat/targeting.rs` (`fires_along` ~174), `shape.rs` (`ray_entry` ~314, `line_range_to` ~338), `orders/engage.rs` (`stops_ahead` ~311). At its Deceleration of 256 the Demolisher stops about 42 su inside Range on a still Bunker; at 320 the design's arithmetic gives about 30.
- **The Range constraint's test**: `crates/sim/tests/demolisher.rs` keeps `it_burns_a_bunker_of_rocketmen_down_from_beyond_their_reach` ignored. The design settles it the other way: positioning is the player's. Replace it with two tests (goal 4).
- **Leave alone**: costs, build time and prerequisite (set already); the aiming rule and the approach look-ahead themselves; every other unit's numbers; the sprites.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the tests that touch these units as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0ffeb3c70f49d670/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none -E 'test(/demolisher|lancer|raptor|ramp|tracked/)' > target/de1_base.txt 2>&1`

## The map
- **The defs**: `crates/sim/src/defs/colonists/units/demolisher.rs` (`LENGTH`, `DEMOLISHER`, its def test), `defs/colonists/units/lancer.rs`, `defs/gdo/units/raptor.rs`.
- **The ramp**: `crates/sim/src/combat/ramp.rs` and `combat/ramp/tests.rs` (`RampDef { step, cap }`; the Lancer's is the model).
- **Tracked movement**: `MovementAttrs::SpeedTurnRadius` and its spin (`spin_rate`); tests in `crates/sim/tests/tracked/` (in `sim_movement`).
- **Tests**: `crates/sim/tests/demolisher.rs` (in `sim_gdo_colonists`; `crates/sim/Cargo.toml` has `autotests = false`), `combat_range.rs`, `approach.rs`; the Colonists goldens in `sim_golden` (`crates/sim/tests/golden/`): re-record a golden your change moves with `SC_BLESS=1`, check it green without, and check its scene checks still hold.
- **The client**: `crates/game/src/kinds/colonists/demolisher.rs`; the selection box and click follow `half_extents`.
- **Docs**: grep `docs/architecture` for the Demolisher's numbers (`combat.md`, `production.md`, `sim-scenarios-and-tests-factions.md`).

## Your goals, in this order (one commit of your own, `DE1: the Demolisher's numbers; the Lancer and the Raptor unarmoured`, amended after each)
1. **The base**: your first command's output.
2. **The numbers**: the table and the two armour lines, with the def tests updated.
3. **Tests in the sim**, one each, from the design's numbers:
   - (a) a new Demolisher has 250 HP and 20 Shields, and a hit takes its full damage (no armour);
   - (b) its selection box and collision are 128 × 80;
   - (c) a stopped Demolisher turns 180° in place in about 1.1 s;
   - (d) from rest it reaches 160 su/s in about 1.0 s; from full speed it stops in about 0.5 s over about 40 su; on a Reverse order it backs away at up to 160 su/s;
   - (e) its beam held on one unarmoured target deals 2, 4, 6, 8, … at 0.75 s intervals, and its 30th hit 60; the target leaving its line straight ahead restarts the ramp at 2; with Energy Weapons level 1 the hits run 4, 6, 8, …;
   - (f) a Seeker hit face-on on a Lancer with its Shields down, and on a Raptor, deals 3.75.
4. **The Range constraint**, replacing the ignored test:
   - (a) **corner**: a Demolisher moved to a Rocketman Bunker's diagonal, about 600 su from its centre, then given an Attack on it, fires without moving and takes no hits;
   - (b) **head-on**: ordered to attack the Bunker head-on from far off, it coasts into the Rocketmen's reach and trades fire with them.
   If (a) can't hold at any spot on the diagonal, stop and report the distances you measured rather than tuning anything.
5. **What moved**: re-stage the tests and goldens your change moves, keeping each claim.
6. **Docs**: `docs/architecture` where the Demolisher's, the Lancer's or the Raptor's numbers are described.
7. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters. Measure it: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` must print no comment or doc line;
   - `git diff HEAD~1 -- crates docs | grep '^+' | grep -nE '\bQ[0-9]{4}\b|\bslices? [A-Z][0-9]'` finds nothing.

## Running beside you
Other agents work on master in their own worktrees: RM1 (the Drone's, the Observer's and the Transporter's numbers and their diamond Silhouettes), CB1 (the Shield Battery's turning cabin for casts). The Director merges, and re-records a golden that both you and another merge move. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch**, not the whole suite. `cargo fmt` runs at once, without the lane.

## Commit
Keep one commit of your own and amend it as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each later goal. The message gives:
- the numbers set;
- the tests added, and the two that replace the ignored one;
- what was re-staged;
- the goldens re-recorded.

If the Director asks you to stop, amend what you have, start the subject with `WIP `, and report what is left.

## Don't
- **Out of scope**: costs, build times, prerequisites, the aiming rule, the approach look-ahead, other units' numbers, the sprites and the render tool, the design, `artifacts/`, `art/`.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave runs going when you report.

## Report
At most 10 lines:
- the base;
- the numbers;
- the measured turn, acceleration, stop and reverse;
- the ramp's hits;
- the corner and head-on tests, with the distances;
- what moved and the goldens;
- the checks.
