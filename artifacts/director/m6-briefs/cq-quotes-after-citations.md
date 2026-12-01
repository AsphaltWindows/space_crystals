# Task CQ: remove the short design quotes left after citations, and a rule that keeps them out

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.**

## Why
- **The rule:** comments and docs never quote or paraphrase the design. They cite its location only (`ARCHITECTURE.md > The design is the spec`, its Comments bullets).
- **The guard's gap:** the copy rule (`crates/sim/tests/design_citations/copies.rs`) flags a copied run of `RUN` (10) words or more, so shorter quotes slipped through. Most sit right after a citation and its colon:
  - `` (`factions/gdo/units/supply_chopper.md > Cargo`: One kind at a time) ``
  - `` (`factions/cults/augmentation.md > Eligibility`: Cults infantry only; ``
  - `grep -rnE '\.md( > [^`]*)?`: [A-Z][a-z]' crates --include=*.rs` finds 102 such lines in 77 files. There may be more that begin in lowercase.
- **Not every colon after a citation is a quote.** The author's own gloss of what the code holds is fine:
  - `` `factions/gdo/structures/barracks.md > BarracksInstanceState`: a producing structure's state ``
  - `` `factions/gdo/overview.md > Supplies`: the bank ``

## Goal
1. **The rule,** in `copies.rs` beside the copy rule, reusing its word runs of the design:
   - The text after a citation and its colon, up to the end of its sentence or of its parenthesis, holds no run of `QUOTE_RUN` (4) words in a row that the design holds.
   - A failure names each file and line, as the other rules do.
   - **A planted test:** a short quote after a citation is found, with its line. A gloss of the author's own, whose words the design doesn't hold in that order, is not found.
2. **Fix what the rule finds, in comments and docs only:**
   - **Remove the quoted text and keep the citation:** `` (`…/supply_chopper.md > Cargo`: One kind at a time) `` becomes `` (`…/supply_chopper.md > Cargo`) ``.
   - **Where the sentence then needs something,** say in your own words what the code does, never what the design says.
   - **How:** a script is fine for the plain cases, where the quote runs to the closing parenthesis or the sentence's end. Read each other case before you change it.
   - **A false positive** (the author's own words that the design happens to hold): reword the gloss, or narrow the rule, and say which in your report.
3. **The count:** how many lines and files changed.

## Checks
- **While you work:** `cargo test -q -p sc_sim --test sim_game design_citations`.
- **At the end:**
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo doc --no-deps -q -p sc_sim` with no new warning, since a removed text may have held an intra-doc link;
  - **a comments-only check:** in `git diff`, every changed line outside the design_citations tests is a comment or a markdown line.
- One cargo command at a time, in the foreground. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.
- **Not run by you:** the full test suite. The Director gates at the merge.

## Commits
- **One commit:** `CQ: the short design quotes after citations removed, and the rule that keeps them out`. Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the rule and its planted test are in, and amend as you fix. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **Code:** change no code and no string literal: comments, docs and the test only.
- **Lines:** keep them within 120 columns. Don't reflow untouched comments.
- **Paths:** don't edit `docs/playtest/` (generated) or anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the rule and its planted test;
- what it found, and how many lines and files you changed;
- the false positives, and what you did with each kind;
- the checks;
- anything left.
