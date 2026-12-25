# Task HH1: the Hand of Heaven's pass; the Blight's poison ticks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The Designer has finished the Hand of Heaven's numbers pass and settled the Blight's poison ticks. Build all of it.

The design is the spec:
- `factions/cults/units/hand_of_heaven.md`: Look, AttackAttributes (the Flight bullet, the phase profile), TurretAttributes, Payloads: Smite and Blight, Placeholder stats;
- `systems/combat.md > ProjectileSpeed` (its fixed-flight exceptions);
- `systems/mechanics/blight.md` (The patch: its overlap bullet; Poisoned: its Ticks bullet).

The change entries that led there, for orientation only (the docs win where they differ), are in `artifacts/designer/changes/`: 1080, 1081, 1082, 1084–1088, 1090–1098. 1089 is superseded by 1091, and 1088's 150 by 1091's 250.

The values, as the docs give them (check each against the doc):
- **Size**: Silhouette 128 × 80 (rectangle; one `LENGTH` constant for its footprint and its movement, as the other tracked defs do). Treads 16, TrackWidth 64: spin about 172° a second at rest under law F.
- **Movement**: MaxSpeed 192 su/s; Acceleration 192 su/s²; Deceleration 384 su/s²; ReverseMaxSpeed 192 su/s.
- **Toughness**: MaxHP 240; PointArmor 0 (FullArmor 0); Welded Armor +1 PointArmor a level (unchanged).
- **Sight and cost**: SightRange 7; 3 Recruits + 150 Space Crystals, 30 s, Unit Control 3 (check that the build has these).
- **Smite**: Damage 250 over AoERadius 48 su. Range 11, MinRange 3 (from its centre to the target's edge). The landing spot is locked at the end of Aiming, as built.
- **Phases**: AimDuration 2 s (64 ticks), Firing 0.125 s (4), Cooldown 0.25 s (8), Reload 2.625 s (84): one missile every 5 s. The flight is not part of the cycle.
- **Flight**: a fixed 3 s (96 ticks) at every distance within Range, the Blight missile too. Use the fixed-fall mechanism the Specter's bomb uses (`AttackAttrs::fall_ticks`, `combat::projectiles::flight_of`), not a ProjectileSpeed.
- **Turret**: TurnAngle 20° total (unchanged), TurnRate 180°/s.
- **Blight Payload**: the patch's radius is 96 su, its own number, not derived from the Smite's AoERadius. Its lifetime is 12 s.
- **Blight layers** (`systems/mechanics/blight.md > The patch`): overlapping patches stack as layers. Pick-up sums over every layer under the object's shape, cleaning removes every layer under it, and each layer keeps its own expiry. Check that the build does this; fix where it doesn't.
- **Poison ticks** (`systems/mechanics/blight.md > Poisoned`): 3 HP every 0.75 s (24 ticks), counted from the start of an object's blight timer, straight to HP (armour ignored, Shields bypassed), plus a partial tick when the timer runs out between ticks. A timer that reaches 0 and is later refilled starts its ticks afresh. This replaces the continuous HP a second in `blight::poison`.
- **The client**:
  - the missile is drawn on a parabola from launcher to landing spot, rising and falling over its 3 s. With a fixed time its peak can be the same at every distance. Pick the peak height as a named placeholder constant and say what you chose.
  - The raise and lower of the missile during Aiming needs the Art Director's animation: leave it out, and leave out the raised-barrel drawing layer too, which is a later task.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the Hand of Heaven's and the Blight's tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a717fdb59d23929f4/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo test --workspace --lib -- hand_of_heaven blight 2>&1 | grep -E '^error|FAILED|panicked|^test result' > target/hh1_base.txt`

## The map
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml` (find the Hand of Heaven's and the Blight's with `grep -rln 'hand_of_heaven\|blight' crates/sim/tests/*.rs`).
- The def: `crates/sim/src/defs/cults/units/hand_of_heaven.rs` (its stat test pins the numbers; ~76 `projectile_speed`). Another tracked def's `LENGTH` and TrackWidth for the pattern: `crates/sim/src/defs/gdo/units/laser_battery.rs` (the same size).
- Flight: `crates/sim/src/combat/projectiles.rs` (~86 `flight_ticks`, ~95 `flight_of`, `AttackAttrs::fall_ticks`); the Specter's def for a fixed fall.
- The Blight: `crates/sim/src/blight.rs` (`Patch`, `Blights`, `Poisoned`, `poison`, `PARTS`), `crates/sim/src/sim/blight.rs`.
- The client: `crates/game/src/combat_effects/projectiles.rs` (`Flight::height`, `ARC`; a missile is drawn flat at muzzle height today), `crates/game/src/kinds/cults/hand_of_heaven.rs`.
- The approach rule: it turns its hull, in place when faster, to bring a target inside its 20° arc. Code is `crates/sim/src/orders/approach.rs` and `approach/`; its tests are `orders/approach/tests.rs`, `orders/tests/pursuit.rs` and `crates/sim/tests/approach.rs`. Many of those scenes were just re-staged for the Hand of Heaven's speed. Your numbers will move them again.
- Floats: the methods `crates/sim/clippy.toml` disallows have deterministic twins in `crate::math`.

## Your goals, in this order (one commit of your own, `HH1: the Hand of Heaven's pass; the Blight's poison ticks`, amended after each)
1. **The base**: your first command's output.
2. **The def**: every value above, in the def and its stat test (FullArmor 0 by the area rule; spin about 172° a second; the 5 s cycle; the fixed 96-tick flight).
3. **Verification as tests** (their scenes in the Hand of Heaven's tests):
   - (a) a missile fired at a target at MinRange and one at full Range both land 96 ticks after launch;
   - (b) an attack ordered on a target outside its front 20°: the hull turns until the target is within 10° of straight ahead, then it aims and launches;
   - (c) a direct Artillery Rig shell (the whole Hand of Heaven inside the blast) kills a fresh one;
   - (d) three centred Rocketman missiles kill it, and two from behind (×1.25);
   - (e) a missile every 160 ticks while a target stays in Range;
   - (f) the turret crosses its 20° in about 0.11 s.
4. **The Blight**: the layers checked (a test each for the pick-up sum, the cleaning, and separate expiries). The ticks rebuilt, with tests:
   - 3 HP at 24, 48, … ticks from the timer's start;
   - a partial last tick when the timer ends between ticks, by its share;
   - a refilled timer restarting its count;
   - armour and Shields not touching it;
   - stasis holding it as today.
   The patch's 96 su decoupled from the AoERadius, with a test that a Blight missile lays 96 su.
5. **The client's arc**: the parabola for the Hand of Heaven's missile, with a client test that it is highest halfway, at the same height for a short and a long shot, and at the ground at both ends. Other missiles stay as they are.
6. **Anything that moved**:
   - Re-stage the approach and pursuit scenes test-only, keeping what each name and doc comment claims (the rule TV2 followed). Say for each what you changed. If a claim can't be staged at the new numbers, leave it ignored with its reason and report it.
   - Settle any other failing test from its cause, and list it.
   - Record the goldens: `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, then again without it, green, scene checks held or re-derived and named. Then run `cargo test --workspace --test game replay::golden_games_play_back_in_the_client`.
7. **The docs**: `docs/architecture/` where it gives the Hand of Heaven's numbers or the poison's rule (`grep -rn -i 'hand of heaven\|blight\|poison' docs/architecture | cut -c1-160`). Regenerate `docs/playtest/` if its generator covers these.
8. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: **PR2** (the Outpost's orientation and the Prospector's turn, being merged: `vehicle_deploy`, `economy/army.rs`, the client's placement ghost), **EC1** (tests and docs: two Agents at a flush patch, the Drone figures) and **EN1** (two walkers at a door: `movement/stuck.rs`, `orders/enter.rs`). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch** (by name or module filter), not the whole suite: each full run holds the one lane for minutes and other agents wait behind it. `cargo fmt` runs at once, without the lane.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each goal after it. Its message gives the numbers as built, the Blight's rules as built, the tests added, the tests moved and why, and the goldens recorded. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Other units' numbers**, the Demolisher (its bunker test stays ignored), the turning law, the speed plan's or the approach planner's rules, the pursuit margin, the design.
- **Automatic reversing**, anywhere: reversing is the player's alone.
- **The raise and lower animation and the raised-barrel layer**: later, with the art.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words: the design-citation tests fail on a copied run of ten words and on design text after a citation.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the base;
- the numbers as built, and anything in the build that differed from the docs;
- the Blight: the layers as found and fixed, the ticks as built;
- the client's arc and its peak;
- the tests added; each re-staged scene in a few words, and any left ignored with its reason;
- the goldens; the checks.
