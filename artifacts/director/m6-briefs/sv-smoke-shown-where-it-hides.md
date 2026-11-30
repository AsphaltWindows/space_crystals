# Task SV: smoke shown over the tiles it hides (design change 0527)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "Goldens" and "QA screenshots", and its client notes. Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.**

## The design
- `systems/mechanics/energy_and_effects.md > Ground fields` (its "Who sees it", the sub-item for a field that blocks sight) and `factions/syndicate/units/shadebringer.md > Cover (toggle)` (its "Where it shows").
- The change entry: `artifacts/designer/changes/0527-smoke-shown-where-it-hides.md`, with its Verification.
- In short: a field that blocks sight is shown over the tiles each player would see if the smoke weren't there, inside one of their objects' sight with nothing but smoke in the way. Every player, its owner included, sees a haze where their sight ends. Smoke out of their sight stays hidden.

## As built
- **The sim:** smoke blocks sight in phase 5f (`crates/sim/src/vision/sight.rs`, `stamp` and `stamp_near_smoke`; `vision/smoke.rs`, the derived copy of the smoke). An eye with no smoke near it takes a fast path with no smoke check, and that path must stay as fast as it is.
- **The client:** `crates/game/src/patches_view.rs` draws a field's discs clipped to the tiles that `fog::Sight::shows_field` passes (`crates/game/src/fog/sight.rs`: Visible tiles). Smoke hides its own tiles, so today only its edges show.

## Goal
1. **The sim: a smoke-free sight pass,** for display only:
   - for each player, the tiles under smoke that would be Visible to them if the smoke weren't there;
   - computed only while smoke exists, and only for the eyes whose sight reaches smoke (those that take `stamp_near_smoke`). The fast path stays as it is.
   - It is derived each tick, like the vision's smoke copy. It must change nothing in the game: keep it out of the state hash, the saves and every rule.
   - An eye in smoke is blind (`> Cover (toggle)`). For this pass, read "if the smoke weren't there" literally: the pass ignores smoke, so the owner of a unit parked in its smoke sees the haze around it.
2. **The client:** a field that blocks sight (`FieldDef::blocks_sight`) is drawn over the tiles that are Visible or in that set. Every other field keeps `shows_field` as it is. With the fog off (F3) everything shows, as now.
3. **Tests**, the entry's Verification as sim and client tests:
   - Cover laid between two groups: both players see the smoke over the trail's tiles their units' sight meets;
   - smoke laid where no enemy has sight is not shown to that enemy;
   - the owner sees the haze round its own Shadebringer parked in its smoke.
4. **A QA shot:** re-shoot the walkthrough's `s3_shade` (`qa/walkthrough/m6/run.sh`, `SCENES=s3_shade`), and look at its 03-cover shot: the smoke should now show as a continuous haze along the trail.
5. **The docs:** `docs/playtest/m6.md`:
   - its known issue "The smoke shows only in fragments" becomes the new behaviour, in a line of the Shadebringer's section;
   - its "Design questions from M6": Q0228 is answered.
   - Then the docs tests: `cargo test -q -p space_crystals --test game playtest_docs` (regenerate first with `UPDATE_DOCS=1` if it asks) and `cargo test -q -p sc_sim --test sim_game design_citations`.

## Checks
- `cargo test -q -p sc_sim --lib`, the sim programs with the smoke's tests (`grep -l 'smoke\|Cover' crates/sim/tests/sim_*.rs`), and `cargo test -q -p sc_sim --test sim_golden` (no golden re-blessed);
- `cargo test -q -p space_crystals --lib` and the `game` target's `patches_view` and fog tests, if any;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- **Perf:** the Director A/Bs `smoke_perf`, `vision_perf` and `movement_perf` at the merge. Don't run the perf benches yourself.
- One cargo command or QA run at a time, in the foreground; the first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.
- Not run by you: the full test suite. The Director gates at the merge.

## Commits
- **One commit:** `SV: smoke shown over the tiles it hides, to whoever would see them but for it (0527)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once item 1 is green, and amend after each item. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **Behaviour:** don't change what any unit sees or does: the pass is for display. Don't change any design rule or number.
- **Goldens:** don't re-bless any.
- Don't edit anything under `artifacts/`.
- Don't kill processes other than the game processes your own runs started, and don't leave cargo runs or game processes going when you report.

## Report
At most 7 lines:
- the pass: where it lives, when it runs, what it marks;
- the client's rule;
- the tests;
- the QA shot's path, and what it shows;
- the docs;
- the checks;
- anything left.
