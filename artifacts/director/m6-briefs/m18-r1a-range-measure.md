# Task M18-R1a: Range from the attacker's centre: the measure, its tests (the first of three phases of M18-R1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one built at master's code and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a34f66421889607ae/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/combat.md > Range Measurement` (from the firing unit's or structure's centre to the target's shape; ground points from the centre; everything defined as weapon Range likewise; Proximity unchanged; Melee); `systems/controls/command_behaviors.md > Proximity` (unchanged), `> AttackingObject` (step 2); `systems/mechanics/garrisoning.md` (an occupant's Range from the garrison's centre, with a bonus); `factions/cults/structures/garrison.md` (Range bonus), `factions/gdo/structures/bunker.md`, `factions/cults/units/bastion.md` (Weapons inside; Range); `systems/mechanics/disable.md`, `systems/mechanics/damage_by_distance.md`; LeashRange in `factions/colonists/units/demolisher.md`, `shield_battery.md`, `psion.md`; the relay in `factions/syndicate/units/laser_battery.md`. The design's frame numbers are at 16 frames a second.

## The map
- **The measure today**: `shape::gap(a, b)` (`crates/sim/src/shape.rs` about 372: edge to edge); `Shape::distance_to(point)` (about 167) is a point's distance to a shape, `Shape::of(object)` an object's shape (about 95).
- **Range's family** (move to the centre): `combat/phases.rs` (`gap` about 329, `reaches` about 372, `reaches_point` about 377), `combat/targeting.rs` (`reaches` about 136, `reaches_point` about 149), `orders/world/scan.rs` (`reaches` about 86), `orders/travel.rs` (`in_range` about 310), `orders/engage.rs` (pursuit braking's look-ahead), `orders/throw_grenade.rs` (`in_range` about 54), the casts (`sim/cast_on.rs`, `orders/cast_on.rs`), `relay.rs`, `disable.rs`, `tether.rs`, the leashes (`grep -rn -i 'leash' crates/sim/src --include=*.rs | grep -v tests | head`), damage by distance (`combat/phases/` and its tests' `damage_by_distance.rs`). Check each: some may be Proximity.
- **Not Range** (unchanged): Proximity (the gathering orders `orders/gather/`, `orders/world/gathering.rs`, `spot_work.rs`, `sim/spot_work.rs`, `sim/network/entries.rs`, `orders/reach.rs`), the movement code (`movement/`), the glider's pass distance (`movement/glider.rs`: the design keeps it).
## Goal, in this order (amend the commit after each; stop at the end of goal 3)
1. **Range from the centre**: one measure, the distance from the attacker's centre to the target's shape (`Shape::distance_to`), for every check of Range's family: attacks, MinRange, acquisition (check it is already from the centre), casts, LeashRange, the Laser Battery's relay, the EMP Grenade's reach if it is a weapon Range, damage by distance, pursuit braking's look-ahead; a ground point from the centre. **Melee** keeps its 8 su gap edge to edge: the design's radius + 8 su from the centre is the same for a round attacker, and making every melee attacker round is a later phase's. Proximity and the movement code unchanged; the ElevationModifier as before.
2. **Tests of the measure** (the design's Verification and the family): a Demolisher alone on level ground sees a target at the far end of its Range and keeps attacking; a long vehicle's target ahead of it is in Range or not the same after it turns 90° in place; MinRange from the centre; a cast at its range from the centre; a ground point from the centre; damage by distance from the centre.
3. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`: it cuts a whole run's later failures), then `grep -c FAILED` and `grep -c 'test result'` on it (the test binaries, about 35), and `grep FAILED` for the list. A lib test (`crates/sim/src/`) that pinned the edge-to-edge reach: move it to what the rule gives, checked by hand (the attacker's reach drops by its extent along the line to the target), its doc saying so. The integration tests' and the goldens' failures: list them in your report with what you found of each (moved as the rule predicts, or not explained), unfixed: the last phase moves them. A failure the rule doesn't explain is a fault: report it.

## Checks, once each at the end
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M15-SM3f** or **M15-SM3g** (infantry's turn and walked moves: `movement/`, their tests; it re-records goldens: the Director merges the two). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is Range's measure and its tests.

## Commit
One commit, `WIP M18-R1: Range from the attacker's centre; the garrisons' range bonuses` (it stays `WIP`: the next phases add the garrisons, the goldens and the docs), amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The garrisons' bonuses** (`OccupantFire`: the next phase's; an occupant's fire keeps its measure's caller as it is but for the move to the centre), **infantry's shapes** (round, a later phase's), **melee's measure** (above), **Proximity**, **the approach planner**, **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the measure (the function; each caller moved; each left as it is and why: Proximity, melee, movement); the new tests (each, green or not); the lib tests moved (how many, why); the full run's other failures (count by target; any not explained, each with what you found); fmt and clippy; any gap.
