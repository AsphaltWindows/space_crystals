# Task M16-C1b: the render tool to the asset contract's draft 2 (cont.): coverage, glow and the stride clock tested, the docs

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, comments, context and handoff apply (**launch no agents of your own; don't survey**); its cargo rules don't concern you, as this phase has no Rust. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read only the lines each item needs (`grep -n`, then `sed -n 'A,Bp'`, 30 lines at a time), never a whole module; cut long lines in output (`| cut -c1-200`); grep a run's output, never read it whole. **Run every Blender command with run_in_background**, one at a time, waiting for its notification before the next; while one is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phase's commit: `git cherry-pick 63e4bca27`.

## The spec
`/home/iv/dev/space_crystals/artifacts/director/art/contract.md`: read it in full (short). Draft 2 against draft 1 (`git log -p -1 -- artifacts/director/art/contract.md` shows the diff): 64 native px per grid unit (1 px = 1 su; height 64 × cot φ px); a part is a mesh or an empty with any number of descendants, all rendered as the part, and points anywhere under it; `[reduce] coverage` in the stage (0.5 unless given); a `TeamColorGlow` material (rendered white and unshaded; the mask's blue channel its share; the mask's alpha 255 where red, green or blue is set); an infantry `move` may set `clock = "stride"` (its frames over one StrideCycle; `sprite.json` gives each animation's clock, `"time"` unless `"stride"`). The note to the Art Director: `artifacts/director/art/notes/0003-contract-draft-2-64-px.md`. Since the last phase, the contract also says: a stride's animation always loops (the tool refuses `loop = false` with `clock = "stride"`), and the client, not the tool, checks its frame count against the unit's StridePattern.

## What is built (read only what each item needs)
- `tools/render/render.py`: `parse_args`, `render_part` (the canvas from each part's bounding-box corners plus its shadow; every row and frame rendered twice, colour then shadow; reduced, cropped, written; the part's `sprite.json` entry: `px_per_gu` about 207), `run(argv)`; the projection about 63.
- `tools/render/render_tool/`: `layout.py` (`PX_PER_GU = 32` at 8; `height_px_per_gu` 78; `project` about 87), `config.py` (`load_stage`, `load_asset` and its refusals, `part_rows`), `reduce.py` (`reduce_cell`: the half-coverage rule, the mask), `scene.py` (the camera's `ortho_scale` about 188; the comment about 126 on the ground's 1/32 GU), `sheet.py`, `exr.py`.
- `tools/render/tests/`: `run.py`, `test_pure.py` (the projection at 32 px about 127 to 129), `test_render.py` (the projection on markers at 32 px about 72 to 149), `stage.toml` (the tests' own stage), `assets/` (the test tank, the hut).
- Docs: `docs/architecture/art-pipeline.md` (`sprite.json`'s schema; 32 px in five places).

## What is done (commit `63e4bca27`, WIP)
- **Goal 1, 64 px: done and green**: `layout.PX_PER_GU = 64` (`render_tool/layout.py` 8); the projection tests at 64 px and the 48 px lift (`test_pure.py` 127 to 129; `test_render.py` `to_screen` 72, 101 to 108, 147 to 149, the marker window 16 px); `scene.py` 126 and the docs (`art-pipeline.md` 73 and 74, 143 and 144). The hut's door test (`Hut.test_each_row_shows_the_door_on_its_side`, about 238) leaves out mask-red pixels: at 64 px the TeamColor band's rim in the wall's shadow is as dark as the door. The full run: 42 tests, 166 s (47 at 32 px).
- **Goal 2, written, not run, no tests yet**: `[reduce] coverage` read by `config.load_stage` into `stage['reduce']` (about 69 to 75; refused outside (0, 1]), passed from `render.py` 123 to `reduce.reduce_cell(rgb, alpha, team, glow, shadow, coverage=OPAQUE)` (34); `TeamColorGlow`: the `sc_glow` AOV (`scene.py` 22, the Stage's AOV loop about 139), `prepare_materials` (234) calling `glow_surface` (260: white emission for camera rays, black otherwise, emission sampling NONE); `Stage.render` returns 4 values; the mask's blue the glow share, its alpha where red, green or blue is set; `config.load_asset` (about 119) refuses a `clock` other than `"time"` or `"stride"`, and `"stride"` on anything but an infantry's `move`, and stores each animation's `clock`.
- **The run is broken as committed**: `test_pure.py` 28, the `cell` helper, calls `reduce_cell` with the old four arguments: pass `glow` (zeros) before `shadow`, and `coverage`.

## Goals, in this order (amend the commit after each; stop at the end of goal 2)
1. **Goal 2's tests** (coded from the map: don't trace first; trace only what then fails): the `cell` helper mended; a pure test of `reduce_cell` (a bar covering 4/16 of a block kept at 0.25, dropped at 0.5); `load_stage`'s coverage cases (`test_stage`, about 180: given, absent 0.5, 0 and 1.5 refused); the clock's refusals (`test_asset_refusals`, about 160: an unknown clock, `"stride"` on a vehicle and on an infantry's `idle`, and `loop = false` with `"stride"`, which the tool now refuses too); a `test_figure` asset (an infantry, an empty `body` with boxes of distinct colours, the head under the torso, a `muzzle` under the gun, two levels down; its `move` on the stride clock): each box's colour where it projects, the muzzle's `[dx, dy, h]`; a `test_glow` asset (a strip over a lit top and the south face): every pixel of mask blue 255 exactly white in the colour sheet with mask red 0, the alpha 255 exactly where red, green or blue is set. The run green.
2. **The clock in `sprite.json` and the docs**: `'clock': a['clock']` in each animation's entry (`render.py` about 152; `"time"` unless given), `Tank.test_the_sheet_sizes`' expected list with it; `docs/architecture/art-pipeline.md`: the schema (the stage's `reduce`, each animation's `clock`), the mask's blue and the alpha rule (about 51), the coverage (about 121), the new tests (about 138), the timing (about 42 and 43); a full green run, and one facing of `test_tank` at 48 samples and 2 threads, timed; the subject without WIP.

## Running beside you
Two cargo builds (M18-R2 and TR, in worktrees of their own) use the CPU: **`--threads 2`** and 8 samples in every test render; never a full 32-facing render at 48 samples. Run no cargo command at all.

## Commit
The cherry-picked commit is yours: amend it after each goal; once both goals are done, its subject is `M16-C1: the render tool at the contract's draft 2: 64 px, parts of many objects, coverage, glow, the stride clock` (WIP dropped). Its message ends with:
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
At most 8 lines: each of goal 1's tests (green or not); the clock in `sprite.json`; the docs; the run (green or not) and its time; the timing; any gap or contradiction in the contract.
