# Task M16-A: the render tool: a model to the game's sprite sheets, to the asset contract

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, comments, context and handoff apply (**launch no agents of your own; don't survey**); its cargo rules don't concern you, as this phase has no Rust. Don't read `ARCHITECTURE.md`, the plans or other briefs. Cut long lines in output (`| cut -c1-200`); grep a run's output, never read it whole. **Run every Blender command with run_in_background**, one at a time, waiting for its notification before the next; while one is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Read first
1. **The spec**: `/home/iv/dev/space_crystals/artifacts/director/art/contract.md`, in full. Where this brief and the contract differ, the contract wins; a gap or a contradiction in it goes in your report.
2. **The design behind it**: `/home/iv/dev/space_crystals/artifacts/designer/design/core/art_direction.md` (32 lines).
3. **The reference** (read-only; reimplement what you need, never import from it): the Art Director's study stage, `art/studies/0001_faction_identity/stage.py` (the camera with its pixel aspect, the sun, the world, the shadow catcher), `render.py` (its passes), `post.py` (its reduction).
4. **The sim's conventions**: `crates/sim/src/symmetry.rs` (`Orientation`, `Orientation::ALL` and its order, `of_building`), `crates/sim/src/defs/structures.rs` (`SymmetryType`, `letters`: the sides top, right, bottom, left in the default orientation).

Blender 5.3.1 is `blender` on the PATH. Its bundled Python has numpy: check with one short run before relying on it.

## What to build, in `tools/render/` (new)
1. **`render.py`**, the entry point: `blender -b --factory-startup --python tools/render/render.py -- <asset dir> <out dir> [--stage <toml>] [--facings N] [--samples N] [--threads N]`. The default stage is `art/stage.toml` at the repo root, found from the script's own path (the Art Director will write it; until then, pass the test stage). It refuses, with a message naming what is wrong and a non-zero exit: a Blender other than 5.3.1 (`bpy.app.version`), a contract version other than 1, a missing stage, and an asset breaking the contract (no `Asset`, a listed part missing, an unknown class, a building without a symmetry, an animation without `idle`). `--facings` and `--samples` exist for tests and previews; `sprite.json` records what was used.
2. **Modules** as you see fit; keep pure functions apart from Blender so they test without rendering: the reduction (numpy), the facings and the building orientation classes (plain Python), the packing and `sprite.json`.
3. **The model**: `model.py` run in the empty scene with the asset's folder and `art/` on `sys.path`; or the object `Asset` with its children appended from `model.blend`.
4. **The passes** (the contract's "The sprites"): the colour, with `TeamColor`'s base colour set to a neutral linear grey with headroom (0.5 unless you find better; record it in `sprite.json` as `team_grey`); the team share (a shader AOV the tool adds to every material, 1 in `TeamColor` and 0 elsewhere, or another exact way); the ground shadow (a shadow catcher, as the study). Film transparent, rendered at 4×.
5. **The reduction**: as the contract: hard alpha at half the 4×4 block, the colour averaged over the covered sub-pixels in linear light, the team share among the covered ones, the shadow at a third of the block only where the object doesn't cover.
6. **Each part alone**, the others hidden, at its true height, its ground origin at the world origin (the contract's "Parts"): a turret moved so the ground point under the hull's `turret_pivot` is the origin, turned about the vertical there. Unit facings turned by −θ; building orientations as the transform of the representative orientation in Blender's axes (the sim's +y is south: Blender's y is its negation), a flip by a negative scale.
7. **The layout and `sprite.json`**: as the contract; per part the cell is the smallest fitting every row and frame (even sizes), its anchor at a pixel corner, the same in every cell; points `[dx, dy, h]` per row and frame computed from the empties' world positions by the stage's mapping (not by searching pixels). Document the exact schema.
8. **Two test assets**, in `tools/render/tests/assets/`: `test_tank` (class vehicle; a box hull, a turret with a barrel, a `TeamColor` stripe, `turret_pivot`, `muzzle`, `idle` and a 2-frame `move` with the hull bobbing) and `test_hut` (class building, symmetry `AAAB`, a door on the odd side); a test stage `tools/render/tests/stage.toml` with the contract's example values.

## Tests (unittest, inside Blender)
`blender -b --factory-startup --python tools/render/tests/run.py` runs them all and exits non-zero on a failure:
- **the reduction** on synthetic arrays: a block half covered is opaque, 7/16 covered is transparent; linear averaging (sRGB 0 and 255 sub-pixels don't give 128); the team share; the shadow's threshold and its exclusion under the object;
- **the facings**: facing `i` of `N` is heading `i × 360° / N`; facing 8 of 32 (90°, south on screen) turns the front +X to −Y;
- **the orientation classes**: for each symmetry type the design's count of renders (AAAA 1, ABAB 2, AABB 4, AAAB 4, ABAC 4, AABC 8, ABCD 8); each of the eight orientations mapped to a row whose representative puts the same letters on the same sides;
- **the projection**, on a real render of small markers: the origin lands on the anchor; 1 GU east is 32 px right, 1 GU north 32 px up, 1 GU up 32 × cot φ px up, within a pixel;
- **end to end**: `test_tank` at 4 facings, 8 samples, 2 threads: the files, the sheet sizes `sprite.json` gives, the pivot's `(dx, dy)` turning with the hull's facing and the muzzle's with the turret's, the team share only on the stripe, the shadow on the side away from the sun; `test_hut`: 4 rows, the eight orientations mapped; the `.blend` path (save `test_tank` to a temporary `.blend` and render it from there).

## Docs
`docs/architecture/art-pipeline.md` (new): running the tool and its options, the outputs, `sprite.json`'s schema, the rendering steps. Cite the contract's sections by path (`artifacts/director/art/contract.md > Space`) and the design by location; never quote either. Link it where the other architecture docs are indexed (`grep -rn 'client-architecture-visuals.md' docs/architecture/*.md ARCHITECTURE.md | head -3`).

## Running beside you
Two cargo builds (M12-C2b in `crates/game`, M17-U1 in `crates/sim` and `crates/ai`) use the CPU: **render with `--threads 2`** and 8 samples in every test. At the end, time one facing of `test_tank` at 48 samples with 2 threads, for your report; never a full 32-facing render at full samples.

## Commit
One commit, `M16-A: the render tool: a model to sprite sheets, to the asset contract`, amended as you go (commit after the first passing test). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **`art/`** (the Art Director's: read only), **`crates/`** (no Rust in this phase), **anything under `artifacts/`**.
- **Installs**: no pip, no packages; Blender's bundled Python and numpy only.
- **Rendered output in the commit**: tests write to a temporary folder; commit no PNG or JSON they produce.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a render finish), and don't leave renders going when you report.

## Report
At most 8 lines: the tool (its modules, how a part, a facing and an orientation are rendered, the team share's method); the tests (each group, green or not); the timing; the docs; any gap or contradiction in the contract.
