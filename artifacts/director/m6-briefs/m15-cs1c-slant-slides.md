# Task M15-CS1c: the contact step at a slant slides along the face on the unit's side (finishing M15-CS1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick 2c2464e27 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a04cb9c30167ee8e4/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > UnitCollision > Ground Collision`, its bullet on moving units steering round blockers: the contact step of infantry, hover vehicles, DrillUnits and TrackedVehicles is at 90 degrees to the unit's heading, straight sideways, its length the unit's own width (its Silhouette's size across its heading); which side: at a standing blocker the side of it the unit is already on, right first only dead centre; two moving units head-on both step right; a moving blocker passed the way the unit leans; sliding along the blocker's face unchanged; WheeledVehicles turn and graze (unchanged). A stride walker's contact step goes by its stride's steps (`systems/units.md > StrideMovement > Rules`, as built).
**At a slant** (`systems/units.md > UnitCollision > Ground Collision`, The contact step, At a slant): where the step across the heading toward the side of the standing blocker the unit is on would push it into the blocker's face (it met the face at a slant, leaning away from that side), it **slides along the face toward the side it is on** instead: it keeps to that side, the shorter way, and doesn't stall. Square-on contacts, and slants where the step across the heading is clear, are unchanged; the side switch after 1 s still applies if it stays stuck.

## What is done (commit `2c2464e27`, WIP; it builds)
- `crates/sim/src/movement/collide/contact.rs`: the Sideways step along the move turned 90° (`sidestep`, about 245), its length the Silhouette's size across that line, a box heading exactly along an axis keeping the axis step; the side at a standing blocker in the heading's terms (`around`, about 150); the slant case, where that step pushes into the face, takes **the other side** (`around`'s fallback, about 200, and a module-docs bullet, both marked `Placeholder (Q0287)`): **that is what changes**.
- Seven tests in `movement/collide/contact/tests.rs`, green, among them `at_a_slant_on_the_side_away_from_its_lean_the_unit_steps_the_way_it_leans` (tick 20, from (213.43, 318.66), it takes Left, 39.40 su to (209.51, 279.45)): it changes with the rule.
- The Director's gate of that commit: `cargo fmt` wants `around`'s `mover.avoid_side = if right * offset > 0.0 { Side::Right } else { Side::Left };` on one line; `design_citations::history::comments_quote_no_design_and_record_no_history` fails on a comment of the change (a word that records history: run the test, read its message); 55 tests fail in all, the slant's choice among the likely causes: **the next phase works through them, not you**.

## Goal, in this order (amend the commit after each; stop at the end of goal 3)
1. **The slant**: where the step across the heading on the unit's side would push into the face, the unit steps along the face toward that side: master's step along the face for that case (its direction and its length, `git show origin/master:crates/sim/src/movement/collide/contact.rs`, the Sideways branch), the rest of it (`StepAside`) along the face too; the other side only by the side switch after 1 s, as for any step. The `Placeholder (Q0287)` marks go: the docs give the rule as built, citing the design's location.
2. **Its tests**: the slant test turned round: a unit heading east-north-east into a standing blocker's west face, south of its middle, slides south along the face and goes round the south side without pausing (each number checked by hand); the square-on case as before; the other six green.
3. **Tidy**: `cargo fmt --all`; `cargo test --workspace --test sim_game design_citations` green (the comment it flags reworded to say what the code does); `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (the Q0287 marks leave the list: commit the list); `cargo clippy --workspace --all-targets -- -D warnings`.

**Don't run the full run**: the Director gates your commit and briefs the next phase with what fails.

## Running beside you
**M15-TL2c** (the turret's lock through a back-off: `orders/`, their tests). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the contact step's slant, its tests and docs.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-CS1: the contact step straight across the heading` (the next phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Don't
- **The step across the heading** (as built), **the graze**, **the Diagonal step**, **the lean and the side commit's timing**, **the yielding**, **the push-apart**, **the stride's steps**, **round infantry**, **the tests the change moves elsewhere** (the next phase's), **re-recording a golden**, **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the slant as built (direction, length, when); the tests (each, green or not); the checks of goal 3 (each, green or not); any gap.
