# Task BKd: the Assault Bike's MinRange 1.5 grid units (finishing BK: one lib test, the goldens, the docs, the checks)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick cefa8f1a8 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a54016e0b0bfffc7e/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- `factions/syndicate/units/assault_bike.md > Placeholder stats` (the mortar's MinRange): 1.5 grid units (96 su), so that a stationary Bike is never within its own 48 su blast at any facing (no part of it is more than about 32 su from its centre); a Bike that fires while moving can drive into its own blast and take its share, which is accepted; all its values provisional.
- `systems/combat.md > Range Measurement`: Range and MinRange from the attacker's centre to the target's edge (a ground spot: the spot). `systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`, which `> AttackingLocation` applies to a ground spot too: a unit that can move backs off to MinRange + 1 grid unit (never beyond Range), then fires. Area damage hits its own firer too (no rule exempts it).

## What is built (read only what each edit needs)
- The def: `crates/sim/src/defs/syndicate/units/assault_bike.rs` 63 (`min_range: 1.0`, its comment "just beyond the blast" now wrong) and its test about 146.
- The two own-blast tests, ignored as `Placeholder (Q0292)` (the question is answered: the mark goes): `crates/sim/tests/vehicle_assembly/mortar.rs` 588 (`attacking_the_ground_out_of_its_arc_the_bikes_own_blast_misses_it`: the out-of-arc scenes, 96 to 256 su, 30° to 150°, where at a MinRange of 64 su the Bike coasted to rest 80 to 90 su off, its front in the blast) and 635 (`attacking_the_ground_at_its_min_range_beside_it_the_bikes_own_blast_misses_it`: a spot 64 su beside it). The tests beside them assert where it fires from against the old MinRange (`off >= 64.0`, about 627; the scene before 588 about 560 to 580).
- Other tests on the Bike's MinRange: `crates/sim/tests/assault_bike_min_range.rs`, `approach.rs`, `refract/main.rs`, and in `mortar.rs` `an_idle_bike_never_takes_an_enemy_inside_its_min_range_for_a_target` (gaps 48 and 96 su: 96 is now the MinRange itself, so its beyond case moves out).

## What is done (commit `cefa8f1a8`, WIP; its tree clean)
- **The number, the mortar's 15 tests and the self-damage scene**, passing (`defs/syndicate/units/assault_bike.rs`; `tests/vehicle_assembly/mortar.rs`).
- **The other tests, passing**: `tests/assault_bike_min_range.rs`, both, re-derived from traces; `tests/approach.rs`, both scenes, traced (the back-off: 128 su east in ticks 2 to 23, the chase from 24, fire in 79; beside: fire in 64), each moved value's cause in its doc; `tests/refract/main.rs` and the lib's `orders/turret/tests.rs` need nothing (their targets far, or a test gun of their own). `sim_combat` 208, `sim_construction` 241 and `sim_syndicate` 298 green; the game crate's lib green.
- **One lib test failing** (`sc_sim`: 1403 pass): `orders/aim/tests.rs` about 54 to 76, `a_wheeled_unit_can_t_come_round_onto_a_target_inside_its_circles_or_near_their_rims`, at 65 ("beyond them"). Its margin is a grid unit plus the mortar's MinRange, now 64 + 96 = 160 su (it was 128): the north circle's far rim is 256 su north of the Bike, so its two points move by hand to 159 su beyond the rim (`-128.0 - 287.0`, "less than two and a half grid units beyond the rim") and 161 su beyond (`-128.0 - 289.0`); its doc above (about 49 to 51) gives the MinRange as a grid unit and a half. Its other points hold by hand ((200, 0) is 109.5 su beyond the rims; (320, 0), 216.6).
- **Not yet done**: fmt and clippy since the last edits; the goldens; the client's playback; `docs/architecture/combat.md` 554 ("a MinRange of a grid unit, so that it never fires from within its own round's blast": now a grid unit and a half, so that a Bike at rest never does; one on the move can drive into its own blast, citing `factions/syndicate/units/assault_bike.md > Placeholder stats`).

## Your calls, made (the Director's; technical)
- **One number**: `min_range: 1.5`, its comment citing the design's reason (a stationary Bike clear of its own blast). Each test's MinRange bound is re-derived from 96 su (the design moved it), never set to what a run prints.
- **The own-blast tests assert the stationary Bike only**: a Bike at rest, ordered to Attack Ground 1.5 grid units off at every facing (every 30° at least), is never damaged, its shells landing round after round; the two ignored tests become that, and the out-of-arc scenes keep asserting where the Bike fires from (beyond 96 su) and its rounds, with no assert that a Bike still moving as its shell lands is unhurt. A spot closer than 1.5 grid units: the Bike backs off to 2.5 grid units (160 su) and fires from there, unhurt. And one scene where a Bike fires while driving at the spot and takes its own blast's damage (area damage hits its firer).
- **The goldens**: a golden in which a Bike fires at something 1 to 1.5 grid units off moves: re-record those once the tests pass, one at a time (`SC_BLESS=1 cargo test --workspace --test sim_golden <its test>`, `golden/main.rs` 12), each listed in your commit message with what moves it. Any other golden that moves is a finding: say which and why, and don't re-record it.

## Goals, in this order (amend the commit after each; stop at the end of goal 2)

1. **The lib test** (as above): `cargo test --workspace --lib`, green; fmt (`cargo fmt --all -- --check`) and clippy (`cargo clippy --workspace --all-targets -- -D warnings`).
2. **The goldens and the docs**: `cargo test --workspace --test sim_golden`; each golden that moves re-recorded (`SC_BLESS=1 cargo test --workspace --test sim_golden <its test>`), listed in the commit message with what moves it (the first tick a Bike's MinRange decides something); the client's playback (`cargo test --workspace --test game golden_games_play_back_in_the_client`); `docs/architecture/combat.md` 554 (1.5 grid units, citing the design); `cargo test --workspace --test sim_game design_citations`; fmt (`cargo fmt --all -- --check`) and clippy (`cargo clippy --workspace --all-targets -- -D warnings`); then the subject without WIP.

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, amended after each goal, subject `BK: the Assault Bike's MinRange 1.5 grid units`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have (subject marked WIP) and report what is left, as a map for the next agent.

## Don't
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **A unit's numbers** but the Bike's MinRange, **the computer players**, **the movement and the approach planner** (a fault in them that a test shows goes in your report, with the test).
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the lib test; the goldens re-recorded (each, what moves it: the first tick a Bike's MinRange decides something); the client's playback; the doc; the checks (each, green or not); any gap.
