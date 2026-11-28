# Tasks CLR: Review the comment cleanup, and mend what its scripts broke

Several phases run at once, each on its own files; your launch message names your phase and your file list. **This is a comment-only phase. Your budget is 50 tool calls, a hard limit.** Don't build or run tests: the Director gates the merged result.

## Why
The cleanup (CL1 to CL10) took the design quotes and the history out of every comment (`ARCHITECTURE.md > The design is the spec`, its Comments bullets). It did most of that by regex, which breaks sentences:
- **A quote that was part of its sentence** went with it: `a unit in a doorway "walks straight out of the exit side" and stops` became `a unit in a doorway and stops`.
- **History that was a sentence's subject** left a stump: `What slice M4-O added is hashed` became `What added is hashed`.
- **A citation left alone** says nothing: `` `robo_portal.md`, however it is turned``.
- **A quote kept as prose:** one share took the quotation marks off and kept the design's words. That still copies the design.

## Your hunks
- **The list:** `python3 /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/review.py --risky fbb6d031 <files>`. For each hunk at risk it prints:
  - a header, `@@ <file>:<start>-<end> #<hash> (<its risks>)`;
  - the old lines (`- `), before the cleanup;
  - the new lines (`+ `), now;
  - in a `.rs` file, after `>`, the next line of code.
- **A hunk that only deleted lines** has the line before it as its range (`=`). To restore something, write that line again, then the restored lines. `apply` refuses the range when that line is code: then leave it.

## For each hunk
1. **Read the old and the new text.** If the new text reads well and says what the old said, without the quote and the history, leave the hunk out of your spec.
2. **Otherwise, write the new lines** in your spec, under the hunk's header copied exactly (its risks may stay or go):
   - **A quote that was part of its sentence:** say it in your own words, without quotation marks. `a unit "walks straight out of the exit side"` becomes `a unit walks straight out of its exit side`.
   - **History as a subject:** say what the code does. `What slice M4-O added is hashed so that...` becomes `The phases at a location are hashed so that...`.
   - **A bare citation:** finish the sentence, or delete it.
   - **A quote kept as prose** (the old lines quote it, the new lines keep its words without the marks): say briefly what the code does, in your own words, or delete the passage and keep its citation.
   - **Keep:** every code reference (`` [`World::clear`] ``, `` `sim/upgrades.rs` ``) and every citation the new text has. Restore a citation the cleanup dropped only where the sentence needs the design, and copy it from the old lines: never write one from memory, since a test checks each.
   - **Never quote** the design, and record no history: no slice or phase names, no change or question numbers outside a `Placeholder (QNNNN point N)` mark, no plan decisions.
   - **Keep the shape:** each line's marker (`///`, `//!`, `//`), the list items, and the `Placeholder (...)` marks. Don't wrap lines yourself.
3. **Write every fix yourself.** No script may write or change comment text; a script may only list the hunks or apply your spec.

## How
1. **Work in batches** of about 60 KB of the list: a few files at a time.
2. **Write the batch's spec** with the Write tool, apply it with `python3 /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/comments.py apply <spec>`, then run `cargo fmt --all`. If a hunk is refused, list its file again and redo it.
3. **Also clean** what `comments.py scan <files>` still lists in your files, as the cleanup's brief says (`/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/cl-comment-cleanup.md`, "For each block"), except the tool's own mistakes.
4. **Commit:** one commit for the phase.

## Don't
- Don't edit code, string literals, or files outside your list.
- Don't build, run tests or use cargo, except `cargo fmt --all`.
- Don't edit anything under `artifacts/`.

## Report
At most 5 lines:
- the hunks you mended, and how many you left as they were;
- what `scan` still lists, and why;
- anything you couldn't mend.
