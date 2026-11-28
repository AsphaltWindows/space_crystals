# Tasks CLF: Finish the comment cleanup: what the scanner still finds

Several phases run at once, each on its own files; your launch message names your phase and your file list. **This is a comment-only phase. Your budget is 50 tool calls, a hard limit.** Don't build or run tests: the Director gates the merged result.

## Why
The cleanup (CL) and its review (CLR) took most design quotes and history out of the comments and docs (`ARCHITECTURE.md > The design is the spec`, its Comments bullets). Their scanner matched one line at a time, so it missed:
- quotes and code spans wrapped across two lines;
- slices named by a letter (`slice Q`, `Slices V and F`) and the change marks they left (`**(D)**`);
- references to the Director's plan (`The plan's acceptance, refunds:`, `plan decision T36`, `artifacts/director/m3-plan.md`);
- a few files the cleanup never reached (`crates/game/src/kinds/`).

The scanner now reads each comment block as one text and knows these patterns. Your list is what it still finds.

## Your list
- **In a `.rs` file:** `python3 /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/comments.py scan <files>` prints each flagged block: a header `@@ <file>:<start>-<end> #<hash>`, the block, then after `>` the next line of code.
- **In a `.md` file:** `python3 /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/mdhits.py <files>` prints each hit as `<file>:<line>: <kind>: <context>` (code spans show as blanks). Open the file at that line to read it.

## For each block or hit
- **A design quote:** say briefly, in your own words and without quotation marks, what the code does; or delete it and keep its citation. Never keep the design's words without the marks.
- **History:** delete the tag, number or clause, and mend the sentence so that it says what the code does:
  - slice and phase names, by number or letter (`M5-T`, `slice Q`), and change marks (`**(D)**`);
  - design change numbers (`0367`), and question numbers outside a `Placeholder (QNNNN point N)` mark;
  - plan decisions (`plan decision T36`), the plan's acceptance or risks, and paths under `artifacts/director/`. A lead-in such as `The plan's acceptance, refunds:` becomes `Refunds:`;
  - notes on when or in what order things were built, and on what the code did before.
- **Quoted text that isn't the design's** (a label the client draws, a string the code prints or reads, a test's expected output): put it in backticks, as code.
- **Keep:** every code reference (`` [`World::clear`] ``, `` `sim/upgrades.rs` ``), every citation, and every `Placeholder (...)` mark. Never write a citation from memory: a test checks each one.
- **Keep the shape:** each line's marker (`///` documents an item, `//!` a module, `//` is a note) and the list items. Don't wrap lines yourself.
- **The tool's mistakes** (a string literal read as a comment, a list of ids in quotes, a rule's own wording): leave them, and list them in your report.

## How
1. **Work in batches** of a few files.
2. **`.rs`:** write the batch's spec with the Write tool: each block's header copied exactly, then its new lines. Apply it with `comments.py apply <spec>` from your worktree's root, then run `cargo fmt --all`. If a block is refused, scan its file again and redo it.
3. **`.md`:** mend each hit with the Edit tool. A mark that recurs, such as `**(G)** `, may go with one Edit using `replace_all`.
4. **Write every fix yourself.** No script may write or change comment text; a script may only list the hits or apply your spec.
5. **When your files are done,** list them again: only the tool's mistakes may be left.
6. **Commit:** one commit for the phase.

## Don't
- Don't edit code, string literals, or files outside your list.
- Don't build, run tests or use cargo, except `cargo fmt --all`.
- Don't edit anything under `artifacts/`.

## Report
At most 5 lines:
- the blocks or hits you mended;
- what the list still shows, and why;
- anything you couldn't mend.

## CLF06: quotes in backticks
The scanner skips code spans, and the cleanup put some design quotes in backticks as if they were strings: `` `"a half-raised shield gives none"` ``. Your list is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/clf/hits_06.txt`: each double-quoted passage of three words or more inside backticks, as `<file>:<line>: <the span>`. For each:
- **A string the code prints or reads, a label the client draws, a name, or a mark** (`` `"Placeholder (not in the design)"` ``): leave it.
- **A design quote:** treat it as any design quote above: say what the code does in your own words, without the marks and backticks, or delete it and keep its citation.

## CLF07: plan decisions and risks by their ids
The scanner now also finds the Director's plan decisions and risks named by id: `Plan decision T4:`, `(T11)`, `T78's geometry`, `D39's placeholder`, `risk R11`, `risk R1 of the M2 plan`. They are history. Delete each id, and mend its sentence so that it says what the code does: `Plan decision T4: the sim checks a Place again as it applies it` becomes `The sim checks a Place again as it applies it`; `T78's geometry on rotated pairs` becomes `The geometry on rotated pairs`. Your list is what `comments.py scan` and `mdhits.py` print for your files; the scanner's other mistakes (a string literal, a list of ids in quotes) stay.
