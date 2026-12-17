# Task M16-C1: the render tool to the asset contract's draft 2 (64 px, parts of many objects, coverage, glow, the stride clock)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, comments, context and handoff apply (**launch no agents of your own; don't survey**); its cargo rules don't concern you, as this phase has no Rust. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read only the lines each item needs (`grep -n`, then `sed -n 'A,Bp'`, 30 lines at a time), never a whole module; cut long lines in output (`| cut -c1-200`); grep a run's output, never read it whole. **Run every Blender command with run_in_background**, one at a time, waiting for its notification before the next; while one is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master (the contract's draft 2 is in it). Run the render tool's tests as they stand, in the background, to time them: `blender -b --factory-startup --python tools/render/tests/run.py 2>&1 | tail -5` (about 60 s at 32 px).

## The spec
`/home/iv/dev/space_crystals/artifacts/director/art/contract.md`: read it in full (short). Draft 2 against draft 1 (`git log -p -1 -- artifacts/director/art/contract.md` shows the diff): 64 native px per grid unit (1 px = 1 su; height 64 × cot φ px); a part is a mesh or an empty with any number of descendants, all rendered as the part, and points anywhere under it; `[reduce] coverage` in the stage (0.5 unless given); a `TeamColorGlow` material (rendered white and unshaded; the mask's blue channel its share; the mask's alpha 255 where red, green or blue is set); an infantry `move` may set `clock = "stride"` (its frames over one StrideCycle; `sprite.json` gives each animation's clock, `"time"` unless `"stride"`). The note to the Art Director: `artifacts/director/art/notes/0003-contract-draft-2-64-px.md`.

## What is built (read only what each item needs)
- `tools/render/render.py`: `parse_args`, `render_part` (the canvas from each part's bounding-box corners plus its shadow; every row and frame rendered twice, colour then shadow; reduced, cropped, written; the part's `sprite.json` entry: `px_per_gu` about 207), `run(argv)`; the projection about 63.
- `tools/render/render_tool/`: `layout.py` (`PX_PER_GU = 32` at 8; `height_px_per_gu` 78; `project` about 87), `config.py` (`load_stage`, `load_asset` and its refusals, `part_rows`), `reduce.py` (`reduce_cell`: the half-coverage rule, the mask), `scene.py` (the camera's `ortho_scale` about 188; the comment about 126 on the ground's 1/32 GU), `sheet.py`, `exr.py`.
- `tools/render/tests/`: `run.py`, `test_pure.py` (the projection at 32 px about 127 to 129), `test_render.py` (the projection on markers at 32 px about 72 to 149), `stage.toml` (the tests' own stage), `assets/` (the test tank, the hut).
- Docs: `docs/architecture/art-pipeline.md` (`sprite.json`'s schema; 32 px in five places).

## Goals, in this order (commit after each; stop at the end of goal 3)
1. **64 px, one value**: `layout.PX_PER_GU = 64`; every test and comment that wrote 32 for it reads the constant (or 64 where a literal is clearer), the height lift 48 at the tests' tilt; the docs. The tests green.
2. **What a model may hold**: a part's descendants rendered as the part (a test asset of your own: a figure of several primitives under an empty `body`, with a point two levels down); `[reduce] coverage` read from the stage (a test: a thin bar kept at 0.25 that 0.5 drops); `TeamColorGlow` (white and unshaded in the colour sheet, its share in the mask's blue, the alpha rule; a test on a glowing strip); refusals for a `clock` other than `"time"` or `"stride"`, and for `"stride"` on any animation but an infantry's `move`.
3. **The stride clock and the docs**: `clock` in `sprite.json` per animation (`"time"` unless given); `docs/architecture/art-pipeline.md`'s schema and the reduction (the coverage, the blue channel, the clock); the run green; a timing: one facing of `test_tank` at 48 samples and 2 threads, now at 64 px.

## Running beside you
Two cargo builds (M18-R2 and TR, in worktrees of their own) use the CPU: **`--threads 2`** and 8 samples in every test render; never a full 32-facing render at 48 samples. Run no cargo command at all.

## Commit
One commit, amended after each goal, subject `M16-C1: the render tool at the contract's draft 2: 64 px, parts of many objects, coverage, glow, the stride clock`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have (subject marked WIP) and report what is left, as a map for the next agent.

## Don't
- **`art/`** (the Art Director's: read-only, and not needed), **`crates/`** (the client's side is the next phase's), **anything under `artifacts/`**.
- **Installs**: no pip, no packages; Blender's bundled Python and numpy only.
- **Rendered output in the commit**: no PNG, EXR, `.blend` or JSON a test writes.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a render finish), and don't leave renders going when you report.

## Report
At most 8 lines: 64 px (what moved); each of goal 2's items and its test; the clock and the docs; the run (green or not) and its time; the timing; any gap or contradiction in the contract.
