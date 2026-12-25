# Task HB1: a limited-arc turret rendered with its hull as a holdout

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The render tool (`tools/render`, Python run inside Blender 5.3.1) renders a turreted vehicle's `turret` with its `hull` present as a shadow caster the camera doesn't see, straight ahead at 0° (`config.casters`; `Stage.render`'s `casters`; `render.py`'s `render_part`). The client always draws the turret over the hull. That is right for a turret on top of its hull, but the Lancer's emitter sits low between the cockpit frame and the wings, and at some facings the hull should hide part of it. The Art Director measured up to 24 of the emitter's ~70 px drawn where the cockpit frame's tip should hide them (128 set, facings 23–25), and 8–12 px over the wings' inner edges.

**The Director's decision**: `asset.toml` may set **`turret_holdout = true`** (top level, beside `parts`; false unless given). When it is set:
- the `turret` is rendered with the **whole `hull` part present at 0° as a holdout**: the camera sees the hull as a hole, so a turret sub-pixel the hull hides is uncovered in the colour, alpha, team-share and glow-share passes (and so in the reduced sheets and the mask's red and blue), while the hull still shades the turret exactly as it does now;
- the turret's ground shadow (the shadow pass, the mask's green) is as it is today;
- the hull counts in none of the turret's bounds, canvas or points, as today;
- the `hull`'s own render does not change at all.
- The tool refuses `turret_holdout` on an asset whose `parts` lack `hull` or `turret`, naming the asset, as it refuses other bad keys.

The tool can't know a turret's arc, so the flag is the model's to set; a full-turn turret leaves it out.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Run the render tool's pure tests and the tank's render tests as they are (no cargo work in this task, so no build cache):
`mkdir -p target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'blender -b --factory-startup --python tools/render/tests/run.py -- test_pure.py 2>&1; blender -b --factory-startup --python tools/render/tests/run.py -- test_render.py 2>&1' > target/hb1_base.txt; grep -E '^Ran|^OK|FAILED' target/hb1_base.txt`

## The map
- `tools/render/render.py`: `render_part` (the part's `names`, its `casters`, `points_of`, the corners) and where it is called (`config.casters(name, asset['parts'])`).
- `tools/render/render_tool/config.py`: `load_asset` (the keys it accepts and checks), `casters`, `HULL`, `TURRET`, `TURRET_CASTER`.
- `tools/render/render_tool/scene.py`: `Stage.show`, `Stage.render` (`UNSEEN_BY`, how casters are made unseen and restored), `descendants`, `points_of`, `world_corners`. Cycles' holdout is the object's `is_holdout`; find how it behaves with the camera ray and the shadow rays in Blender 5.3 by a test, not by assumption.
- The tests: `tools/render/tests/test_render.py` (the `Tank` class, `render_asset`, `cells`, `part`, `to_screen`), `test_render_caster.py` (a test of the same shape, on an asset of its own, which you can follow), the assets under `tools/render/tests/assets/`, `run.py`.
- The contract: `artifacts/director/art/contract.md`, `> Parts, facings and orientations` (the casters' sentence in the Parts item) and `> asset.toml` (its example block). **You may edit this one file under `artifacts/`**, nothing else there.

## Your goals, in this order (one commit of your own, `HB1: a limited-arc turret rendered with its hull as a holdout`, amended after each)
1. **The base**: your first command's output.
2. **The rule**, as the decision says, in `config.py`, `render.py` and `scene.py`. Keep it small.
3. **The tests**, in the render tool's suite, on a test asset of their own (a turret sitting low behind a raised part of the hull, so that at some facing the hull hides part of it), so that the existing tests stay as they are:
   - with the flag, the turret's pixels where a whole-model render shows the hull in front are uncovered (measure: at most 2 such pixels per cell at the facings you render), and without the flag they are covered;
   - the turret's pixels the hull doesn't hide match those without the flag, colour and mask, within the reduce's rounding;
   - the turret's mask green and the whole `hull` sheet set are identical with and without the flag, and `sprite.json`'s canvases and points too;
   - an asset with the flag and no `turret` part is refused.
   Run the whole suite (`-- test_*.py`, the default) once at the end: every test passes.
4. **The contract**: say the flag where the casters are described, plainly (what it does to the turret's render, that the hull's own render and the turret's ground shadow don't change, that a limited-arc turret the hull partly hides sets it, and that the tool refuses it without `hull` and `turret`), and add it, commented, to the `asset.toml` example.
5. **The checks**: each comment and doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- tools | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or docstring (the contract's bullets are long lines: follow their style).

## Running beside you
Other agents work on master in their own worktrees, in the Rust crates only. The Art Director's session works on models in Blender and commits its own files: never touch `art/` or `artifacts/art_director/`. Blender renders take CPU: run them through `lane.sh` as in your first command, the single test files while you work and the whole suite once at the end.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each goal after it. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond the rule**: the full-turn caster's rule, other parts, the shadows' layer, the client, the Rust crates, any real asset under `art/`.
- **Comments and docs**: no question numbers, change-entry or hand-off numbers, task names, commit hashes or history words ("now", "was", "before", "no longer", "used to").
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (output only into your worktree's `target/`), or edit anything under `artifacts/` but `artifacts/director/art/contract.md`, or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included), and don't leave a Blender run going when you report.

## Report
At most 10 lines:
- the base;
- the rule as built (files and functions), and what you found of `is_holdout` with the shadow rays;
- the tests and their measures (pixels uncovered with and without the flag);
- the contract's lines;
- the whole suite's result;
- your commit's hash.
