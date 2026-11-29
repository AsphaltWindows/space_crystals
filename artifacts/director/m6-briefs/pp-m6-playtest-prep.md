# Task PP: M6's playtest prep: two small fixes, a start check of every pairing, the guide

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "QA screenshots", and its client notes. Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.**

The user will playtest M6 next: `docs/playtest/README.md` (how to start each pairing, and against the computer) and `docs/playtest/m6.md` (the current guide). This task makes the game ready for it.

## Goal, in this order
1. **A burrowed unit's tag** (client): a burrowed Subterranean Transport is drawn as an outline to its owner (`factions/syndicate/units/subterranean_transport.md > Looks`; `crates/game/src/object_render.rs`, `MeshKey::burrowed`, `units::burrowed_mesh`). Its two-letter type tag (`object_render/units.rs`, `UnitTag`) is drawn opaque over that outline and hides it.
   - The fix: while the unit is burrowed, draw its tag as faint as the outline, and back to normal once it has surfaced.
   - A test in `object_render`'s tests (beside `burrowed_tests.rs`), and a QA screenshot of a burrowed Transport (`qa/walkthrough/m6/` scene s6_transport has one).
2. **s3's short smoke trail** (`qa/walkthrough/m6/gen_syndicate.py`, scene s3_shade; `run.sh`'s line for its shot 03-cover at tick 250):
   - In the shot, the Shadebringer's Cover trail is short. Cover goes on at tick 150 and the westward Move is given at 152. By 250 the Shadebringer has had to stop from its eastward drive, turn (its turning radius is 80 su) and accelerate (1 GU/s², `crates/sim/src/defs/syndicate/units/shadebringer.rs`).
   - Find out by the sim how far it drives west between 152 and 250, and why: its own movement, or the map (is there water or a cliff on its way?).
   - If its movement explains the trail, change the scene so the shot shows a long trail (Cover on earlier, or the shot later), re-shoot it, and look at it.
   - If the game is at fault, don't fix it: report it, with a failing test marked `#[ignore = "bug: ..."]`.
   - MQb5's throwaway replay test for any scene's commands: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6mqb5_qa_replay.rs` (don't commit it).
3. **A start check of every pairing,** in release (`cargo build --release` first):
   - For each of the 16 pairings in `docs/playtest/README.md > Starting a pairing`, on `maps/playtest.json` with both slots played by the computer (`--ai 1,2`; README `> Playing against the computer`):
     - run 4800 ticks (five minutes of game time) as a QA run (`docs/architecture/qa-mode.md > QA mode`), with `--fast`, a screenshot at the last tick, and `--exit-at-tick`;
     - keep its stderr and check for any panic, error or warning line.
   - Look at four of the screenshots (one per faction on player 1's side). Say what each shows in a line.
   - A panic or error is a bug: report it with its pairing, its tick and its message, and a failing test if you can isolate it. Don't fix the game.
   - Check that the README's start commands work as written: one pairing with `cargo run -- ...` as printed.
4. **The guide** (`docs/playtest/m6.md`):
   - its "Known issues and accepted behaviour" brought up to date with items 1 to 3;
   - a "What to try" list, if it has none, of M6's new units and mechanics, each in one line, with the key or the order to use. Take them from the guide's own sections; don't invent behaviour.
   - Then the docs tests: `UPDATE_DOCS=1 cargo test -q -p space_crystals --test game playtest_docs` if the generated files need it, then `cargo test -q -p space_crystals --test game playtest_docs` and `cargo test -q -p sc_sim --test sim_game design_citations`.

## Checks
- `cargo test -q -p space_crystals --lib`, and the `game` target's tests of what you touch (`cargo test -q -p space_crystals --test game <module path>`);
- `qa/walkthrough/m6/run.sh` with `SCENES='s3_shade|s6_transport'`, and every screenshot it names written;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- One cargo command or QA run at a time, in the foreground; the first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.
- Not run by you: the full test suite. The Director gates at the merge.

## Commits
- **One commit:** `PP: M6's playtest prep (a burrowed unit's tag, s3's trail, every pairing started)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once item 1 is green, and amend after each item. If the budget message comes before the end, amend what you have and list what is left.

## Running beside you
- **RG**, a refactor of the ground fields in the sim (`crates/sim/src/patches.rs`, `shroud.rs`, `vision/smoke.rs`), with renames in the client's `patches_view.rs` and `shroud_view.rs`. Keep out of those files.

## Don't
- **The sim:** don't change it. Don't change any design rule or number.
- Don't edit anything under `artifacts/`. Don't commit the throwaway tests or the pairings' screenshots (keep those in a scratch folder of yours and give their paths).
- Don't kill processes other than the game processes your own runs started, and don't leave cargo runs or game processes going when you report.

## Report
At most 8 lines:
- item 1: the fix, the test, the screenshot's path;
- item 2: why the trail was short, and what changed;
- item 3: the 16 pairings, each started and ran to 4800 or not; any panic or error with its pairing and tick; the four screenshots' paths and a line each;
- item 4: the guide's changes;
- the checks;
- anything left.
