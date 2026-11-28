# Task CLT: A test that keeps design quotes and history out of the comments

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **This is a test phase, in `crates/sim/tests/design_citations/`, plus a few comment fixes. Your budget is 50 tool calls, a hard limit.**

## Why
Ten phases, CL1 to CL10, have just cleaned every comment and doc: no design quotes and no history (`ARCHITECTURE.md > The design is the spec`, its Comments bullets). This phase adds a rule to the citation test so that none come back.

## Where things stand
- **The citation test** (`crates/sim/tests/design_citations/`) already reads what the rule needs:
  - `scanned_files` lists `crates/**/*.rs`, `docs/**/*.md` and `ARCHITECTURE.md`;
  - `rule::comments` gives a Rust text's comments, with strings and character literals skipped.
- **Its rules so far:** every cited design path exists (`main.rs`), and every citation names its file (`rule.rs`). Each has a test that plants a bad line and checks it is named with its line.
- **The cleanup's scanner:** `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/comments.py`. Its `FLAGS` and `flagged()` are the patterns. Port them; don't call the script.

## Goal
1. **The rule,** as a new module beside `rule.rs`. In a Rust file's comments, and in a markdown file outside `docs/playtest/` (generated) and its fenced code blocks, no:
   - **slice or phase name:** `M5-T`, or `phase` followed by a phase id such as `A5` or `R3c`;
   - **design change number:** four digits starting with 0, such as `0499`;
   - **question number** (`Q0204`) outside a `Placeholder (QNNNN point N)` mark;
   - **plan decision;**
   - **quoted passage** of three words or more in double quotes.
   - **Code spans** (backticks) are code: nothing in them counts.
2. **A failure** names each file and line, with what it found, as the other two rules do.
3. **The planted test:** one line of each kind is found with its line; a code span and a Placeholder mark are not.
4. **Make it pass** on master:
   - a quoted passage that isn't the design's, such as a string the code prints: put it in backticks;
   - a design quote or history left behind: remove it, keeping any citation;
   - a match that is neither, a number that isn't a change number for instance: change the pattern, not the comment, and say which in your report.
5. **The doc:** one line in `ARCHITECTURE.md > The design is the spec`, after the Comments bullets: the test that checks them.

## Tests
- `cargo test --workspace --test sim -- design_citations::` passes.
- **The full gate,** green.

## Don't
- Don't change code or string literals, only comments and the test.
- Don't edit `docs/playtest/` or anything under `artifacts/`.

## Report
At most 6 lines:
- the rule's module and its patterns;
- how many comments you fixed, and which pattern you narrowed, with why;
- the gate's result.
