# Task ZO: HP bars and effects drawn under air units far down the map

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "QA screenshots", and its client notes. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 40 tool calls, a hard limit.**

## The bug
An earlier task found that air units far down the map (ground y past about 1000 su) are drawn over the HP bars and the combat effects. Overlays should be drawn over every air unit, anywhere on the map.

- **The layers:** `crates/game/src/coords.rs`, `DrawLayer`. Each layer has a band of 100 z (`Z_BAND`), and inside a band z rises with ground y (`Z_PER_SU`, `z_at`). Overlays are the top band, over Air.
- **The likely cause, to confirm:** five meshes are spawned with `Transform::IDENTITY` and carry their layer's z only in their vertices:
  - `combat_effects/draw.rs`: the HP bars and the effects, at `DrawLayer::Overlays.base_z() + EFFECTS_Z`;
  - `command_ui/indicators/draw.rs`;
  - `selection/markers.rs`;
  - `path_overlay.rs`;
  - `shroud_view/stance.rs`.

  If Bevy 0.20 sorts transparent 2D meshes by the entity's translation z, not by their vertices', these sort near z 0, and an air unit (its entity at `DrawLayer::Air.z_at(ground_y)`, `object_render/flight.rs`) sorts over them once its ground y lifts its z past theirs.
- **Done right already:** the smoke (`patches_view.rs`, `Transform::from_xyz(0.0, 0.0, SMOKE_Z)`) and the Shroud cloud (`shroud_view.rs`, `DrawLayer::Air.base_z() - UNDER_AIR_Z`) put their z in the transform.

## Goal
1. **Confirm the cause:** by Bevy's sort key for transparent 2D meshes (in the cargo registry's Bevy 0.20 sources), and by a QA screenshot: an air unit of yours at a ground y of about 2000 su over a damaged ground unit's HP bar, which then shows under it.
   - If the cause is something else, find it, and say so.
2. **Fix it:** put each mesh's layer z in its entity's transform, with its vertices' z relative to that, so that each sorts in its own band. Keep the meshes' relative order as it is now: indicators over effects over the selection markers, as their offsets say.
3. **Tests:** a test that each of these meshes' entity z lies above the air band's top, `DrawLayer::Air.z_at` of the largest ground y a map can have. And the same screenshot after the fix, with the HP bar drawn over the air unit.

## Checks
- **The client:** `cargo test -q -p space_crystals --lib`, and the `game` target's tests of what you touch (`cargo test -q -p space_crystals --test game <module path>`);
- **the replay of the goldens:** `cargo test -q -p space_crystals --test game replay`, since it draws them;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- One cargo command or QA run at a time, in the foreground; the first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Commits
- **One commit:** `ZO: overlays drawn over air units anywhere on the map`. Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the fix is green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **MQb8**, a QA pass shooting M6's walkthrough (`qa/walkthrough/m6/`). Keep out of its files.

## Don't
- **The sim:** don't change it.
- **The layers' order:** don't change it, nor what each layer holds.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't kill processes other than the game processes your own runs started, and don't leave cargo runs or game processes going when you report.

## Report
At most 5 lines:
- the cause, confirmed or not, and how;
- the fix, and which meshes;
- the tests and the screenshots (their paths);
- the checks;
- anything left.
