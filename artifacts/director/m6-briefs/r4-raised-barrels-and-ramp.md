# Task R4: raised barrels over what they pass, the ground ramp under, a click on a raised barrel

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
Two drawing-order exceptions to the Drawn Size rule (`core/art_direction.md > Drawn Size`), plus a click rule. All three are in the render tool, the asset contract and the client; there is no sim change.
- **Raised barrels** (the `Raised barrels are exempt` bullet and its `Overlaps` sub-bullet): a barrel raised above about 30° may reach far beyond the Silhouette. Examples are the Twister's anti-air barrels and the deployed Artillery Rig's gun, which is about 88 su past it sideways. Such a barrel is **drawn over the ground units and buildings it passes above**, though the plain ground-y order would put a unit standing south of the vehicle in front of it.
  - Barrels never collide and never block. Two raised barrels may cross, but the same one must stay in front every frame, while the camera pans and while the turrets turn. Ties between equal sort keys must break stably (by entity id, for example).
  - Shots and muzzle flashes leave from the muzzle, wherever it is drawn. Range and flight are still measured from the Silhouette.
- **Clicks on a raised barrel** (the `Clicks` sub-bullet; `systems/controls/selection.md > What a click picks`): a click on the part of a raised barrel **outside** its vehicle's Silhouette picks that vehicle, **only where no unit's or building's Silhouette is under the cursor**. Left-click selects it; right-click on an enemy's barrel attacks it. Box selection stays by Silhouettes only. The design lets the Director choose C (this) if it's cheap or A (as built: Silhouettes only). **Build C**, for example as a hit test against the raised part's pixels, tried only after the Silhouette test finds nothing. If C proves costly, stop and say why before building more.
- **The Subterranean Transport's lowered rear ramp** (the bullet after the raised barrels; `factions/syndicate/units/subterranean_transport.md > Look`): while it loads or unloads, the ramp lies on the ground about 23 su behind the Silhouette. It is drawn **under** the units walking over it and collides with nothing. In the Art Director's round 2 test the render tool's canvas cut the lowered ramp by about 15 px at facings 0 and 24. Find out why and make the canvas fit it.

No real model of these exists yet: the Rig, the Twister and the Transport are concept art only (`art/approved/<name>/concept`). Build and test everything on fixture assets of your own, as the Terrain material was built on `tools/render/tests/assets/test_mound`.

The Director's decisions:
- **The Art Director declares the layer in `asset.toml`.** A part's drawing layer is `raised` (drawn over the ground units and buildings it passes above) or `ground` (drawn on the ground, under the ground units on it). When nothing is declared, the part keeps the plain ground-y order.
  - The Rig's gun is raised only while deployed: stowed, it is level and keeps the plain order. So the declaration must be able to name the animations in which the part is raised.
  - The exact keys are yours. The render tool checks them, writes them to `sprite.json`, and refuses an unknown layer or animation name. A part with no declaration renders byte-identical.
- **The client's method is yours**, for example a band of its own for the raised parts above the ground units, and one for the ground parts under them, each sorted by ground y inside its band.
  - The tie-break must be stable and must survive `f32` precision on a large map. `coords.rs` has `DrawLayer`, `Z_BAND`, `Z_PER_SU` and `depth_offset`.
  - A plain part's z must stay exactly what it is today.
- **The contract becomes draft 4.** Document the layer declaration under The model's names (or wherever it fits best) and what the tool writes under The sprites. Bump the draft in the Version line, noting that draft 4 changes no source made for draft 3. The Director announces it to the Art Director once it's merged.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the client's sprite and pick tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af82bb1defa08873c/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run -p space_crystals --no-fail-fast --show-progress none -E 'test(/sprites|selection|pick/)' > target/r4_base.txt 2>&1`

## The map
- **The contract**: `artifacts/director/art/contract.md` (draft 3). Its sections are The model's names (~57; `Terrain` ~61; the points, `turret_caster`, Animations after it) and The sprites (~88). It is the Director's file, and the one file under `artifacts/` this task may change.
- **The render tool**: `tools/render/render.py`. The canvas is predicted from every row's and frame's world corners, ~95–116; the edge check is ~144. The package is `tools/render/render_tool/` (`config.py` reads `asset.toml`; `scene.py` has `world_corners`; `layout.py`, `sheet.py`). The tests are `tools/render/tests/` (`run.py`; fixtures under `tests/assets/`, such as `test_tank` with a turret and `test_mound`; `test_render_terrain.py` is the latest example). Run them inside Blender: `blender -b --factory-startup --python tools/render/tests/run.py -- test_x.py` (Blender 5.3.1 is on PATH). Run Blender through `lane.sh` too. Test output's last lines are unittest's `Ran N tests` and `OK`/`FAILED`: grep for them, since a bare `tail` only catches Blender's exit banner.
- **The client**:
  - Depth: `crates/game/src/coords.rs` (`DrawLayer`, `depth_offset`).
  - Sprite parts: `crates/game/src/sprites/draw.rs` (`SpriteDraw::spawn_parts`, `place_sprite_parts`, the turret's z above its hull), `sprites/format.rs` (`sprite.json`), `sprites.rs` (loading, `parse_file`).
  - Objects: `crates/game/src/object_render/` (`units.rs`, `turret.rs`, `systems.rs`).
  - Picking: `crates/game/src/selection/pick.rs` (`pick`, each object's box as drawn; `Selectables::target_at` for right-click targets).
  - Muzzle flashes and shots: `crates/game/src/combat_effects/`.
- **The sprites folder**: `crates/game/assets/sprites/<kind>/`. Don't re-render any real asset unless the layout change requires it; if it does, re-render it and say which.

## Your goals, in this order (one commit of your own, `R4: raised barrels over what they pass, the ground ramp under, a click on a raised barrel`, amended after each)
1. **The base**: your first command's output.
2. **The canvas**: reproduce the cut ramp on a fixture. Use a box hull with a ramp part hinged at its rear, lowered over an animation, as a Blender modeller would animate it (object rotation, and also an armature or a shape key if `world_corners` misses those). Fix the canvas prediction so every facing fits. Tool test: the fixture's every cell at every facing holds the whole ramp, with no pixel on the canvas edge. If the tool already fits the fixture, keep the test, say what the Art Director's cut could have come from, and fix that if you find it.
3. **The tool's layer declaration**, on fixtures:
   - a tank whose turret holds a long barrel raised over 30°, declared `raised`;
   - the ramp part declared `ground`;
   - a raised declaration limited to some animations.

   Tool tests:
   - the declarations reach `sprite.json`;
   - an unknown layer or animation name is refused;
   - `test_hut` and `test_tank` render byte-identical to master.
4. **The contract**: draft 4, as described above.
5. **The client**: the layers drawn. Client tests on the fixture sheets (copy them into `crates/game/tests/fixtures/`, as R5 did under `fixtures/terrain/`):
   - (a) a raised barrel's z is over a ground unit standing south of the vehicle, under the barrel;
   - (b) a ground part's z is under a unit standing on it, and over the terrain and shadows;
   - (c) two crossing raised barrels at an equal ground y keep the same order over many frames, with the camera moved and the turrets turned;
   - (d) a plain part's z is unchanged;
   - (e) a part raised only in some animations is plain in the others.

   If shots or muzzle flashes don't leave from the drawn muzzle, report that rather than editing `combat_effects/projectiles.rs` (see Running beside you).
6. **The click (C)**: client tests:
   - a left-click on a raised barrel's far end over empty ground selects its vehicle;
   - the same spot with the player's own unit standing under the barrel selects that unit;
   - a right-click on an enemy's raised barrel over empty ground orders an attack on it;
   - box selection over a barrel alone selects nothing;
   - a click on a plain turret's pixels outside the Silhouette selects nothing, as today.
7. **A screenshot**: the fixture tank's raised barrel over a ground unit south of it, and the ramp under a unit standing on it, in the running client. Save it under your worktree's `target/` and name it in your report. R5 loaded its fixture as a stand-in unit with `--sprites <dir>` and spawned it with `--commands`; reuse that. If the client can't do this without a code path the game doesn't need, say so and give the client tests instead.
8. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - every render tool test file, through `run.py`: all pass;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters. Measure it: `git diff -U0 HEAD~1 -- crates docs tools | grep '^+' | grep -v '^+++' | awk 'length > 121'` must print no comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: **HH1** (the Hand of Heaven's pass: its def, `blight.rs`, the approach tests, many sim tests, and the client's missile arc in `combat_effects/projectiles.rs`). The Director merges. The Designer's and the Art Director's sessions commit their own files to master. The Art Director renders previews with the render tool on master, so keep the tool working for draft-3 sources at every step. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch**, not the whole suite. `cargo fmt` runs at once, without the lane.

## Commit
Keep one commit of your own and amend it as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each later goal. The message gives the canvas fix, the declaration's keys, the client's method and tie-break, how the click test works, the tests added, and any real asset re-rendered. If the Director asks you to stop, amend what you have, start the subject with `WIP `, and report what is left.

## Don't
- **Out of scope**: the sim, any real asset's source (`art/` is the Art Director's), the stage's look values, other channels' meaning, the design, `combat_effects/projectiles.rs`.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words: the design-citation tests fail on a copied run of ten words and on design text after a citation.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`. Don't edit anything under `art/`. Under `artifacts/`, edit only `artifacts/director/art/contract.md` in your worktree.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo or Blender run finish), and don't leave runs going when you report.

## Report
At most 10 lines:
- the base;
- the canvas: what cut the ramp, and the fix;
- the declaration's keys and what the tool writes;
- the client's method and tie-break;
- the click;
- the tests added (tool and client) and the screenshot's path;
- any real asset re-rendered, and the checks.
