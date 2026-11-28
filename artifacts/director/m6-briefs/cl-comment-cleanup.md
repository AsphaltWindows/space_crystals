# Tasks CL1 to CL10: Clean the comments: no design quotes, no history

Ten phases run at once, each on its own files; your launch message names yours. **This is a comment-only phase. Your budget is 60 tool calls, a hard limit.** Don't build or run tests: the tool below changes only comment lines, and the Director gates the merged result of all ten.

## The rule
`ARCHITECTURE.md > The design is the spec`, its Comments bullets:
- **Never quote the design.** Where a reader needs the design, give the section's location only: `path/file.md > Section`.
- **Record no history:**
  - no slice or phase names (`M5-T`, `R3c`);
  - no design change numbers (`0499`);
  - no question numbers outside a `Placeholder (QNNNN point N)` mark;
  - no plan decisions;
  - nothing on what the code did before.
- **Keep what explains the code:** what it does and why, where the code doesn't say it itself.

## Your files
| Phase | Files |
|---|---|
| CL1 | `ARCHITECTURE.md`, and `docs/` except `docs/playtest/` (generated) |
| CL2 | `crates/sim/src/defs/` and `crates/sim/src/defs.rs` |
| CL3 | `crates/game/src/command_ui/` |
| CL4 | the `.rs` files directly in `crates/sim/src/`, except `defs.rs` |
| CL5 | `crates/sim/src/sim/` and `crates/sim/src/orders/` |
| CL6 | the other folders of `crates/sim/src/`: all but `defs/`, `sim/` and `orders/` |
| CL7 | `crates/game/src/`, except `command_ui/`, and `crates/ai/` |
| CL8 | `crates/game/tests/`, and the `.rs` files directly in `crates/sim/tests/` |
| CL9 | the folders of `crates/sim/tests/` from `agent_gathering/` to `hand_of_heaven/`, in name order |
| CL10 | the folders of `crates/sim/tests/` from `holding/` on |

Touch no other file.

## The tool
`python3 /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/comments.py`; with no arguments it prints its usage. In short:
- **`count <paths>`** lists the flagged lines per file.
- **`scan <paths>`** lists each block to clean:
  - a header, `@@ <file>:<start>-<end> #<hash>`;
  - then the block;
  - then, after `>`, the next line of code.
- **`apply <spec>`** replaces each block in your spec file with the lines under its header, or deletes it if there are none.
  - It adds the indentation and wraps at 120 columns.
  - It refuses a block whose lines changed since the scan, and a range with code in it.

A script has already deleted the bare tags, like `(slice M5-T)`. What the scan lists needs a reader.

## How
1. **Work in batches of about 100 blocks:** `scan` a few files or folders at a time.
2. **Write the batch's spec** with the Write tool: each block's header line, copied exactly, then its new lines. For each block:
   - **A design quote:** drop it. If the sentence still needs the design, keep the citation that was there. Never write a citation from memory: a test checks every one.
   - **History:** drop the tag, number or clause, and keep the rest of the sentence.
   - **A block that only quotes the design or records history:** delete it. Or keep just its citation, if no nearby doc cites that section.
   - **Quoted text that isn't the design's** (a string the code prints, a test's expected output): put it in backticks, as code.
   - **The block's shape:** keep each line's marker (`///` documents an item, `//!` a module, `//` is a note) and its lists. Don't wrap lines yourself.
   - **A block flagged by mistake** (no quote, no history): leave it out of the spec.
3. **Apply the spec,** then run `cargo fmt --all`. If a block is refused, scan its file again and redo it.
4. **When your files are done,** scan all of them again. Nothing may be left except the tool's own mistakes, which you list in your report.
5. **Commit:** one commit for the phase.

## Don't
- Don't edit code, string literals or unflagged comments.
- Don't build, run tests or use cargo, except `cargo fmt --all`.
- Don't edit anything under `artifacts/`.

## Report
At most 5 lines:
- the blocks you rewrote and the ones you deleted;
- what the final scan still lists, and why;
- any comment that seemed to record an open design question.
