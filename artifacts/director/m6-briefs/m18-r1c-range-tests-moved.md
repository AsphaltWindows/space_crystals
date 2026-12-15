# Task M18-R1c: Range from the attacker's centre: the new tests finished, the lib tests it moves, the full run (the third of five phases of M18-R1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at nearly its code) and build, in the background:
`git cherry-pick f9075282b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a17ac9c17b26c2a54/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/combat.md > Range Measurement` (from the firing unit's or structure's centre to the target's shape; ground points from the centre; everything defined as weapon Range likewise; Proximity unchanged; Melee); `systems/controls/command_behaviors.md > Proximity` (unchanged), `> AttackingObject` (step 2); `systems/mechanics/garrisoning.md` (an occupant's Range from the garrison's centre, with a bonus); `factions/cults/structures/garrison.md` (Range bonus), `factions/gdo/structures/bunker.md`, `factions/cults/units/bastion.md` (Weapons inside; Range); `systems/mechanics/disable.md`, `systems/mechanics/damage_by_distance.md`; LeashRange in `factions/colonists/units/demolisher.md`, `shield_battery.md`, `psion.md`; the relay in `factions/syndicate/units/laser_battery.md`. The design's frame numbers are at 16 frames a second.

## What is done (commit `f9075282b`, WIP; it builds clean, fmt clean)
- **The measure**: `Shape::range_to` (`crates/sim/src/shape.rs` about 183: from the attacker's centre to the target's shape); `combat::range_distance` (`combat/targeting.rs` about 136, re-exported) applies it to an attack and keeps `Shape::gap` for melee; `reaches` (about 150) uses it; `reaches_point` measures a ground point from the centre. The free `shape::gap` is gone.
- **Moved to it**: `Shooter::distance` (`combat/phases.rs`: damage by distance and the structures' nearest pick use it); the scan (`orders/world/scan.rs`: `within`, `distance_within` about 119, `pick`'s closest-target key); `orders/travel.rs` `in_range` and the chase's MinRange; `orders/engage.rs` (pursuit braking's `keeps_braking` about 256; `TooNear.gap` renamed `distance` about 521, with `attack_ground.rs`, `back_off_spot`, `answers`); `orders/reach.rs` `finishes` (it checks weapon Range for an AttackMove's firing position); the casts (`orders/cast_on.rs`, `sim/cast_on.rs`); `disable.rs` and `tether.rs` `past_leash` (from the creator's centre); `relay.rs` `Reach::distance`.
- **Unchanged**: Proximity (gathering, spot work, network entries, `orders/travel.rs` about 91), the movement code, the suicide charge's contact, the acquisition radius (from the centre already; its half-width term kept as the design states it), the aim planner.
- **Marked** `Placeholder (Q0280)` (the question is open; leave the marks): the acquisition reach's half-width term (`orders/world/scan.rs` about 43), the leash from the creator's centre (`tether.rs` `past_leash`, about 127), MaxDamage at a distance of 0 (`combat/damage.rs` `falloff_damage`, about 96).
- **Tests green**: `combat/targeting.rs` `a_long_vehicle_reaches_as_far_whichever_way_it_faces`, `range_is_from_the_attackers_centre_to_the_targets_edge`; the three damage-by-distance tests (`combat/phases/tests/damage_by_distance.rs`: touching is 18 su from the Guard's centre).
- **The last phase's notes** (its messages from the lib's run: `grep 'panicked at' target/lib_panics.txt`, in the cache you copy):
  - `targeting.rs` (about 353) `min_range_and_a_ground_location_are_from_the_centre` fails on its setup: the Artillery Rig's def has no attack where it read it (`def().unit…attack` is `None`): read it from where the def keeps it, or take another unit with a MinRange.
  - `sim/cast_on/tests.rs` (about 291) `a_cast_range_is_from_the_casters_centre`: the distance measures 94 su, its doc's hand figure says 102: work out the two shapes by hand and set the figures from them.
  - `crates/sim/tests/demolisher.rs` `alone_on_level_ground_it_sees_a_target_at_the_far_end_of_its_range_and_keeps_attacking` (program `sim_gdo_colonists`): never run; it takes spawns as facing east (its "placed" assert checks that).
  - The lib tests that pinned the edge-to-edge reach (13): `combat/structures` `it_deals_16_damage…`; `combat/target_lock` `the_lock_breaks…`; `combat/projectiles/golden` `golden_area_attacks_with_test_throwers`; `orders/attack_ground` `it_walks_into_range…`; `orders/tests/pursuit` (3); `orders/tests/scan` `a_gunner_behind_a_firing_line…`; `orders/turret/tests` `a_turret_keeps_its_target…` (a local `gap`); `sim/cast_on/tests` `a_queued_cast…` (an `unwrap` at about 145: its `pos` helper finds the object gone); `sim/stasis/tests/untouched` `a_crusher…`; `tether` `the_leash_is_measured_edge_to_edge`, `a_researched_leash…`. Two of the client's, `command_ui::indicators` `the_leash_ring_*`: a later phase's (the ring).
  - The integration tests `crates/sim/tests/combat_range.rs` (`range_is_the_gap_between_the_edges`, `an_attackers_own_size_doesnt_change_its_range`) pin the edge-to-edge reach.

## Goal, in this order (amend the commit after each; stop at the end of goal 4)
1. **The three new tests**: the Rig's setup, the cast's figures, the Demolisher's run; all green.
2. **The lib's tests**: `cargo test --workspace --lib --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/lib_run.txt`; each failure (the 13 above, the client's two aside) moved to what the rule gives, checked by hand (the attacker's reach drops by its extent along the line to the target; a leash and a cast from the creator's centre), its name and doc saying what it shows; a failure the rule doesn't explain is a fault: report it. A test's name that says edge to edge for a Range, a cast or a leash is renamed.
3. **`combat_range.rs`**: its two tests moved likewise (`cargo test --workspace --test <its program> combat_range`; find the program: `grep -rl 'mod combat_range' crates/sim/tests`).
4. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`: it cuts a whole run's later failures), then `grep -c FAILED` and `grep -c 'test result'` on it, and `grep FAILED` for the list: each failure but the goldens and the client's two rings, with what you found of it (moved as the rule predicts, or not explained), unfixed; the goldens, by name.

## Checks, once each at the end
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M15-EN1** (infantry entering together: the movement code, `orders/enter.rs`, the Bunker's and the Bastion's goldens). Keep out of those. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is Range's measure, its tests and the tests it moves.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M18-R1: Range from the attacker's centre; the garrisons' range bonuses` (the next phases add the garrisons, the goldens, the docs). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The garrisons' bonuses** (`OccupantFire`: the next phase's; an occupant's fire keeps its measure's caller as it is but for the move to the centre), **infantry's shapes** (round, a later phase's), **melee's measure** (above), **Proximity**, **the approach planner**, **the client**, **the computer players**, **re-recording a golden** (a later phase's).
- **The design.** A gap or contradiction goes in your report. No question numbers (but the three `Placeholder (Q0280)` marks), change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the three new tests; the lib tests moved (how many; any not explained, and why); `combat_range.rs`; the full run (the two counts; each failure by program, moved as predicted or not explained; the goldens by name); fmt and clippy; any gap.
