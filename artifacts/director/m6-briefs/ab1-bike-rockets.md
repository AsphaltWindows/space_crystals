# Task AB1: the Assault Bike's rockets

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's idle worktree (built at master), then run the Bike's tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0bfbd89c2423aa3d/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_combat assault_bike 2>&1 | grep -E '^error|FAILED|test result' | head -20`

## The design (cite locations, never quote)
`factions/syndicate/units/assault_bike.md` (its AttackAttributes and notes) and the three change entries that changed it, `artifacts/designer/changes/0832-assault-bike-rockets.md`, `0833-assault-bike-rocket-blast.md`, `0834-assault-bike-rocket-speed.md` (read the three whole: short): the mortar becomes unguided rockets, fired to where the target was at the end of Aim, dodgeable; TargetDomain Universal; the mortar's other numbers until the rockets get theirs; Refract still ends at a shot; AoERadius 40 su; a burst keeps the domain of what it was fired at (at an aircraft it hits only air), as the Rocketman's does; ProjectileSpeed 896 su a second, its travel time by distance.

## The map
- **The Bike's def**: `crates/sim/src/defs/syndicate/units/assault_bike.rs` (its attack, about 50–65: `AttackType::DoublyDisjointed`, already a shot at a point; its def test, about 130–150).
- **The Rocketman's** (`crates/sim/src/defs/gdo/units/rocketman.rs`, about 45–60 and its tests): the same attack type, Universal, its burst's domain. Find where the combat code gives a burst the domain of what it was fired at (`crates/sim/src/combat/`), and whether it keys on the weapon or on the attack type: the Bike's burst must follow the same rule.
- **Tests with the Bike**: `crates/sim/tests/` (`grep -rln AssaultBike`), the golden games' scenes (`golden/*.rs`).
- **The golden games**: re-recorded by `SC_BLESS=1 cargo test --workspace --test sim_golden golden_<name>`; each has scene checks in its `golden/<faction>.rs` that must still hold (never open a `.json`). The client plays them back (`cargo test --workspace --test game replay::`).

## Your goals, in this order (one commit of your own, `AB1: the Assault Bike's rockets`, amended after each)
1. **The def**: TargetDomain Universal, AoERadius 40 su, ProjectileSpeed `per_sec(896.0)`, the rest as it is; its def test.
2. **The burst's domain**: a Bike's rocket burst hits only the domain of what it was fired at, as the Rocketman's (the rule shared, not copied; if the code has it per weapon, extend it to the Bike's).
3. **The design's checks** as tests (beside the Bike's other tests): a rocket at an aircraft that flies on misses it (dodged); a walker leaving the aim point dodges; a rocket at a moving aircraft in a tight flight of five misses it and hits a neighbour within 40 su; ground units under that burst untouched; at 6 grid units a Bike's rocket lands a little sooner than a Rocketman's missile (each flight time from the defs).
4. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. A test that pinned the mortar's speed, radius or domain: re-derive it by the new numbers (the terms in the comment); a golden game: re-record it, then make sure its scene checks hold or re-derive the one that rested on the mortar (say which). Any other failure: report it.
5. **Docs**: any doc that gives the Bike a mortar or ground-only fire (`grep -rn -i -E 'mortar|assault bike' docs/`), the playtest guides included (never `docs/playtest/controls.md`, which is generated).
6. **The checks**, once each at the end: the whole workspace green (the command above); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Another agent works on the gatherers' tests on another base. Your cargo runs wait for the lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Anything beyond the goals**: any other value in the defs, any other unit, the AI, the design. A golden game only by its re-recording (goal 4), never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the def; the burst's domain (built or found); the checks' tests; every test that moved, its cause and what you did; the goldens re-recorded and their scene checks; the docs; the checks; your commit's hash.
