# Task R5: parts that inherit the terrain (the Terrain material)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
A new rendering capability (`core/art_direction.md > Parts that inherit the terrain`; the first user is `factions/cults/structures/garrison.md > Look`, its mound). Some parts of a building show the ground they stand on: the texture and colour of the tile beneath each point of the part, lit and shaded by the part's own shape. A footprint over two tile types blends with each where it stands, and a custom tile texture works with no new art.

This is the render tool, the asset contract and the client. No sim change. No real asset uses it yet: the Art Director is modelling the Garrison's mound with it now. Build and test it on a fixture asset of your own.

The Director's decisions (`artifacts/director/art/notes/0020-terrain-material-for-parts-that-inherit-the-ground.md`, already sent to the Art Director):
- **The model marks the surfaces with a material named `Terrain`**, in the same part as the rest of the building. It works like `TeamColor`: its base colour is ignored and the tool renders it in its own neutral grey, so the pixels hold the shading only. Its roughness, metallic and normal input are kept.
- **The tool writes, per pixel, the share of its covered sub-pixels that are `Terrain`, and the screen lift from the pixel down to its ground point**, in native px. In the 3/4 view a raised surface's pixels sit above their ground point, so the client must sample the tile under the part's plan position, not under the pixel. The file layout is yours. For example, a third sheet `<part>.ground.png` (linear RGBA: red the share, green the lift, alpha set where red is), written only for a part that has `Terrain` surfaces, and named in `sprite.json`. Keep `<part>.png` and `<part>.mask.png` byte-identical for assets without `Terrain`.
- **The client draws the ground into those pixels**: at each pixel with a `Terrain` share, it samples the map's ground at the pixel's ground point (the pixel's position moved down by its lift) and multiplies it by the sprite's grey shading, normalised so that the neutral grey under full light gives the tile's own colour. It mixes that in by the share. The method is yours: for example, sampling the ground layer already drawn to the screen, or the tile textures by the ground point's world position. Elevation (a building on a raised level) must sample the tile the building stands on.
- **The contract becomes draft 3**: document `Terrain` under The model's names, the new layer under The sprites, and bump the draft in its Version line, noting that draft 3 changes no source made for draft 2. The Director announces it to the Art Director in a note once merged.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the render tool's tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4c8639ba7443c90b/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'for t in test_pure.py test_materials.py test_render.py; do blender -b --factory-startup --python tools/render/tests/run.py -- $t 2>&1 | tail -3; done' > target/r5_base.txt`

## The map
- The contract: `artifacts/director/art/contract.md`. **Read-only for you, except that it is yours to update in this task**: it's the Director's file, under `artifacts/director/`, and this task's one exception to the no-artifacts rule. Its sections: The model's names (~57, `TeamColor` ~59), The sprites (~87, the mask ~92, `sprite.json` ~93).
- The render tool: `tools/render/render.py`, `tools/render/render_tool/` (`scene.py`, `reduce.py`, `sheet.py`, `layout.py`, `exr.py`, `config.py`; `TEAM_GREY` in `render.py` ~25). Its tests are `tools/render/tests/` (`run.py`, `test_materials.py`, `test_render*.py`, fixture assets under `tests/assets/`). Blender 5.3.1 is on PATH as `blender`; the tool refuses any other.
- The client:
  - sprite loading is `crates/game/src/sprites.rs` (~230 the mask, `clear_uncovered_tint`);
  - the sheet format is `crates/game/src/sprites/format.rs`;
  - the material and shader are `crates/game/src/sprites/material.rs` and `sprite.wesl`;
  - drawing is `crates/game/src/sprites/draw.rs`;
  - buildings are drawn from `crates/game/src/object_render/structures.rs`;
  - the ground is drawn by `crates/game/src/map_render.rs`.
- The sprites folder: `crates/game/assets/sprites/<kind>/`. Don't re-render any real asset unless you must (if the layout change requires it, re-render and say which).

## Your goals, in this order (one commit of your own, `R5: parts that inherit the terrain (the Terrain material)`, amended after each)
1. **The base**: your first command's output.
2. **The render tool**: `Terrain` surfaces rendered in the neutral grey, with the share and the lift layer written.
   - A fixture asset under `tools/render/tests/assets/`: a small block building with a `Terrain` mound around a plain-material box.
   - Tests:
     - the share is 1 on the mound's pixels and 0 on the box's;
     - the lift is 0 at the mound's foot and grows up its slope, matching the projection within a pixel;
     - an asset without `Terrain` renders byte-identical to master (pick an existing fixture).
3. **The contract**: draft 3 as above.
4. **The client**:
   - the new layer loaded;
   - the ground drawn into the `Terrain` pixels with the shading on top;
   - an asset without the layer drawn exactly as before.
   - Client tests on the fixture's sheets, copied into a test folder or built in the test:
     - (a) on one tile type the mound's pixels take that tile's colour, shaded;
     - (b) on another tile type they take that one's;
     - (c) across two tile types each pixel takes the one under its ground point;
     - (d) the box's pixels are unchanged on every tile.
5. **A screenshot**: the fixture building (or a stand-in sprite with a `Terrain` layer) standing across two tile types in the running client, saved under your worktree's `target/` and named in your report. If the client can't load a fixture sprite outside `assets/sprites/` without a code path the game doesn't need, say so and give the client tests instead.
6. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - every render tool test file through `run.py`: all pass;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs tools | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: **HH1** (the Hand of Heaven's pass: its def, `blight.rs`, the approach tests, the client's missile arc in `combat_effects/projectiles.rs`) and **TR2** (the Transport on one spot: `vehicle_deploy.rs`, `underground.rs`, the client's `combat_effects/burrowing.rs`). The Director merges. The Designer's and the Art Director's sessions commit their own files to master; the Art Director renders previews with the render tool on master, so keep the tool working for draft-2 sources at every step. Builds run one at a time on this machine, so expect `lane.sh` to wait; run Blender through `lane.sh` too. **While iterating, run only the tests you touch**, not the whole suite. `cargo fmt` runs at once, without the lane.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each goal after it. Its message gives the file layout chosen, the client's method, the tests added, and any real asset re-rendered. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **The sim**, any real asset's source (`art/` is the Art Director's), the stage's look values, other channels' meaning, the design.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words: the design-citation tests fail on a copied run of ten words and on design text after a citation.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`). Don't edit anything under `art/`, or under `artifacts/` except `artifacts/director/art/contract.md` in your worktree.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo or Blender run finish), and don't leave runs going when you report.

## Report
At most 10 lines:
- the base;
- the file layout and what the tool writes;
- the client's method, and how elevation is handled;
- the tests added (tool and client); the screenshot's path;
- any real asset re-rendered; the checks.
