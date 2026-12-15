# Task M16-A2: the render tool: its tests, its docs (finishing M16-A)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, comments, context and handoff apply (**launch no agents of your own; don't survey**); its cargo rules don't concern you, as this phase has no Rust. Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phase read the reference and wrote the tool: don't re-read the Art Director's study.** Read only the lines each item needs (`grep -n`, then `sed -n 'A,Bp'`, 30 lines at a time), never a whole module; cut long lines in output (`| cut -c1-200`); grep a run's output, never read it whole. **Run every Blender command with run_in_background**, one at a time, waiting for its notification before the next; while one is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit: `git cherry-pick d900b64c8`.

## The spec
`/home/iv/dev/space_crystals/artifacts/director/art/contract.md`: read it in full (short). Since the earlier phase, it answers the gaps that phase found: the part named `turret` is the turret; `fps` 8 and `loop` true unless given; the mask's alpha 255 where red or green is set, else 0; the anchor may lie outside the cell; CYCLES the only engine. The tool already does all five: keep it so.

## The map (from the earlier phase; all under `tools/render/`)
- `render.py`: `parse_args`, `render_part` (the canvas from each part's bounding-box corners plus its shadow; every row and frame rendered twice, colour then shadow; reduced, cropped, written; the part's `sprite.json` entry), `run(argv)` (checks Blender 5.3.1, the stage and the asset; returns the json dict), `main` (exits 1 on any error, Blender itself exiting 0).
- `render_tool/`: `config.py` (`load_stage`, `load_asset` with the refusals, `part_rows`), `layout.py` (the facings, `ORIENTATIONS`, `orientation_rows`, `orientation_matrix`, `project`), `reduce.py` (`reduce_cell`, `used_box`, `even_box`), `sheet.py` (its PNG writer and reader, `pack`, `write_json`), `exr.py` (Blender's multipart EXR: `ViewLayer.Combined.RGBA`, `ViewLayer.sc_team.X`), `scene.py` (`Stage`: the camera with pixel aspect 1/sin φ, `set_canvas`, an `_sc_rig` empty parenting `Asset` and carrying each row's transform, the shadow pass with the world off and the part hidden from the camera; `prepare_materials`: the team AOV in every material, `TeamColor` grey 0.5).
- `tests/`: `test_pure.py` (the reduction, the facings, the orientation classes, the projection maths, the PNG, the config refusals; **never run yet**), `stage.toml`, the `test_tank` and `test_hut` assets.
- What one manual run showed (`test_tank`, 4 facings, 8 samples, 2 threads: 20 s, exit 0): the stripe on the hull's rear turning with its facing, the bob in `move`, the shadow falling north-east; the pivot `[0, 3.2, 12]` at facing 1 (`[.., 13.44]` in the bob frame), the muzzle `[0, 24, 14.4]` at facing 1.

## Goal, in this order (amend the commit after each)
1. **`tests/run.py`**: `tools/render` on `sys.path`, every `tests/test_*.py` discovered and run (unittest), a non-zero exit on any failure or error. Run it: `blender -b --factory-startup --python tools/render/tests/run.py`. Fix what `test_pure.py` finds (the tool or the test, whichever is wrong; a test changed to pass must still show its point).
2. **The version check in its own function**, tested (a fake version refused, 5.3.1 taken).
3. **`tests/test_render.py`**, every render at 8 samples and `--threads 2`, writing under `tests/.out/` (ignored):
   - **the projection**, on a real render of small markers: the origin on the anchor; 1 GU east 32 px right, 1 GU north 32 px up, 1 GU up 32 × cot φ px up, within a pixel;
   - **`test_tank` end to end** at 4 facings: the files; the sheet sizes `sprite.json` gives; the pivot's and the muzzle's `(dx, dy)` turning with the hull's and the turret's facing (`r · (cos θ, sin θ)` on screen, +y down); the team share only within the stripe's projected box; the shadow on the side away from the sun;
   - **`test_hut`**: 4 rows, the eight orientations mapped as their side letters say;
   - **the `.blend` path**: `test_tank` saved to a temporary `.blend` (`bpy.ops.wm.save_as_mainfile(copy=True)`) and rendered from there, giving the same sheets;
   - **the refusals** through `run()` (no `Asset`, a missing part, an unknown class, a building without a symmetry, no `idle`, a contract version 2, a missing stage), and one Blender subprocess run of a refused asset, checking its non-zero exit.
4. **Docs**: `docs/architecture/art-pipeline.md` (new): running the tool and its options, the outputs, `sprite.json`'s exact schema (every key, its unit, its meaning), the rendering steps, the tests. Cite the contract's sections by path (`artifacts/director/art/contract.md > Space`) and the design by location; never quote either. Link it where the other architecture docs are indexed (`grep -rln 'client-architecture-visuals.md' docs/architecture ARCHITECTURE.md | head -3`).
5. **A timing**: one facing of `test_tank` at 48 samples and 2 threads, for your report.
6. **The subject** without ` (WIP)`: `M16-A: the render tool: a model to sprite sheets, to the asset contract`.

## Running beside you
Two cargo builds (M17-U1 in `crates/sim` and `crates/ai`; MQ12a in `crates/sim/tests`) use the CPU: **`--threads 2`** and 8 samples in every test render; never a full 32-facing render at 48 samples.

## Commit
The cherry-picked commit is yours: amend it. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, ` (WIP)` kept in the subject, and report what is left.

## Don't
- **`art/`** (read-only, and not needed), **`crates/`**, **anything under `artifacts/`**.
- **Installs**: no pip, no packages; Blender's bundled Python and numpy only.
- **Rendered output in the commit**: no PNG, EXR, `.blend` or JSON a test writes.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a render finish), and don't leave renders going when you report.

## Report
At most 6 lines: the runner and `test_pure.py` (any fix, and why); the render tests (each group, green or not); the docs; the timing; any gap or contradiction in the contract.
