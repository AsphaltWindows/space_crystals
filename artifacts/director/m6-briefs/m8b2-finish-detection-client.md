# Task M8b-2: finish detection in the client (design changes 0535, 0553): four failing tests, the unit tests, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Keep tool output short (head, grep, cut, `-q`), and read files by the lines you need (`grep -n`, then `sed -n`): the client's files are large.

## Your starting point
Your worktree starts at origin/master. Bring in the work: `git merge --ff-only worktree-agent-a7dd3d49c40a99d7b` (one WIP commit on master): M8b, detection in the client. Its brief, for what it was to build and test: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8b-detection-client.md` (read its Goal and Tests). The design: `systems/mechanics/stealth_and_detection.md` (37 lines); 0553's Verification (`artifacts/designer/changes/0553-invisible-units-refraction.md`).

## What the WIP commit has (its author's report)
- **The outline:** `MeshKey::burrowed` (`crates/game/src/object_render.rs`) also true for an always-invisible unit of the local player's.
- **The refraction:** `crates/game/src/object_render/refraction.rs` (`sync_refractions`, `Refraction`, `Refractions`): a faint wobbling ellipse in the blending material at the unit's drawn position, for `Sight::refracts` (`crates/game/src/fog/sight.rs`: a fogged sight, another player's invisible unit, not seen, a Visible tile under its box). It has no `ObjectVisual`, so picking, targeting and the minimap's `marks` never see it.
- Revealed objects, underground objects and deaths: no code changed (they follow `Sight::sees` and `Hiding`).
- **Tests:** `crates/game/tests/commands/detection.rs` (registered in `tests/commands/main.rs`): 2 pass, 4 fail; new unit tests in `crates/game/src/object_render/burrowed_tests.rs`, built but never run.

## Goal
1. **The four failing tests** (`cargo test -q -p space_crystals --test game commands::detection`):
   - `the_viewers_own_observer_is_drawn_and_selectable` (about line 188: the selection empty);
   - `an_enemy_observer_in_sight_is_a_refraction_nothing_picks` (about line 154);
   - `a_detected_observer_is_drawn_and_targetable_until_the_detector_leaves` (about line 203: the selection empty);
   - `an_undetected_mine_shows_nothing_and_a_detected_one_is_a_target` (about line 228; it passed on an earlier run, before the helpers changed).
   For each, find whether the test or the code is wrong, and fix that one. Leads from the author: a flying unit is drawn raised above its ground position (`drawn_at` in the test file; in the game an Observer's body is drawn about 35 px above its shadow), so a click at its ground position misses it; the `poke` helper; `on_minimap`'s 40 su tolerance against the ground position. Picking an object in the tests as a player would (a click on its drawn body) is right; a code change is right only where the game doesn't do what the design says. Tidy the stray braces block in `poke`.
2. **The unit tests** in `object_render/burrowed_tests.rs`: `cargo test -q -p space_crystals --lib object_render`; fix what fails.
3. **The docs:** `docs/architecture/client-architecture-visuals.md` (the owner's outline of an always-invisible unit, the refraction, `Sight::refracts`), and a line each in the module docs of `fog/sight.rs` and `object_render.rs`.
4. **The commit:** amend into one commit named `M8b: detection in the client (0535, 0553)`, with a body of a few lines, ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Checks
- **While you work:** the two commands above.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (no golden may move);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep, the perf A/Bs, QA shots (the Director takes them).
- One cargo command at a time.

## Running beside you
- **E4** (the Lancer) adds a Colonists unit: the sim's defs (`defs/colonists/`, `kind_registry!`), the client's `kinds/colonists/`, the panel's templates and snapshot, the controls doc, its client tests (`tests/commands/portals.rs` or a file of its own), `docs/playtest/m3.md`. Keep out of those.

## Don't
- **The design:** don't change its rules. No sim state; no change to what the sim reveals.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines: each failing test's cause and fix (test or code); the unit tests; the docs; the checks and anything left.
