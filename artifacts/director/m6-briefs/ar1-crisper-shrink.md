# Task AR1: the crisper shrink in the render tool

You work alone in your own git worktree; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Launch no agents of your own. Read only what each edit needs (`grep -n`, then `sed -n 'A,Bp'`), never a whole large file. Write files only inside your worktree; redirect any output into your worktree's `target/` or `/tmp`-free paths inside it. No cargo builds are needed: this task is Python.

**Hand back only when every goal is done.**

## Your first command
Run the render tool's pure tests as they are: `python3 -m pytest -q tools/render/tests/test_pure.py 2>&1 | tail -5`

## The request
The Art Director's hand-off `artifacts/art_director/handoffs/0004-crisper-shrink.md` (read it whole: it is short and has the reference implementation). The user approved its look ("G3"). One step in the reduction, after the block mean and before the conversion to 8 bits, on the opaque pixels of each cell: a luma sharpen normalised over the opaque pixels (Gaussian, sigma in native px), brightening kept whole and darkening halved, the colour scaled by the luma's ratio (hue kept), then a soft floor so nothing is near-black. The coverage, the masks, the shadow and the crop are unchanged.

## The map
- `tools/render/render_tool/reduce.py`: `reduce_cell` (the step goes after `rgb = blocks(rgb_premul, ss) / denom[..., None]`).
- `tools/render/render_tool/config.py`: `load_stage` (the stage's `[reduce]` table; `coverage` is read there already).
- The settings, in `art/stage.toml` under `[reduce]` (read it, never edit it: it is the Art Director's): `sharpen_sigma`, `sharpen_amount`, `sharpen_dark`, `floor_knee`, `floor_lift`.
- Tests: `tools/render/tests/test_pure.py` (pytest; `test_render.py` runs Blender and is slow: run it once at the end if Blender runs headless, else say so).
- Docs: `docs/architecture/art-pipeline.md`, the reduction's description.

## Goals, in this order (one commit, `AR1: the crisper shrink in the render tool`, amended as you go)
1. **The step**, read from the stage's `[reduce]` keys; with any of them absent, the step is skipped and every output is as before (other stages and the existing tests unchanged). The five values on the stage config object, named as the stage names them.
2. **Tests** in `test_pure.py`: the step skipped without the keys (a cell reduced byte for byte as before); with the keys, a synthetic cell reduced byte for byte as the hand-off's reference implementation reduces it (copy the reference function into the test as its oracle, citing the hand-off by path); the transparent pixels untouched; no opaque channel below the floor's lift; a flat-coloured cell keeps its colour (the sharpen adds nothing where the luma is flat), but for the floor.
3. **Docs**: the step in `docs/architecture/art-pipeline.md` (its keys, its order, skipped when absent).
4. **Checks**: `python3 -m pytest -q tools/render/tests/` green (say whether `test_render.py` ran); comment and doc lines at most 120 characters.

## Commit
One commit, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Don't
- **`art/`** and anything under `artifacts/`: never edit them (read the hand-off and the stage only).
- **The look**: the step's values are the stage's; never tune them.
- **Comments**: no change-entry or hand-off numbers in code comments but the oracle's citation in the test; no history words ("now", "was", "no longer"); cite paths, never quote.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; no interactive git; amend only your own commit.

## Report
At most 8 lines: the step and where it reads its values; the tests; the docs; the checks (whether Blender ran); your commit's hash.
