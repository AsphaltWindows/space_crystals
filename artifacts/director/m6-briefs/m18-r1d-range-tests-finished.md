# Task M18-R1d: Range from the attacker's centre: the lib tests finished, `combat_range.rs`, the full run (the fourth of six phases of M18-R1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at nearly its code) and build, in the background:
`git cherry-pick 7c8297c64 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aafc04e4c35324598/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/combat.md > Range Measurement` (from the firing unit's or structure's centre to the target's shape; ground points from the centre; everything defined as weapon Range likewise; Proximity unchanged; Melee); `systems/controls/command_behaviors.md > Proximity` (unchanged), `> AttackingObject` (step 2); `systems/mechanics/garrisoning.md` (an occupant's Range from the garrison's centre, with a bonus); `factions/cults/structures/garrison.md` (Range bonus), `factions/gdo/structures/bunker.md`, `factions/cults/units/bastion.md` (Weapons inside; Range); `systems/mechanics/disable.md`, `systems/mechanics/damage_by_distance.md`; LeashRange in `factions/colonists/units/demolisher.md`, `shield_battery.md`, `psion.md`; the relay in `factions/syndicate/units/laser_battery.md`. The design's frame numbers are at 16 frames a second.

## What is done (commit `7c8297c64`, WIP; its last edits never compiled)
- **The measure**: `Shape::range_to` (`crates/sim/src/shape.rs` about 183: from the attacker's centre to the target's shape); `combat::range_distance` (`combat/targeting.rs` about 136, re-exported) applies it to an attack and keeps `Shape::gap` for melee; `reaches` (about 150) uses it; `reaches_point` measures a ground point from the centre. The free `shape::gap` is gone.
- **Moved to it**: `Shooter::distance` (`combat/phases.rs`: damage by distance and the structures' nearest pick use it); the scan (`orders/world/scan.rs`: `within`, `distance_within` about 119, `pick`'s closest-target key); `orders/travel.rs` `in_range` and the chase's MinRange; `orders/engage.rs` (pursuit braking's `keeps_braking` about 256; `TooNear.gap` renamed `distance` about 521, with `attack_ground.rs`, `back_off_spot`, `answers`); `orders/reach.rs` `finishes` (it checks weapon Range for an AttackMove's firing position); the casts (`orders/cast_on.rs`, `sim/cast_on.rs`); `disable.rs` and `tether.rs` `past_leash` (from the creator's centre); `relay.rs` `Reach::distance`.
- **Unchanged**: Proximity (gathering, spot work, network entries, `orders/travel.rs` about 91), the movement code, the suicide charge's contact, the acquisition radius (from the centre already; its half-width term kept as the design states it), the aim planner.
- **Marked** `Placeholder (Q0280)` (the question is open; leave the marks): the acquisition reach's half-width term (`orders/world/scan.rs` about 43), the leash from the creator's centre (`tether.rs` `past_leash`, about 127), MaxDamage at a distance of 0 (`combat/damage.rs` `falloff_damage`, about 96).
- **New tests green**: `combat/targeting.rs` `a_long_vehicle_reaches_as_far_whichever_way_it_faces`, `range_is_from_the_attackers_centre_to_the_targets_edge`, `min_range_and_a_ground_location_are_from_the_centre` (the Rig's attack from `ArtilleryRigDeployed`); damage by distance's three; `sim/cast_on/tests.rs` `a_cast_range_is_from_the_casters_centre` (the caster engages and steps 8 su east in its first tick: 94 su from its centre); `crates/sim/tests/demolisher.rs`'s test.
- **Moved by the rule, never compiled** (9): `combat/structures/tests.rs` `it_deals_16…`; `target_lock/tests.rs` `the_lock_breaks…`; `orders/attack_ground/tests.rs` (`reach` from the centre); `orders/tests/pursuit.rs` (3: the helper `distance`, about 64, `range_to`; `beyond` drops the chaser's half); `orders/tests/scan.rs` `a_gunner…`; `orders/turret/tests.rs` (the helper `distance`, about 30); `tether/tests.rs` (`pair`, about 14, from the operator's centre; `the_leash_is_measured_from_the_operators_centre`).
- **Not worked out** (2):
  - `sim/cast_on/tests.rs` `a_queued_cast_comes_at_its_turn_or_is_dropped`: the **caster disappears** (its `pos` helper's `unwrap`, about 145): which case, which tick and why are unknown.
  - `sim/stasis/tests/untouched.rs` (about 279) `a_crusher…`: after its 120-tick stasis the Peacekeeper steps 6.4 su east at tick 140; a guess, unchecked: the Hand of Heaven is beyond the Peacekeeper's Range from its centre, so it walks in.
- **Left alone**: the lib's golden `golden_area_attacks_with_test_throwers` (only its checkpoints differ: a later phase re-records it); the client's two `command_ui::indicators` `the_leash_ring_*` (a later phase's).

## Goal, in this order (amend the commit after each; stop at the end of goal 4)
1. **The nine**: build, then `cargo test --workspace --lib --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/lib_run.txt`; any of the nine still failing: fixed in the test, by the rule, checked by hand.
2. **The two**: for each, find the case, the tick and the cause (a print per tick of the units' positions and orders, taken out after). Where the rule explains it, change the test's setup (a distance, a placement) so it shows what its name says, never what it checks; a cause the rule doesn't explain is a fault: report it with what you found.
3. **`combat_range.rs`** (`crates/sim/tests/combat_range.rs`: `range_is_the_gap_between_the_edges`, `an_attackers_own_size_doesnt_change_its_range`; its program: `grep -rl 'mod combat_range' crates/sim/tests`): moved by the rule, checked by hand, renamed where the name says edge to edge.
4. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`: it cuts a whole run's later failures), then `grep -c FAILED` and `grep -c 'test result'` on it, and `grep FAILED` for the list: each failure but the goldens and the client's two rings, with what you found (moved as the rule predicts, or not explained), unfixed; the goldens by name.

## Checks, once each at the end
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M15-EN2** (the make-way sidestep's spot: the movement code, `orders/enter.rs`, the Bunker's and the Bastion's goldens). Keep out of those. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is Range's measure, its tests and the tests it moves.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M18-R1: Range from the attacker's centre; the garrisons' range bonuses`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The garrisons' bonuses** (`OccupantFire`: the next phase's; an occupant's fire keeps its measure's caller as it is but for the move to the centre), **infantry's shapes** (round, a later phase's), **melee's measure** (above), **Proximity**, **the approach planner**, **the client**, **the computer players**, **re-recording a golden** (a later phase's, the lib's `golden_area_attacks_with_test_throwers` included).
- **The design.** A gap or contradiction goes in your report. No question numbers (but the three `Placeholder (Q0280)` marks), change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the nine (green or not); the two (each: the case, the tick, the cause, what you changed); `combat_range.rs`; the full run (the two counts; each failure by program, moved as predicted or not explained; the goldens by name); fmt and clippy; any gap.
