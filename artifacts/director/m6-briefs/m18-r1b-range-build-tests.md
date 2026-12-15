# Task M18-R1b: Range from the attacker's centre: the build, the measure's tests, the lib tests it moves (the second of four phases of M18-R1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at nearly its code) and build, in the background:
`git cherry-pick 6f702e9db && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a44f15ea91486999b/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/combat.md > Range Measurement` (from the firing unit's or structure's centre to the target's shape; ground points from the centre; everything defined as weapon Range likewise; Proximity unchanged; Melee); `systems/controls/command_behaviors.md > Proximity` (unchanged), `> AttackingObject` (step 2); `systems/mechanics/garrisoning.md` (an occupant's Range from the garrison's centre, with a bonus); `factions/cults/structures/garrison.md` (Range bonus), `factions/gdo/structures/bunker.md`, `factions/cults/units/bastion.md` (Weapons inside; Range); `systems/mechanics/disable.md`, `systems/mechanics/damage_by_distance.md`; LeashRange in `factions/colonists/units/demolisher.md`, `shield_battery.md`, `psion.md`; the relay in `factions/syndicate/units/laser_battery.md`. The design's frame numbers are at 16 frames a second.

## What is done (commit `6f702e9db`, WIP, **never compiled**)
- **The measure**: `Shape::range_to` (`crates/sim/src/shape.rs` about 183: from the attacker's centre to the target's shape); `combat::range_distance` (`combat/targeting.rs` about 136, re-exported) applies it to an attack and keeps `Shape::gap` for melee; `reaches` (about 150) uses it; `reaches_point` measures a ground point from the centre. The free `shape::gap` is gone.
- **Moved to it**: `Shooter::distance` (`combat/phases.rs`: damage by distance and the structures' nearest pick use it); the scan (`orders/world/scan.rs`: `within`, `distance_within` about 119, `pick`'s closest-target key); `orders/travel.rs` `in_range` and the chase's MinRange; `orders/engage.rs` (pursuit braking's `keeps_braking` about 256; `TooNear.gap` renamed `distance` about 521, with `attack_ground.rs`, `back_off_spot`, `answers`); `orders/reach.rs` `finishes` (it checks weapon Range for an AttackMove's firing position); the casts (`orders/cast_on.rs`, `sim/cast_on.rs`); `disable.rs` and `tether.rs` `past_leash` (from the creator's centre); `relay.rs` `Reach::distance`.
- **Unchanged**: Proximity (gathering, spot work, network entries, `orders/travel.rs` about 91), the movement code, the suicide charge's contact, the acquisition radius (from the centre already; its half-width term kept as the design states it), the aim planner.
- **Asked of the design** (non-blocking; the Director proceeds on the first reading of each): the acquisition reach's half-width term (kept as written); the spawned objects' leash (from the creator's centre, as `systems/combat.md > Range Measurement` lists leash ranges); damage by distance's MaxDamage at a gap of 0 (the distance from the centre, MaxDamage at 0). Mark each of the three in the code's doc comment `Placeholder (Q0280)` (allowed while the question is open), saying the reading in a sentence, citing the design's locations.

## Goal, in this order (amend the commit after each; stop at the end of goal 4)
1. **Build** and fix what fails; `cargo fmt --all` (two signatures were wrapped by hand).
2. **Tests of the measure** (the design's Verification and the family): a Demolisher alone on level ground sees a target at the far end of its Range and keeps attacking; a long vehicle's target ahead of it is in Range or not the same after it turns 90° in place; MinRange from the centre; a cast at its range from the centre; a ground point from the centre; damage by distance from the centre.
3. **The lib's tests**: `cargo test --workspace --lib --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/lib_run.txt`; each test that pinned the edge-to-edge reach moves to what the rule gives, checked by hand (the attacker's reach drops by its extent along the line to the target), its doc saying so. Likely: `combat/phases/tests/damage_by_distance.rs`, `combat/targeting.rs`' tests (about 300 to 321), `orders/turret/tests.rs` (a local `gap`), `sim/cast_on/tests.rs`. A failure the rule doesn't explain is a fault: report it.
4. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`: it cuts a whole run's later failures), then `grep -c FAILED` and `grep -c 'test result'` on it, and `grep FAILED` for the list: the integration tests' and the goldens' failures listed in your report with what you found of each (moved as the rule predicts, or not explained), unfixed.

## Checks, once each at the end
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M15-SM3g** (infantry's goldens and checks). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is Range's measure, its tests and the lib's tests it moves.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M18-R1: Range from the attacker's centre; the garrisons' range bonuses` (the next phases add the garrisons, the goldens, the docs). Its message ends with:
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
At most 10 lines: the build (what you fixed); the new tests (each, green or not); the lib tests moved (how many, why; any not explained); the full run (the two counts; the failures by target, each moved as predicted or not explained); the three marks; fmt and clippy; any gap.
