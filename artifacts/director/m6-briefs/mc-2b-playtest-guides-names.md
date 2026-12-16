# Task MC-2b: no history in the playtest guides or in names

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle worktree built at master's code, and build the check's program, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac38e0f77def2073b/target target && cargo test --workspace --test sim_game design_citations 2>&1 | grep -E 'test result|FAILED|panicked' | head -5`

## Why
The codebase's rule (`ARCHITECTURE.md`, the Comments bullets): a comment or a doc quotes no design text and records no history. It cites the design's location (`path/file.md > Section`) instead. The history check enforces it (`crates/sim/tests/design_citations/history.rs`), in comments, markdown paragraphs and string literals. It doesn't read the things below.
- **`docs/playtest/`**, skipped whole as "generated". Only two parts are generated, each between the markers the playtest docs test writes (`<!-- generated: NAME, begin; ... -->` to `<!-- generated: NAME, end -->`): `controls.md` lines 35 to 1412 and `placeholders.md` lines 19 to 614. The guides `m2.md` to `m6.md` are written by hand and full of history. Examples:
  - headings: "## The Arsenal and the Rocketman (slices M5-K and M5-S8, design changes 0356 and 0445)";
  - sections that list answered questions by number, with their change entries and slices: "Q0049 is answered by design change 0198 (it replaces 0197), built by slice M3-T: ...". The sections are `m2.md` 51, `m3.md` 108, `m4.md` 260, `m5.md` 371 and `m6.md` 321.
  There are about 80 question numbers and 60 entry numbers in all.
- **Names.** Four identifiers carry a change entry's number:
  - `BEFORE_0205` (`crates/sim/src/movement/drag/tests.rs` 18);
  - `STOPPED_BEFORE_0205` (`crates/sim/tests/movement_drag/main.rs` 46);
  - `a_unit_that_never_gets_on_follows_the_schedule_of_0024` (`crates/sim/src/mover/tests.rs` 197);
  - `hidden_expansions_0240` (`crates/sim/tests/builds/rules.rs` 149).
  The drag tests' messages compare against the drag "before": "less drift than before" (`drag/tests.rs` about 188), "it brakes earlier with its new drag" (about 197), "less drift with the new drag" (`movement_drag/flight.rs` about 143).
- **Quoted passages in string literals**: about 28 that the double-quote rule would find. The rule doesn't apply to literals, because some quote the game's own text.

## The map
- `history.rs`:
  - `ruled_files` (about 330) skips `docs/playtest/`;
  - `marks_in` reads a file's blocks and literals;
  - `history_marks` holds the marks;
  - the planted tests follow at about 352.
- `rule.rs` has `string_ranges` (the literals). `main.rs` has `scanned_files`.

## Goals, in this order (amend your commit after each; stop at the end of goal 4)
1. **The check.**
   - Read `docs/playtest/` like any markdown file, but skip every generated part, between its two markers.
   - For a Rust file, also read the code's identifiers, outside comments and literals: one with a part of four digits whose first is 0 (`_0240`, `BEFORE_0205`) has a change entry's number.
   - Add a planted test for each.
   - Run the check once, its failure redirected into `target/hits.txt`: that is your work list.
2. **The names and the drag tests.**
   - Rename each identifier for what it is. Read only the lines it needs: its doc and its uses.
   - Name the drag reference for what it is too (the doc at `drag/tests.rs` 8 says the Drone's thrust and drag are ×1.5 of it). Its messages then compare with it by that name, with no "new", "now" or "before".
3. **The guides.**
   - Headings name what they cover, with no slice or entry numbers.
   - Each answered-question section becomes a list of what to check: each item says how the game behaves, in the player's terms, and cites the design's location.
   - To find an item's location, read only the Docs lines of the entry it named: `grep -A8 -m1 'Docs' /home/iv/dev/space_crystals/artifacts/designer/changes/NNNN-*.md | cut -c1-200`. If the entry is gone or the behaviour has changed since, read the design section it points to (20 lines at a time). Write what the game does today. If you can't tell, drop the item and list it in your report.
   - A question still open is named only in a `Placeholder (QNNNN)` mark. A question is open if the generated list in `docs/playtest/placeholders.md` names it: `grep -c 'Q0099' docs/playtest/placeholders.md`, with the question's own number.
   - Run `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs::` afterwards: the generated parts must not move.
4. **Quoted passages in literals.** List the 28 with the double-quote rule applied to literals for one run (then take it off again). Reword a literal that quotes the design: say what is expected and cite the location. Keep a literal that quotes the game's own text, a button's label or a reason shown to the player. Report each count.

## Checks, once each at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations` (green, no hit left); `cargo test --workspace --test game playtest_docs::`; then the full run:
`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`.

## Running beside you
**M15-AP2b8** (the approach to a firing position, and the movement's following of a handed way): `crates/sim/src/orders/`, `mover.rs`, `movement.rs`, `movement/follow.rs`, `movement/stuck.rs`, `combat/turret.rs`, `tests/approach.rs`, `docs/movement.md`. Don't edit those. If a hit is in one, list it in your report instead. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `MC-2b: no history in the playtest guides or in names` (while unfinished: `WIP MC-2b: ...`). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Any behaviour**: no code but the check's and the renames; no number; no test's logic; no golden.
- **The generated parts** of `controls.md` and `placeholders.md`.
- **The design.** No question numbers outside placeholder marks, no change-entry numbers or paths to change entries in code or docs: cite design locations only. No design text quoted.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the check's new reach and tests; the renames; the guides (items retold, items dropped and why); the quoted literals (reworded, kept); the checks (each, green or not).
