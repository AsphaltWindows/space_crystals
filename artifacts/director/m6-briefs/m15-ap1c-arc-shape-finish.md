# Task M15-AP1c: limited-arc turrets: the tests, the Hand of Heaven's pursuit test, the goldens, the docs, the checks (finishing M15-AP1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last one's worktree (built at nearly its code) and build, in the background:
`git cherry-pick d4fb2fdbc && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a82aa425a16f1f934/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm`: step 2 (**Within the arc**: any part of the target's shape, a unit's Silhouette or a building's footprint, inside the arc counts); step 4's **Pursuit braking** (every limited-arc turret unit, the Hand of Heaven included; gliders still excepted) and its **Approach to a firing position** (the next phase's, not yours); `> Can't aim from where it stands`; `factions/cults/units/hand_of_heaven.md > TurretAttributes`. The design's frame numbers are at 16 frames a second.

## What is done (commit `d4fb2fdbc`, WIP; its last edits never compiled)
- **The arc on the shape** (`combat/turret.rs`: `Span`, `within`, `wanted`, `aimed` about 180 to 200: aimed within `facing_tolerance` of `wanted`, so a full-arc turret aims as before), its callers, `Shape::point`; unit tests in `combat/turret/tests.rs` (`any_part_of_a_shape_within_the_arc_puts_it_in`, `a_turret_aims_at_the_centre_s_bearing_clamped_into_its_arc`), scenario tests in `orders/tests/pursuit.rs` (the Lancer's `a_target_with_only_its_edge_in_the_arc_is_fired_at_with_no_hull_turn`, green; the Laser Battery's `a_laser_battery_with_a_corner_of_a_building_in_its_arc...`, moved to (300, 270) after it failed, not yet run).
- **Not yet run**: two older tests moved because a Drone's corner now falls in the arc (`a_90_degree...`, its enemy now at 60°; `a_45_degree_cone...`, its enemy at 40°, new asserts).
- **The pursuit** (code only): `turret::never_pursues` and `UnitDef::aims_by_hull` gone (`defs/units.rs`, `defs/defaults.rs`, the Hand of Heaven's def); `orders/engage.rs` `pursues` is `turret().is_some() && !glides()`.
- **The marks**: the `Placeholder (Q0273)` marks and the `never_pursues` docs reworded in `turret.rs` and `engage.rs`.

## Goal, in this order (amend the commit after each)
1. **Build**, then `cargo test --workspace --lib -- combat::turret:: orders::tests::pursuit::`: the moved tests and the Laser Battery's new one green (a failure you can't explain by the rule: report it).
2. **The Hand of Heaven pursues**: `the_hand_of_heaven_stops_in_range_of_a_fleeing_target` (`pursuit.rs` about 476) pins the stop the rule removes: replace it with a test near `follows_from` (about 147 to 180): a Hand of Heaven attacking a slow fleeing vehicle never stops while the target is in Range, and fires whenever its Aim completes with the target in Range and arc (with its long Aim it may fire rarely: the design accepts it, `> Pursuit braking`, so pin what it does, not a rate); `pursuit.rs`' module doc (lines 1 to 7) and the Lancer test's doc (about 190) no longer except the Hand of Heaven.
3. **The goldens**: run them; any that moves (a turret firing at a target's edge, a Hand of Heaven pursuing): find which and why, then re-record it (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`) with the cause in your report.
4. **Docs**: `docs/architecture/behaviours.md` (about 34: `turret::never_pursues`), `docs/architecture/combat.md` (about 514), each with a Q0273 mark: what the code does now, citing the design's location; `docs/playtest/placeholders.md` regenerated (`UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs`).

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks);
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if the generated lists moved: `UPDATE_DOCS=1` and commit them).

## Running beside you
**M15-SM3** (infantry's fastest turn and their unordered moves: `movement/`, its tests; it may move goldens where infantry turn). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the turret's arc and aim, the pursuit exception, their tests, the goldens they move and the docs above.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-AP1: within a turret's arc means any part of the target; every limited-arc turret unit pursues`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Range's measure** (`systems/combat.md > Range Measurement`: from the attacker's centre, a later phase's) and **infantry's shapes** (round, a later phase's).
- **The approach planner** (the next phase: the fastest way to a firing position, the end heading in the path; `turns_hull_to_aim` stays as it is), **infantry's facing**, **gliders** (their exception stays), **the attack-speed code**, **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what built and what you fixed; the tests (each group, green or not; the moved ones, why); the Hand of Heaven's test (what it pins); the goldens (moved or not, which, why); the docs; the checks (each, green or not); any gap.
