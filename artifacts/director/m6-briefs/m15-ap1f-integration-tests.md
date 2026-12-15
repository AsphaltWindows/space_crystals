# Task M15-AP1f: limited-arc turrets: eleven integration tests the earlier runs never reached (finishing M15-AP1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the commit, seed your build cache from the last phase's worktree (built at its code) and build, in the background:
`git cherry-pick 2c8bf0f48 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7d4ac18f78924ae7/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm`: step 2 (**Within the arc**: any part of the target's shape, a unit's Silhouette or a building's footprint, inside the arc counts); step 4's **Pursuit braking** (every limited-arc turret unit, the Hand of Heaven included; gliders still excepted) and its **Approach to a firing position** (the next phase's, not yours); `> Can't aim from where it stands`; `factions/cults/units/hand_of_heaven.md > TurretAttributes`. The design's frame numbers are at 16 frames a second.

## What is done (commit `2c8bf0f48`)
The arc on the target's shape (`combat/turret.rs`: `in_arc`, `Span::of`, `within`, `wanted`, `aimed`; the scan's arc check `orders/world/scan.rs` about 256, `orders/turret.rs` `fireable`), every limited-arc turret unit pursuing (`orders/engage.rs`: `pursues`), their tests, the goldens re-recorded (green twice), the disable test moved, the docs; fmt and clippy clean. The scan's use of the any-part rule is asked of the design (non-blocking): the Director proceeds on one meaning everywhere. **The Director's merge gate failed 11 integration tests**: the earlier phases' full runs stopped at the first failing test binary, so these targets never ran.

## Goal, in this order (amend the commit after each group)
1. **The eleven**, each a limited-arc turret unit's (run each group by its target and filter):
   - `cargo test --workspace --test sim_cults hand_of_heaven::hull` (6, `crates/sim/tests/hand_of_heaven/hull.rs`: the Hand of Heaven turning its hull to bring a target into its 20° arc: facing 90° away; beside a wall; along a cliff; its own infantryman in the way; crushing an enemy infantryman; ordered from a corridor);
   - `cargo test --workspace --test sim_construction vehicle_assembly::mortar` (3, `vehicle_assembly/mortar.rs`: the Mortar Bike's 40° turret);
   - `cargo test --workspace --test sim_air air::strafing` (1, `air/strafing.rs`: pass after pass over a stationary target);
   - `cargo test --workspace --test sim_gdo_colonists campus_research::improved_communications` (1, `campus_research/improved_communications.rs` about 175: an attack-moving Raptor keeps its route past a target 7 GU off).

   Group them by cause first: for each, the first tick it departs from what it pins, and why (a target in the arc by a part of it sooner than by its centre; a limited-arc unit pursuing that stood or kept its route; the scan acquiring by a part). If the rules give it, move the test's expectation and its doc to what they give, checked by hand; if it is a fault of the commit's code, fix it, with a test that pins it. Report which, per test.
2. **The checks** below, all of them, the full run first, **with `--no-fail-fast`**: without it cargo stops at the first failing test binary.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks);
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if the generated lists moved: `UPDATE_DOCS=1` and commit them).

## Running beside you
**M15-SM3e** or **M15-SM3f** (infantry's turn and walked moves: `movement/`, their tests) and **M18-R1a** (Range from the attacker's centre: `combat/`, `orders/`, `shape.rs`). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the limited-arc turret's code and the eleven tests above.

## Commit
The cherry-picked commit is yours: amend it, its subject as it is: `M15-AP1: within a turret's arc means any part of the target; every limited-arc turret unit pursues`; add a sentence to its body for what you change. Its message ends with:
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
At most 10 lines: the causes (each, which tests); per test, moved by the rules (what) or fixed (the fault, the fix, its test); the full run (green, or each failure); the other checks (each, green or not); any gap.
