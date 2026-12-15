# Task M15-PB: pursuit braking: a turreted vehicle follows a fleeing target without stopping

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7b441d9977b9c3b5/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`/home/iv/dev/space_crystals/artifacts/designer/design/systems/controls/command_behaviors.md > AttackingObject > Algorithm`, step 4's **Pursuit braking** (read it, about 10 lines at its line 90), and the GliderMovement exception below it; `factions/colonists/units/lancer.md` (its note); `systems/controls/commands.md` (turret units fire on the move).

## The rule, in short (the design is the spec)
For a unit with a turret, **except gliders and hull-aimers** (infantry unchanged): while its target is in Range, instead of stopping, it **brakes this tick only if, after braking, the target would still be within Range minus a margin next tick** (the target keeping its current velocity); **otherwise it drives toward the target at full thrust**, its turret firing whenever the target is in Range and arc. Re-checked every tick, braking included. The margin: **one sixteenth of a second of the unit's top speed** (a Placeholder: a tunable written as a time, `secs(0.0625)`, through `crate::units`, so it stays the same distance at any tick rate). Against a target that stops, it coasts in and stops as today. Unchanged: MinRange handling, a target faster than the chaser, no reversing to keep a target.

## The Director's calls (technical, from the question this answers)
- The target's velocity is read from its **previous tick's position** (deterministic; find what the sim keeps: `grep -rn 'prev_pos\|last_pos\|previous' crates/sim/src/object* crates/sim/src/mover.rs | head`); none known (it just appeared): treat it as standing.
- It applies **only while the unit steers straight at the target** (its approach, not a detour round an obstacle or a reposition).
- A hover (drag movement) brakes by its thrust and drag as it does today; braking a tick means the movement model's Stopping for that tick.

## The map (line numbers on master, approximate)
- `crates/sim/src/orders/engage.rs`: [`close_in`] (about line 75 to 150) is AttackingObject's steps 1 to 4: `in_range` (about 83); on its way it stops as soon as it can fire (about 93); `takes_aim` for hull-aimers (about 103); `rests_in_arc` / `brakes_into_arc` (about 214 to 240) for a unit that can't turn in place (the Raptor) stopping only once the target will still be in its arc; `strafe` (about 254) for gliders. The module's doc (lines 1 to 70) explains each case.
- `crate::mover` (`Mover::stop`, `Locomotion::Stopping`), the movement models (`crates/sim/src/movement/{model,drag,wheeled,tracked}.rs`: how a Stopping unit brakes).
- `combat::turret` (which units have a turret), the glider movement (`movement/glider.rs`).
- The tunables: `crates/sim/src/tuning/` (the `tunables!` structs; `orders` or `combat` holds the attack's).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The rule** in `close_in` (or beside it), for the units the design names (its list: Seeker, Raptor, Twister, Assault Bike, Demolisher, Lancer, Warden, Phantom, and any other turreted unit that isn't a glider or a hull-aimer: decide by the unit's movement and turret, not by a list of kinds); the margin a tunable.
2. **Tests, as the change entry's Verification**: a Seeker attacking a target fleeing at half its top speed never stops, the target staying in Range and the turret firing throughout (its speed may flicker); the same Seeker against a standing target stops near Range as before; infantry and the Hand of Heaven behave as today; a Raptor (it can't turn in place) chasing a fleeing target; a target that stops: the chaser coasts in and stops within Range.
3. **The goldens**: run them; those with vehicles chasing a moving target are expected to move. **Prove each moved golden moves for this rule** (the first differing tick, and a vehicle attacking a moving target near it), then re-record those (find how: `grep -rn 'SC_BLESS\|BLESS' crates/sim/tests | head -3`). A golden with no such chase that moves is a fault: find it, don't re-record it.
4. **Docs:** `docs/architecture/` where AttackingObject's approach is described (`grep -rln 'close_in\|AttackingObject' docs/architecture | head -3`): pursuit braking, the margin, the previous tick's position. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M17-U3**, times in seconds in the Cults' and the Syndicate's defs (`crates/sim/src/defs/cults*`, `defs/syndicate*`) and the client's time constants: stay out of them.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M15-PB: pursuit braking: a turreted vehicle follows a fleeing target without stopping`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Infantry, gliders, hull-aimers** (unchanged), **the defs** (`crates/sim/src/defs/`: the M17 phases), **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the rule (where, which units, the margin, the target's velocity); the tests; the goldens (which moved, the proof, re-recorded); the docs; the checks (each, green or not); any gap.
