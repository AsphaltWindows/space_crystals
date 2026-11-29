# Task CLV: Delete the design's sentences copied into comments and docs

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **This pass changes comments and docs only, never code. Your launch prompt names your phase, its paths and its budget, a hard limit.**

## Why
- **The rule:** a comment never quotes the design. Where a reader needs the rule, the comment gives its location, `path/file.md > Section` (`ARCHITECTURE.md`, section "The design is the spec", its **Comments** bullet).
- **What's left:** an earlier cleanup removed the quotes with quote marks. About 2,100 passages of 8 words or more still copy the design word for word: their marks were taken off, they were never marked, or they are in bold or in backticks.
- **The user doubts these comments are useful.** So deletion is the default: the design is the spec, and the code says what it does.

## The worklist
Work from your worktree's root. `T=/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools`.
- `python3 $T/overlap_scan.py <paths>` prints each comment block, or doc paragraph, that copies the design:
  - its header, `@@ <path>:<start>-<end> #<hash>`, as `comments.py apply` takes it;
  - its lines;
  - `! <k> words: <the copied words>`, one line per copied run, in lowercase without punctuation;
  - in a .rs file, `> <the next line of code>`: what the comment documents.
- A comment after code on its line is listed as `@@ <path>:<line> trailing`. Fix it with the Edit tool, changing only the comment.
- `python3 $T/overlap_scan.py --count <paths>` prints the runs left per file and the totals.
- **Spec files:** `python3 $T/comments.py apply <spec>`. Its docstring (`head -20 $T/comments.py`) gives the format: each block's header, then its new lines, or none to delete it. It refuses a block whose lines changed since the scan, and a range that holds code. Keep your specs outside the worktree, in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/clv/<your phase>/`.
- **Batches:** a batch is a few whole files. Scan them, write one spec for all their blocks, then apply it. Scan each batch right before you write its spec, because an apply moves the lines below it.

## By hand, not by script
- **Read each block and write its new lines yourself.** A script may apply your specs (`comments.py apply`) and count what's left; it may not choose what to keep. A first attempt dropped every sentence that shared words with a copy: it lost the notes on how the code works and glued the rest into broken prose.
- **Each line you keep reads on its own.** No sentence starts in the middle ("Its numbers…" after a citation's colon) or hangs off a colon that no longer leads anywhere. A list stays a list: never merge its items into a paragraph.
- **Batches:** about 25–40 blocks per spec, read whole before you write it.

## Each block
1. **Delete the copied words.** Bold marks (`**…**`) or backticks around them go too. If the block cites the section, keep the citation; if the copy came from a section the block doesn't cite, you may add its citation.
2. **Keep only what the code can't say itself:**
   - what an item is for;
   - a reason that the code doesn't show;
   - an invariant or a trap;
   - how the code maps a rule onto its own types and steps.

   Write it in your own words, as briefly as you can. **Don't paraphrase the design's rule:** a paraphrase is the same copy in other words, and the citation already points to the rule.
3. **Nothing left:** delete the block.
   - **A doc comment (`///`, `//!`):** if it would lose everything, keep one line that says what the item is, in the code's terms, plus its citation if it implements a design section.
   - **A test:** keep at most the citation of the rule it checks; its name says the rest.
4. **A run of 8 or 9 words** that is a list of names (the four Cults infantry types) or a term may stay. List each one you keep in your report.

## Done when
- **Wraps:** `python3 $T/reflow.py --fix master $(git diff --name-only master)` re-wraps each paragraph your edits left with a broken wrap (a line far short of 120 columns, or over it). It changes only whitespace, and stops if a word would change. Run it once, after your last apply.
- `overlap_scan.py --count <your paths>` shows **0 runs of 10 words or more**, and every run of 8 or 9 words left is listed in your report.
- **No code changed:** `git diff master -- '*.rs' | grep -E '^[-+][^-+]' | grep -vE '^[-+]\s*//'` prints only the lines whose trailing comments you edited.
- `cargo clippy --workspace --all-targets -- -D warnings` is clean, which covers the doc-comment lints such as an empty `///` line left at a block's end or a list item's lazy continuation.
- `cargo test --workspace --test sim_game -- design_citations::` passes. It checks that a citation names a real file and section, and the comment rules.
- **Committed in your worktree:** `Comments: <your phase's area>: the design's copied sentences deleted`.

## Don't
- **Don't change code:** string literals and tests' logic included. Change only the comments and docs in your paths: other phases work on the other paths beside you.
- Don't edit anything under `artifacts/`.
- Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 5 lines:
- the `--count` totals before and after, and how many blocks were deleted or shortened;
- the runs of 8 or 9 words kept, each with why;
- anything left undone.
