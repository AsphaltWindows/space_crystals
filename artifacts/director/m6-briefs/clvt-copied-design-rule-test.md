# Task CLVT: The rule test fails on a comment that copies the design

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 40 tool calls, a hard limit.**

## Why
- **The rule:** a comment or a doc never quotes the design (`ARCHITECTURE.md`, section "The design is the spec", its **Comments** bullet).
- **What the test checks today:** the `design_citations` test (`crates/sim/tests/design_citations/history.rs`) fails on a quoted passage, but only one inside quote marks and outside backticks. A copied sentence without marks, in bold or in a code span passes it.
- **What the passes found:** five passes have just deleted about 2,100 such copies of 8 words or more. This test keeps them from coming back.

## Where things stand
- **The comment reader:** `design_citations/history.rs` reads every comment, including one after code, and every doc paragraph, skipping string literals, fences and `docs/playtest/`. Reuse its reader; don't write a second one.
- **The Director's prototype:** `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/overlap_scan.py` (Python). Read it for the rules, not the code:
  - lowercase word tokens;
  - citations removed before matching;
  - a run counts only where it isn't inside a string literal of the code.
- **Today's count:** `python3 <that tool> --count crates docs ARCHITECTURE.md`, run from the repository's root, shows 0 runs of 10 or more on master. A few runs of 8 or 9 words stay on purpose (a data table's header, a list of button names), below the test's 10. The tool skips `docs/playtest/`, as the rule does.

## Goal
1. **A copied run:** a new check fails when a comment or doc holds 10 or more consecutive words that appear, in the same order, in the design (`artifacts/designer/design/**/*.md`).
   - **Not a copy:** a citation (`path/file.md > Section`), and a run that is inside a string literal of the code (text the game shows, which the design also gives).
   - **The failure:** names each file and line, with the copied words, and says what to do instead: delete the copy, keep the citation.
2. **A quote in a code span:** a quoted passage of 3 words or more inside backticks fails when 4 or more consecutive words of it appear in the design and it isn't a string literal of the code. It is the quote that hides from the first check, for example a design rule in backticks and quote marks.
3. **Speed:** the program's tests stay fast. Measure the check alone; it should run in well under a second, for example with a set of hashed word runs.
4. **The doc:** in `ARCHITECTURE.md`, the **Comments** bullet's line on what the `design_citations` test checks names both checks.

## Tests
- **The check's own tests,** beside the existing ones in `design_citations`:
  - a planted copy fails;
  - a citation, a game string and a run of 9 words pass;
  - a backticked design quote fails and a backticked UI string passes.
- `cargo test --workspace --test sim_game -- design_citations::` passes on master, after the passes have merged. If it fails, list what it finds in your report and don't change the comments: the Director decides.
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Don't
- Don't change comments or docs: the passes have just done that.
- Don't change code outside `crates/sim/tests/design_citations/` and `ARCHITECTURE.md`. Don't edit anything under `artifacts/`.

## Report
At most 5 lines:
- the check's thresholds and exclusions;
- its time;
- what it finds on master;
- the gate's result.
