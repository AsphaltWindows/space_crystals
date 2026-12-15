# Task M15-AP1b: limited-arc turrets: the arc on the target's shape built and tested; every limited-arc turret unit pursues (finishing M15-AP1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at master's code) and build, in the background:
`git cherry-pick 874af7d42 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a157393bee5da0812/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm`: step 2 (**Within the arc**: any part of the target's shape, a unit's Silhouette or a building's footprint, inside the arc counts); step 4's **Pursuit braking** (every limited-arc turret unit, the Hand of Heaven included; gliders still excepted) and its **Approach to a firing position** (the next phase's, not yours); `> Can't aim from where it stands`; `factions/cults/units/hand_of_heaven.md > TurretAttributes`. The design's frame numbers are at 16 frames a second.

## What is done (commit `874af7d42`, WIP, **never compiled**)
- `combat/turret.rs`: `in_arc(attrs, facing, from, &Shape)` tests a shape: `Span::of` (the bearings a shape's corners span from the base; `None` when the base is inside or on it), `within` (the centre's bearing clamped to where the arc and the span overlap, the arc checked a turn either way), `wanted` (the direction the turret turns to), `aimed(attrs, facing, aim, from, shape)`; `step` aims at the target's shape, or `Shape::point(at)` for a location.
- `shape.rs`: `Shape::point(at)` (a rectangle of size 0); `corners` `pub(crate)`.
- Callers passing the shape: `combat/phases.rs` (`Shooter::faces` takes a `&Shape`; the turret's branch calls `turret::aimed`, the base's keeps the centre; `end` gets the centre by `aim.centre()`), `combat/ramp.rs` about 82, `orders/world.rs` (`Unit::in_arc`, `takes_aim`, `aim_hull`: the hull turns towards the shape's centre), `orders/engage.rs` (`rests_in_arc(unit, &Shape)`), `orders/attack_ground.rs` (`Shape::point(at)`), `orders/aim.rs` (`stuck(unit, attrs, &Shape, world)`), `orders/turret.rs` (`fireable`), `orders/world/scan.rs` (`turret_pick`). Tests: `combat/turret/tests.rs` (a local `in_arc(.., at: Vec2)` wrapper; `turned` passes `Shape::point`), `orders/tests/pursuit.rs` about 237 and 284 (`Shape::of(prey)`).

## Goal, in this order (amend the commit after each)
1. **Build** and fix what fails. Then **`aimed`**: a turret is aimed when its facing is within `facing_tolerance` of its wanted direction (the centre's bearing clamped into where its arc and the target's span overlap), and not merely when its facing is in the span: a full-arc turret's wanted direction is the centre's bearing, so it aims as it does today; only a limited arc's aim changes.
2. **The arc's tests**: unit tests in `combat/turret/tests.rs` (a centre outside the arc with an edge inside: in it; a shape wholly outside: not; the base inside the shape: in it; a full arc: always; the wanted direction clamped at the arc's edge); scenario tests beside `orders/tests/pursuit.rs` about 267: a target with only its edge in the arc is fired at with no hull turn; a Laser Battery beside a Factory with a corner of it in its 30° arc fires with no turn. Check that `a_laser_battery_alongside_a_building...` still starts with the Factory out of its arc (move the Laser Battery if the corner rule now puts it in, its doc saying so).
3. **Pursuit braking for every limited-arc turret unit**: `turret::never_pursues` (about 97) goes, and `UnitDef::aims_by_hull` (`defs/units.rs` about 150, `defs/defaults.rs` about 62, the Hand of Heaven's def, its key in the defs' files) and its use in `orders/engage.rs` `pursues` (about 219). Tests: a Hand of Heaven attacking a slow fleeing vehicle keeps following without stopping and fires whenever its Aim completes with the target in Range and arc; the test that pinned its stop in Range (the `pursuit.rs` module doc names it) moves, its doc saying what the rule gives.
4. **The marks**: every `Placeholder (Q0273)` goes (`turret.rs` about 85 and 94, `defs/units.rs` about 148), and the doc lines that cite `never_pursues` (`turret.rs`' module docs, `engage.rs` about 19 and 71): the comments say what the code does, in the present tense, citing the design's location; `turns_hull_to_aim`'s doc: the turn in place stays until the next phase's planner.
5. **The goldens**: run them; any that moves (a turret firing at a target's edge, a Hand of Heaven pursuing): find which and why, then re-record it (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`) with the cause in your report.
6. **Docs**: `docs/architecture/behaviours.md` (about 34: `turret::never_pursues`), `docs/architecture/combat.md` (about 514), each with a Q0273 mark; `docs/playtest/placeholders.md` regenerated (`UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs`).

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
At most 8 lines: what built and what you fixed in the earlier code; `aimed`; the arc's tests (each, green or not); the pursuit (what went; the Hand of Heaven's test); the marks; the goldens (moved or not, which, why); the checks (each, green or not); any gap.
