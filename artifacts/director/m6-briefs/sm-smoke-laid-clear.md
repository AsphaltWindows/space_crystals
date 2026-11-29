# Task SM: the Shadebringer's smoke is laid clear behind it (design change 0506)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 35 tool calls, a hard limit.**

Design change 0506 (`artifacts/designer/changes/0506-smoke-laid-clear-and-edge-visibility.md`, answering Q0212) moves where Cover's smoke is laid. Its point 2, a unit at the smoke's edge seen by its tiles, is as built.

## Why
- **The design:**
  - `factions/syndicate/units/shadebringer.md > Cover (toggle)`;
  - the trail's rules, which that section points to.
- **As built (SCa, SCb):**
  - both trails, the sludge and the smoke, are laid at `patches::trail_point`: the rear edge, half the Silhouette's length (28 su) behind the centre, or the front while backing up;
  - a piece of smoke 32 su in radius laid there covers the Shadebringer's own centre, and every eye in smoke is blind (`vision/sight.rs`), so a driving Shadebringer with Cover on sees nothing;
  - the tests are in the smoke's and the sludge's test modules (`grep -rln -i 'smoke' crates/sim/tests crates/sim/src | head`).

## Goal
1. **The smoke, laid clear:**
   - while it drives, each piece of smoke is centred one smoke radius behind its rear edge, so 60 su behind its centre with the placeholder stats (the doc's numbers: take them from the defs, not from here);
   - backing up, the same on the side it moves to, if the doc says so; otherwise as built, and say which;
   - parked, it lays where the trail's rules say, and is blind then;
   - driving back into its own smoke blinds it.
2. **The sludge:** 0506 changes only the smoke. If the doc says the sludge is laid differently from what is built, report it, don't change it.
3. **Docs in the code:** SCa's reading, that a Shadebringer is blind while laying, no longer holds while it drives. Bring the module docs up to date (`patches.rs`, `vision.rs`, `vision/sight.rs`, and the smoke's own module).
4. **Tests,** by 0506's Verification:
   - a Shadebringer driving with Cover on keeps its own vision ahead of it;
   - parked, its vision goes;
   - a unit with its centre just inside the smoke's edge is seen by an enemy when a tile under it outside the smoke is Visible, if no test pins it yet.
- **The hash:** a `Patch`'s centre is hashed, so goldens with smoke may move. Re-bless only those, and say why each moved.

## Checks
- `cargo test -p sc_sim --lib`;
- the test programs with the smoke, sludge and vision tests (`grep -lE 'smoke|sludge|vision|patches' crates/sim/tests/sim_*.rs`) and `cargo test -p sc_sim --test sim_game`;
- `cargo test --workspace --test sim_golden`;
- `cargo test -p sc_ai`: if a row moves, say which and why;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `SM: the Shadebringer's smoke is laid clear behind it (0506)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **MQb4**, a QA pass: `qa/walkthrough/m6/` only.
- **The Director's gate** on DF (the paths' knowledge of a deploying site).

## Don't
- **The blindness rule:** every eye in smoke is blind, as built and confirmed. Change only where the smoke is laid.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- where the smoke is laid now, driving, backing up and parked;
- the sludge: as the doc has it or not;
- the tests;
- the goldens and `sc_ai` rows that moved, and why;
- anything left.
