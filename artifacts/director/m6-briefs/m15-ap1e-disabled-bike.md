# Task M15-AP1e: limited-arc turrets: a disabled Bike that no longer fires again, and the checks (finishing M15-AP1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last one's worktree (built at nearly its code) and build, in the background:
`git cherry-pick 0a0270fab && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa7ff50ee20cb04e8/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm`: step 2 (**Within the arc**: any part of the target's shape, a unit's Silhouette or a building's footprint, inside the arc counts); step 4's **Pursuit braking** (every limited-arc turret unit, the Hand of Heaven included; gliders still excepted) and its **Approach to a firing position** (the next phase's, not yours); `> Can't aim from where it stands`; `factions/cults/units/hand_of_heaven.md > TurretAttributes`. The design's frame numbers are at 16 frames a second.

## What is done (commit `0a0270fab`, WIP)
The arc on the target's shape (`combat/turret.rs`: `Span::of`, `within`, `wanted`, `aimed`), every limited-arc turret unit pursuing (`orders/engage.rs`: `pursues`), their tests (the turret's and the pursuit's, green), the goldens re-recorded (`sim_golden` green twice; `syndicate_lasers` with a second Factory of player 2's, `colonists_carrier`'s asserts moved), the docs. fmt and clippy were clean. **One test fails** in the workspace run: below.

## Goal, in this order (amend the commit after each)
1. **The Bike**: `disable::tests::a_disabled_vehicle_stops_dead_and_fires_at_nothing_for_exactly_its_time_but_takes_damage` (`crates/sim/src/disable/tests.rs` about 333 to 372; the game `bike_game`, about 300): player 2's Assault Bike, moving to `A` and fighting on the way, is disabled and released; on master it fires again within 100 ticks of its release, with this commit it doesn't fire within 400. Find why: the Bike's weapon (its arc; a turret or fixed to the hull), and each tick from its release, its target, how much of the target the arc holds (the shape rule), `wanted`, `aimed`, and the order it follows. Then compare with what the design gives (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`, Pursuit braking; the arc's rule in the docs above). If it is a fault of this commit's code, fix it (and add a turret or pursuit test that pins it); if it is what the rules give, move the test's expectation and its doc to say so, with the reason. Report which.
2. **The checks** below, all of them, the full run first.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks);
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if the generated lists moved: `UPDATE_DOCS=1` and commit them).

## Running beside you
**M15-SM3d** (infantry's fastest turn: `movement/`, its tests). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the limited-arc turret's code and tests, and the disable test above.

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
At most 6 lines: the Bike (the cause; fixed and how, with its new test, or the test moved and why); the full run (green, or each failure and what you found); the other checks (each, green or not); any gap.
