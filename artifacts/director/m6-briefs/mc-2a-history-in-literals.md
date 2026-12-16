# Task MC-2a: no history in string literals, and "design change" named as history

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle worktree built at master's code, and build the check's program, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac10f79c45605dd25/target target && cargo test --workspace --test sim_game design_citations 2>&1 | grep -E 'test result|FAILED|panicked' | head -5`

## Why
The codebase's rule: a comment or a doc quotes no design text and records no history: no change entry's number, no question number outside a `Placeholder (QNNNN ...)` mark, no slice or phase name, no "it was N". It cites the design's location (`path/file.md > Section`) instead. The history check enforces it in comments and markdown paragraphs (`crates/sim/tests/design_citations/history.rs`). Two gaps let history through:
- **the phrase "design change"** (and "design changes", "design changed") without a number: 116 lines on master. One example is `combat_damage.rs`'s "a Guard (Damage 18, design change)". About 54 of them are in `docs/playtest/`, which is a later phase's; leave those.
- **string literals**, which the check doesn't read. Examples: assert messages such as `sparrow.rs`'s `"design change 0403: SightRange 8, was 6"`, ignore reasons such as `#[ignore = "... (design change 0401): see docs/economy_oracle.md"]`, and `.expect("... (slice M5-Z2)")`. About 37 literals carry an entry number, 13 a phase name, and a few a question number or "was N".

## The map (`crates/sim/tests/design_citations/`)
- `history.rs`:
  - `history_marks` (about 121): the forbidden marks in one block's text. `is_phase_id` (about 88) and `is_slice_letter` (about 109) are its helpers.
  - `blank_code_and_marks` (about 37) blanks code spans and placeholder marks.
  - `blocks` (about 253) and `marks_in` (about 310) handle a file. `ruled_files` (about 328) lists the scanned files, but not `docs/playtest/`.
  - The tests start at about 352: the real files' test, and the planted marks' tests (raw strings, about 383 to 435).
- `main.rs` `scanned_files` (about 203): every `.rs` and `.md` under the repository, `target` and hidden folders aside.

## Goals, in this order (amend your commit after each; stop at the end of goal 3)
1. **The check.**
   - In `history_marks`, mark the phrase "design change", "design changes" or "design changed", any case.
   - For a Rust file, also read each **string literal's** text: plain and raw strings, an `#[ignore = "..."]` reason included, comments, char literals and lifetimes skipped. Apply the same marks to it: an entry number, a question number outside a placeholder mark, a slice or phase name, a plan decision, the phrase. Use the line the literal starts on.
   - Exempt only the checks' own planted test data: `design_citations/history.rs`'s test strings, and `crates/game/tests/playtest_docs/placeholders.rs`'s question ids, which are fixtures for the placeholder list.
   - Don't apply the double-quote rule to literals. Count what it would find there and put the count in your report.
   - Add a planted test for each new mark: the phrase in a comment, and an entry number, a question number and a phase name in a literal. Each is named with its line, and a placeholder mark inside a literal passes.
   - Then run the check once. Its failure lists every hit: redirect it into `target/hits.txt`. That list is your work for goals 2 and 3. The check's own docs (its `//!` header) and `ARCHITECTURE.md`'s Comments bullet say what the rule now covers, in a sentence each. Where they name the forbidden thing, write "a change entry's number".
2. **The hits in comments and markdown** (outside `docs/playtest/`). Reword each to say what the code does or checks. Where the old text pointed at a change entry, cite the design's location instead. To find it, read only that entry's Docs lines: `grep -A8 -m1 'Docs' /home/iv/dev/space_crystals/artifacts/designer/changes/NNNN-*.md | cut -c1-200`. Use the most specific section it lists. Say no more than the old text did, and record no history.
3. **The hits in string literals.** The same: an assert or expect message says what is expected, citing the design's location if the old one gave an entry number, with no "was N". An ignore reason says why the test is on demand. Literals that are data, not messages (a test's input, a key), are reported, not changed.

## Checks, once each at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations` (green, no hit left); then the full run:
`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`.

## Running beside you
**M15-AP2b7** (the approach to a firing position): `crates/sim/src/orders/`, `mover.rs`, `movement.rs`, `combat/turret.rs`, `tests/approach.rs`, `tests/hand_of_heaven/hull.rs`, and `docs/movement.md` about line 1064. You may edit `docs/movement.md`'s hit at about 1134, but nothing else in that file or those. The contact step's work is parked, its files unchanged on master. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `MC-2a: no history in string literals; "design change" named as history` (while unfinished: `WIP MC-2a: ...`). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Any behaviour**: no code but the check's; no number; no test's logic; no golden.
- **`docs/playtest/`**: a later phase's.
- **The design.** No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only. No design text quoted.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the check's new marks and tests; the hits found (comments and markdown, literals) and how many you reworded; literals left as data, with their lines; the double-quote rule's count in literals; the checks (each, green or not).
