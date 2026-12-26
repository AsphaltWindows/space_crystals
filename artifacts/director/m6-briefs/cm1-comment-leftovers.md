# Task CM1: no question numbers or slice names left in comments

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The project's comment rule: a comment or doc cites the design by location (`path/file.md > Section`) and never records history. That means no question numbers, change-entry numbers, slice or phase names, and no quotes from the design. The test `design_citations::history` enforces it, but a few kinds still get past it. This task removes what is left and closes the gaps, so the leftovers can't come back.

What is left, outside the generated `docs/playtest/`:
- **`Placeholder (QNNNN …)` marks**: about 60 of them, citing Q0001, Q0063, Q0099, Q0120, Q0147, Q0189, Q0192, Q0242 and Q0250, some with a quoted phrase. The test allows such a mark while its question is open, and **every one of these questions is answered**. Most marks are in `crates/ai/src/tuning.rs` (Q0147) and `crates/game/src/tuning/look.rs` (Q0001).
- **Slice names with digits**: `slice A2a`, `slice A2d`, `slice M1-G1` and the like, about 25 in `crates/ai`, `crates/game` and `crates/sim/tests`. The test's slice rule (`is_slice_letter`) only catches a bare letter (`slice Q`).
- **A few question numbers in prose**: four in `docs/` and `ARCHITECTURE.md`, and some in plain comments (`crates/sim/src/tuning/air.rs`, `stasis.rs`, `object_render/systems.rs` and others).
- **A wrong claim**: the doc of `SEARCH_STEP_GU` in `crates/ai/src/tuning.rs` (~40) says each of a wave's units sees 5 grid units. The design gives the Peacekeeper and the Gunner a SightRange of 7 (`factions/gdo/units/peacekeeper.md`, `factions/cults/units/gunner.md`). Correct the doc, and leave the value 8 as it is.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the two docs tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a9087b4d23515b28f/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none -E 'test(/design_citations|playtest_docs/)' > target/cm1_base.txt 2>&1`

## The map
- **The rule's test**: `crates/sim/tests/design_citations/history.rs` (module docs at the top; `is_phase_id` ~96, `is_slice_letter` ~117, the slice and phase checks ~145–160, the question-number exception; planted-text tests from ~500). It is part of the `sim_game` program.
- **The placeholders list**: `crates/game/tests/playtest_docs/placeholders.rs` generates `docs/playtest/placeholders.md` from every `Placeholder (` mark (find in it how to regenerate the file). Its own test strings hold `slice M1-G1` and `Q0099` and must change with the rule.
- **The rule's text**: `ARCHITECTURE.md > The design is the spec`, its Comments bullets.
- **Find the leftovers** with `grep -rnE '\bQ[0-9]{4}\b' crates docs ARCHITECTURE.md` and `grep -rnE '\bslices? [A-Z][0-9][A-Za-z0-9-]*' crates docs ARCHITECTURE.md`, leaving out `docs/playtest/` (generated).

## Your goals, in this order (one commit of your own, `CM1: no question numbers or slice names left in comments`, amended after each)
1. **The base**: your first command's output.
2. **The marks**: rewrite each `Placeholder (QNNNN …)` mark without the question number or any quote, keeping what the value is and why it is a placeholder. For example: `Placeholder (not in the design: how long a defence lasts after the last damage to one of its buildings)`.
   - **Where the design now gives the value**: if the code's value matches it, drop the Placeholder mark and cite the location. If it differs, keep a Placeholder mark without the number, leave the value alone, and list it in your report.
   - **Never change a value.**
3. **The rest**: the slice names, the question numbers in comments and docs, and the sight claim. Reword each so it says what the code does, or delete it if it only recorded history.
4. **The rule, closed**:
   - in `history.rs`, a question number is forbidden everywhere: drop the Placeholder exception;
   - the slice rule also catches ids with digits after `slice` or `slices` (`A2d`, `M1-G1`, `R3c`);
   - planted tests for both;
   - update the module docs, `ARCHITECTURE.md`'s Comments bullets and `placeholders.rs`'s test strings to match.
5. **Regenerate** `docs/playtest/placeholders.md`.
6. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters. Measure it: `git diff -U0 HEAD~1 -- crates docs ARCHITECTURE.md | grep '^+' | grep -v '^+++' | awk 'length > 121'` must print no comment or doc line.
   - the two greps from The map find nothing outside `docs/playtest/` and `history.rs`'s own planted tests.

## Running beside you
Other agents work on master in their own worktrees: AIM1 (aiming and range along the line of fire, in the sim's combat, with `docs/architecture/combat.md`) and RM1 (the Colonists' Drone, Observer and Transporter: their defs, the Silhouette shapes, drag movement and the client's selection). Leave any file either has changed alone, and list its leftovers in your report. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch** (`design_citations`, `playtest_docs`), not the whole suite. `cargo fmt` runs at once, without the lane.

## Commit
Keep one commit of your own and amend it as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each later goal. The message gives:
- how many marks were rewritten and dropped;
- the other rewordings;
- the rule's two changes;
- any value found to differ from the design.

If the Director asks you to stop, amend what you have, start the subject with `WIP `, and report what is left.

## Don't
- **Out of scope**: any value, any behaviour, `docs/architecture/combat.md` (another agent has it: list its leftovers in your report instead), the design, `artifacts/`, `art/`.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave runs going when you report.

## Report
At most 10 lines:
- the base;
- the marks rewritten and dropped;
- the other rewordings;
- the rule's changes and their tests;
- values that differ from the design;
- `combat.md`'s leftovers;
- the checks.
