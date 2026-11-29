# Task CLS: Delete the definitions' comments that restate the design's stats

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 50 tool calls, a hard limit.** This pass changes comments, docs and one test, never the sim's code.

## Why
- **The rule:** a comment never quotes the design. Where a reader needs the rule, the comment gives its location, `path/file.md > Section` (`ARCHITECTURE.md`, section "The design is the spec", its **Comments** bullet).
- **What's left:** the definitions restate the design's stat table, field by field: `max_hp: Some(400.0), // MaxHP 400`, `base: UnitBase::LightInfantry, // UnitBase - LightInfantry`. A few restatements sit on lines of their own (`// Silhouette - 36x36 space units`). The values are in the code, and each def module's doc cites its design file. The user decided that these go before M6 adds more definitions.
- **What else they carry:**
  - 115 are the same two citations, repeated on every definition: `selectable` cites `core/entities.md > Object Type`, and `needs_flat_ground` cites `core/map.md > Elevation`.
  - About ten carry history (`(user, 2026-11-24)`) or an assumption (`(assumed)`).

## The worklist
Work from your worktree's root. `T=/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools`. Keep your files in `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/clv/cls/`.
- `python3 $T/def_comments.py list > <your dir>/list.txt` lists 1,220 comments:
  - each comment after code in `crates/sim/src/defs/`;
  - each comment-only line there that reads as a stat line.

  Each comes as `<path>:<line>`, a tab, `after` or `own`, a tab, the code before it, a tab, and its text.
- `python3 $T/def_comments.py apply <keeps>` deletes every listed comment except the ones in `<keeps>`. That file has one line per comment you keep: `<path>:<line>`, a tab, then the text to keep, either the listed text or your new one. Run `apply` once, on the tree you listed, then `cargo fmt --all`. Its docstring has the details.
- **Not listed:** about 15 comment-only citations inside the def literals. Read them with `git grep -nE '^\s*// .?[a-z_/]+\.md' -- crates/sim/src/defs` and edit them by hand. A citation of `core/map.md > Elevation` goes, because the field's doc cites it.

## By hand, not by script
Read the whole list and decide each comment yourself; the script only applies your keeps. Nearly all of them go. Keep only these, in `<keeps>`:
- **A citation of another file:** this definition's value comes from a design file other than its own, which its module doc cites. Keep the citation alone, `path/file.md > Section`, with a real heading of that file as its section, never a stat line such as `> Selectable - true`. The two citations that every definition repeats are not kept: they go once on the field's doc (below).
- **A placeholder:** a value the design doesn't give, marked `Placeholder (QNNNN point N)` or `Placeholder (not in the design: why)` (`ARCHITECTURE.md`'s rule on placeholders). For an `(assumed)` note, check the definition's design file:
  - it gives the value: delete the note;
  - it doesn't: write the placeholder mark, and list it in your report.
- **A note the code can't say:** a trap, or how a test's expected number is derived ("about 12.7° a frame"), in your own words. Never the design's rule.

History, a date or `(user, …)`, always goes.

## The field docs
Some deleted comments carry something that neither the code nor the field's doc says. Put it once on the field's doc in its type, one line at most per field. The types are `ObjectDef` in `crates/sim/src/defs.rs`, `UnitDef` in `defs/units.rs`, `StructureDef` in `defs/structures.rs`, and the part types. A field doc may get:
- **Its unit,** where the field's name and doc don't give it: `footprint`'s space units.
- **The design's name for it,** where the field's name differs: `footprint` is the Silhouette, `category` the Entity Type.
- **The citation the definitions repeated:** `selectable` cites `core/entities.md > Object Type`. `needs_flat_ground` already cites its section.

## The rule test
In `crates/sim/tests/design_citations/copies.rs`:
1. **Comments after code on consecutive lines read as one text.**
   - Drop the `parts` condition in `copies_in`, in both places.
   - Update the module doc's "What is read" bullet.
   - The planted test has a case of two comments after code that form a copy only together. It now passes; make it a case the check names.
2. **A new check:** in a file that holds a kind's `ObjectDef` literal (`..ObjectDef::NONE`), a comment after code is either a citation or a `Placeholder (…)` mark.
   - Its failure names the file and line, and says where the rest goes: the module doc's citation, or the field's doc.
   - Its planted test: a stat comment fails; a citation and a placeholder pass.
3. `cargo test --workspace --test sim_game -- design_citations::` passes on your tree.

## The docs
- **The definition's item:** item 1 of the section "Adding a unit or structure" in `ARCHITECTURE.md`, and item 1 of `docs/architecture/adding-a-unit-or-structure.md`. Both say "every number the design gives the object, each cited". Rewrite them: no comment restates a number. The module doc cites the design file, and a comment after a field is only a citation of another file or a placeholder mark.
- **`ARCHITECTURE.md`'s Comments bullet:** its line on the `design_citations` test names the comments after code read together, and the new check.

## Done when
- `python3 $T/def_comments.py list` shows only your keeps.
- **No code changed:** `python3 $T/code_unchanged.py` names only `crates/sim/tests/design_citations/copies.rs`, your test change. It ignores comments, whitespace and trailing commas, because rustfmt joins a literal's lines once their comments go.
- `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets -- -D warnings`.
- `cargo test --workspace --test sim_game -- design_citations::` passes.
- **Committed in your worktree:** `Comments: defs: the stat lines deleted; the copy rule reads a field's comments together`.

## Don't
- Don't change code, except the test in `crates/sim/tests/design_citations/`.
- Don't edit anything under `artifacts/`.
- Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 5 lines:
- the counts: deleted, and kept by kind;
- each placeholder you wrote, with its field and why;
- the field docs you added;
- the new check, and its result on your tree.
