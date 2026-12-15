# Task M15-AP1d: limited-arc turrets: the goldens, the docs, the checks (finishing M15-AP1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last one's worktree (built at its code) and build, in the background:
`git cherry-pick b273ffdf8 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a8b28f2192ff49bd4/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm`: step 2 (**Within the arc**: any part of the target's shape, a unit's Silhouette or a building's footprint, inside the arc counts); step 4's **Pursuit braking** (every limited-arc turret unit, the Hand of Heaven included; gliders still excepted) and its **Approach to a firing position** (the next phase's, not yours); `> Can't aim from where it stands`; `factions/cults/units/hand_of_heaven.md > TurretAttributes`. The design's frame numbers are at 16 frames a second.

## What is done (commit `b273ffdf8`, WIP; it builds clean, the turret's and the pursuit's 27 tests green)
The arc on the target's shape (a limited-arc turret treats a target with any part in its arc as in it; a full-arc turret aims as before), every limited-arc turret unit pursuing (the Hand of Heaven included), the marks, the tests. **11 goldens move**, all by the arc rule: the earlier phase found, in each, a limited-arc turret's first target with only its edge in the arc just before the golden diverges.
- `colonists_psion` (a 60° arc against a 3×3 building at tick 13; diverges at 32), `gdo_research` (the Raptor, tick 15; 32), `cults_bastion` (the Hand of Heaven against a building, 928; 960), `gdo_dragonflies` (the Sparrow's 45°, 836; 896), `gdo_anti_air` (917; 928), `gdo_defense` (1231; 1248), `cults_air` (1232; 1440), `syndicate_air` (the Phantom's 75°, 1124; 1152), `colonists_star_portal` (a 60° arc, 1618 and 1877; 1888).
- `syndicate_lasers`: the mobile Laser Battery (30°, from tick 402) now ends the game at tick 1142, before the scenario's end (1336; `crates/sim/tests/golden/harness.rs` about 65 checks it).
- `colonists_carrier`: a 60° arc from tick 16; the `boarded` assert (`crates/sim/tests/golden/colonists.rs` about 1480) now gets `[(1362,15),(1446,6),(1454,7),(1762,16),(2275,15),(2285,6),(2304,7),(2313,16)]`; `charged`, just below, likely moves too, and its comment gives the order.
- `hand_of_heaven` doesn't move.

## Goal, in this order (amend the commit after each)
1. **The nine goldens** of the first list: re-record each (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`).
2. **`syndicate_lasers`**: its end set to the tick its game now ends (the doc comment beside it saying, in the present tense, what ends the game then), then re-record it.
3. **`colonists_carrier`**: `boarded` and `charged` set to what the run gives, their comments describing the order in the present tense; then re-record it.
4. **Docs**: `docs/architecture/behaviours.md` (about 33 and 34: every turret unit but a Glider pursues, `engage::pursues`, citing `systems/controls/command_behaviors.md > AttackingObject > Algorithm`, Pursuit braking; no `turret::never_pursues`, no mark), `docs/architecture/combat.md` (about 512 to 516: the mark gone, the design's locations cited; the arc holds a target when any part of it is in the arc); `docs/playtest/placeholders.md` regenerated (`UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs`).

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks);
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if the generated lists moved: `UPDATE_DOCS=1` and commit them).

## Running beside you
**M15-SM3b** (infantry's fastest turn and their unordered moves: `movement/`, their tests; it re-records goldens too: the Director merges the two). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the goldens above, the two scenarios and the docs above.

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

- **The code** of the arc, the aim and the pursuit (the earlier phases'): a golden whose move you can't put down to the arc rule goes in your report, not into the code.

## Report
At most 6 lines: the goldens (each re-recorded; any that moved for another cause); the two scenarios (what changed); the docs; the checks (each, green or not); any gap.
