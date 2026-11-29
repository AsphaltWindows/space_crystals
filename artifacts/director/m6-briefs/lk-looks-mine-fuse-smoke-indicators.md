# Task LK: a mine's fuse bar, the smoke's haze, and two order indicators (design change 0517)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work", and its client notes. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

Design change 0517 (`artifacts/designer/changes/0517-looks-mine-fuse-smoke-indicators.md`, answering Q0214) gives three looks. All are placeholders until the art pass, and no rule changes:
1. **A set-off mine** shows a progress bar under it while its fuse burns down, to its owner only. This replaces turning red.
2. **The Shadebringer's smoke** is a light, see-through haze, so its owner still sees their units inside it.
   - **Its colour** is distinct from the Shroud cloud's: pale grey-white, unless the Shroud cloud is drawn that way.
   - **Its layer:** over ground units, and under aircraft, HP bars and effects.
3. **Two indicators:**
   - **Lay Mine** marks its point, in green.
   - **Deploy into Outpost** shows a ghost of the Outpost at its site, as a placed building's ghost does, not a point marker.

## Why
- **The design:**
  - `factions/gdo/units/twister.md > Mines` (being set off);
  - `factions/syndicate/units/shadebringer.md > Cover (toggle)` (its look);
  - `systems/controls/hud.md > Indicator assignments`.
- **As built:**
  - **The mine:** `crates/game/src/object_render.rs` has the colour of a mine that is set off, marked Placeholder. Units' HP bars are drawn there too. For the sim's fuse, run `grep -rn fuse crates/sim/src | head`.
  - **The smoke:** `crates/game/src/patches_view.rs`, with its colour (a grey, mostly opaque, marked Placeholder) and its layer.
  - **The Shroud cloud,** a pattern for both colour and layer: `crates/game/src/shroud_view.rs`. It is a pale-violet haze as opaque as `LookTuning::cloud_alpha`, drawn over every ground unit and under the air units (`UNDER_AIR_Z`, the `DrawLayer` bands in `crates/game/src/coords.rs`).
  - **The indicators:** `crates/game/src/command_ui/orders.rs`, its rows `LayMine` (`look(MOVE_COLOR, Mark::At)`, marked Placeholder) and `VehicleDeployAt` (`Mark::Site(build_site)`, marked Placeholder).
    - The Move indicator's colour is green already, so Lay Mine may only need its mark removed. Check it.
    - The Build's indicator and the placement ghost show how a building's ghost is drawn at a site (`crates/game/src/command_ui/indicators.rs`, `crates/game/src/placement/`).

## Goal
1. **The mine's fuse bar:** under a set-off mine, while its fuse burns down, a bar showing the fuse left, to the mine's owner only. Draw it as the HP bars are drawn.
   - Nothing else of the mine's look changes, and no red.
   - Remove the Placeholder mark on the red. Mark the bar's look as a placeholder, citing the art direction as the other looks do.
2. **The smoke:**
   - **The colour:** pale grey-white, see-through. Give its opacity a `LookTuning` value as the cloud's has, at a light default.
   - **The layer:** over every ground unit and under the air units, as the Shroud cloud's. HP bars and effects are already drawn above the air units' band. If they aren't, say so.
   - Bring the Placeholder marks up to date: the look is the design's now, a placeholder until the art pass.
3. **The indicators:**
   - **Lay Mine:** its point marked in green.
   - **Deploy into Outpost:** the ghost of the building it deploys into (the Outpost), at its site, as a placed building's ghost looks, and no point marker.
   - Remove their "not in the design" marks: the design has these rows now.
4. **Tests:**
   - **The bar:** shown for a set-off own mine, its fraction following the fuse, and not shown to another player;
   - **the smoke:** its colour's alpha well under opaque, its colour unlike the cloud's, and its z between the ground units' and the air units';
   - **the indicators:** the `LayMine` row is green at its point; a queued Deploy into Outpost shows the Outpost's ghost at its site.
   - Where tests of these already exist, the module's tests show the form.

## Checks
- **The client:** `cargo test -p space_crystals --lib` filtered to what you touch, and the `game` target's tests of what you touch (`cargo test -p space_crystals --test game <module path>`);
- **the docs' test:** `cargo test -p space_crystals --test game playtest_docs`;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- The first build in a fresh worktree is slow: one foreground command at a time, with a timeout of at least 30 minutes.

## Commits
- **One commit:** `LK: a mine's fuse bar, the smoke's haze, and the Lay Mine and Deploy into Outpost indicators (0517)`. Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **The Director's gate on RL,** merged before you: the Relay's pointer (`crates/game/src/command_ui/cursor.rs`), the Relay row of `orders.rs`, and `docs/playtest/controls.md`. Keep to your own rows of `orders.rs`, and don't regenerate `controls.md`: the Director does at the merge.

## Don't
- **The sim:** don't change it; these are looks only.
- **As built:** the Shroud cloud's look, and the other indicators and pointers.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't kill processes, and don't leave cargo runs or game processes going when you report.

## Report
At most 6 lines:
- the mine's bar: where it is drawn, and who sees it;
- the smoke: its colour, opacity and layer;
- the indicators;
- the tests;
- the checks;
- anything left.
