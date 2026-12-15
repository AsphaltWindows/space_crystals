# Task M15-AP1: limited-arc turrets: within the arc means any part of the target's shape; every limited-arc turret unit pursues (the first of two phases)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one built at master's code and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4bf74e0fa45fe046/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm`: step 2 (**Within the arc**: any part of the target's shape, a unit's Silhouette or a building's footprint, inside the arc counts); step 4's **Pursuit braking** (every limited-arc turret unit, the Hand of Heaven included; gliders still excepted) and its **Approach to a firing position** (the next phase's, not yours); `> Can't aim from where it stands`; `factions/cults/units/hand_of_heaven.md > TurretAttributes`. The design's frame numbers are at 16 frames a second.

## The map
- **The arc**: `combat::turret::in_arc` (`crates/sim/src/combat/turret.rs` about 118: a point within ±TurnAngle/2 of the base's facing; `relative`, `full_turn`), called with a target's centre from `orders/turret.rs` about 66 (the turret's scan for a target), `orders/world.rs` about 240 to 259 (`in_arc`, `aim_hull`), `orders/aim.rs` about 131, and `combat/phases.rs` about 403 to 521 (`Attack::in_arc` and the aiming check with `facing_tolerance`: the shooting). A target's shape: `crates/sim/src/shape.rs` (`Shape`, an oriented box: `corners`, `covers`, `distance_to`; `gap(a, b)`, the edge-to-edge distance Range uses here, `combat/phases.rs` about 329 and 372: a later phase measures Range from the attacker's centre, not yours).
- **The pursuit exception**: `turret::never_pursues` (about 97) and `UnitDef::aims_by_hull` (`crates/sim/src/defs/units.rs` about 145, set on the Hand of Heaven's def), read by `orders/engage.rs` (`pursues` about 219, `keeps_braking` about 256). The doc comments there carry `Placeholder (Q0273)` marks (also `turret::turns_hull_to_aim` about 88): that question is answered.
- **Tests**: `crates/sim/src/orders/tests/pursuit.rs` (the hull turns at about 252, 263, 271; pursuit braking's tests), `orders/engage.rs`' own tests (about 819); the turret tests: `grep -rln 'turn_angle\|in_arc' crates/sim/tests crates/sim/src | grep -i test | head`.
- **Docs**: `docs/architecture/behaviours.md` (about 34: `turret::never_pursues`), `docs/architecture/combat.md` (about 514), each with a Q0273 mark.

## Goal, in this order (amend the commit after each)
1. **The arc on the shape**: a target object is within a turret's arc when any part of its shape is: the bearings its corners span from the turret's base (the base inside the shape counts as in the arc) overlap ±TurnAngle/2 of the base's facing. Every caller that asks it of an object passes the object's shape; a point (Attack Ground) keeps the point test. The turret aims at the nearest part of the shape inside its arc: its wanted direction is the bearing of the target's centre, clamped to the overlap of the arc and the shape's span; it counts as aimed when its facing is within that span (or within `facing_tolerance` of the wanted direction). Tests: a target whose centre is outside the arc but whose edge is inside it is in the arc, and the turret fires at it without its hull turning; a Laser Battery beside a Factory with a corner of the Factory in its 30° arc fires with no turn; a target wholly outside is not in the arc (its hull turns as today); a full-arc turret unchanged.
2. **Pursuit braking for every limited-arc turret unit**: `never_pursues` and `UnitDef::aims_by_hull` go (the def field, its files' key, the Hand of Heaven's value): the Hand of Heaven pursues as the others do. Tests: a Hand of Heaven attacking a slow fleeing vehicle keeps following without stopping and fires whenever its Aim completes with the target in Range and arc; a test that pinned its stop moves, its doc saying what the rule gives.
3. **The marks**: every `Placeholder (Q0273)` goes (the comments say what the code does, in the present tense, citing the design's location; `turns_hull_to_aim`'s doc: the turn in place stays until the next phase's planner).
4. **The goldens**: run them; any that moves (a turret unit firing at a target's edge, a Hand of Heaven pursuing): find which and why, then re-record it (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`) with the cause in your report.
5. **Docs**: `behaviours.md` and `combat.md` above; `docs/playtest/placeholders.md` regenerated (`UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs`).

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks);
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if the generated lists moved: `UPDATE_DOCS=1` and commit them).

## Running beside you
**M17-A** (a Drone's last load and the attack-speed minimums: `economy/gathering.rs`, `defs/units/worker.rs`, `combat/attack_speed.rs`, `tuning/combat.rs`, `units.rs`; it may move goldens too). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the turret's arc and aim, the pursuit exception, their tests, the goldens they move and the docs above.

## Commit
One commit, `M15-AP1: within a turret's arc means any part of the target; every limited-arc turret unit pursues`, amended as you go. Its message ends with:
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
At most 8 lines: the arc on the shape (the function, its callers, the aim); the pursuit (what went); the marks; the tests (each, green or not; the tests moved and why); the goldens (moved or not, which, why); the checks (each, green or not); any gap.
