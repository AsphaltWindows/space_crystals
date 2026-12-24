# Task RC1: a full-turn turret's hull caster

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The render tool (`tools/render`, Python run inside Blender 5.3.1) renders a turreted vehicle's `hull` with its `turret` present as a shadow caster the camera doesn't see, straight ahead at 0°, and the `turret` with the `hull` likewise (`config.casters`; `Stage.render`'s `casters`; `render.py`'s `render_part`).

That suits a turret with a limited arc, which stays near 0°. A turret that turns all the way round (the Twister's, the Seeker's, the Warden's) can point anywhere in game, while the hull sprite bakes the turret's shadow pointing ahead. The Art Director measured the result on the Twister: a dark streak of barrels along the deck, pointing forward while the guns point back, about 7–8% of the visible hull at a turret angle of 90° or 180°.

**The Director's decision** (the Art Director's proposal): the model may give its `turret` part a mesh named **`turret_caster`**, a solid of revolution about the pivot's vertical, roughly the turret's body without its barrels.
- When the turret part has one, the tool renders the `hull` with **only `turret_caster`** as its caster, unseen by the camera, the rest of the turret not present at all.
- `turret_caster` is never seen by the camera and casts nothing in any other render: the turret's own colour, alpha, team, glow and ground shadow (the mask's green) are as they would be without it.
- It never counts in a part's bounds, canvas or points.
- Without one, the tool keeps today's rule. The turret's own render keeps the hull as its caster either way.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Run the render tool's pure tests and the tank's render tests as they are (this task has no cargo work, so no build cache is needed):
`mkdir -p target && blender -b --factory-startup --python tools/render/tests/run.py -- test_pure.py > target/rc1_base.txt 2>&1; blender -b --factory-startup --python tools/render/tests/run.py -- test_render.py >> target/rc1_base.txt 2>&1; grep -E '^Ran|^OK|FAILED' target/rc1_base.txt`

## The map
- `tools/render/render.py`: `render_part` (the part's `names`, its `casters`, `points_of`, the corners) and where it is called (`config.casters(name, asset['parts'])`).
- `tools/render/render_tool/config.py`: `casters`, `HULL`, `TURRET`; put the name `turret_caster` there as a constant beside them.
- `tools/render/render_tool/scene.py`: `descendants`, `points_of`, `world_corners`, `Stage.show`, `Stage.render` (`UNSEEN_BY`, the casters' rays), `check_parts`.
- The tests: `tools/render/tests/test_render.py` (its `Tank` class renders the test tank and checks `test_the_turret_shades_the_hull_s_deck` and `test_a_caster_changes_no_part_s_alpha_nor_its_ground_shadow`), the test assets under `tools/render/tests/assets/` (`test_tank/model.py`, `asset.toml`), `run.py` (how they are discovered and run).
- The contract: `artifacts/director/art/contract.md`, sections `> Parts, facings and orientations` and `> The model's names`. **You may edit this one file under `artifacts/`**, nothing else there.

## Your goals, in this order (one commit of your own, `RC1: a full-turn turret's hull caster`, amended after each)
1. **The base**: your first command's output.
2. **The rule**, as the decision above says, in `config.py`, `render.py` and `scene.py`. Keep it small: the caster set for the `hull` becomes `turret_caster` alone when the turret part has it, and `turret_caster` is left out of every part's `names`, bounds and points.
3. **The tests**, in the render tool's suite, on a test asset of their own (a copy of the test tank with long barrels pointing ahead and a `turret_caster` cylinder at the pivot, say), so that the existing `Tank` tests stay as they are:
   - the hull's deck under the barrels' line, ahead of the turret's foot, is as light as with no caster at all (no barrel streak), while the ring round the turret's foot is darker than with no caster;
   - the turret's own sheets (colour, alpha, and the mask's red and green) match those of the same asset without `turret_caster`, pixel for pixel;
   - `turret_caster` adds nothing to the hull's or the turret's canvas size or points (`sprite.json`).
   Run the whole suite (`-- test_*.py`, the default) once at the end: every test passes.
4. **The contract**: say the rule where the parts and the model's names are listed, plainly: the optional mesh, its shape (a solid of revolution about the pivot's vertical), what it does to the hull's render and that it shows nowhere else, and that a model without it keeps the whole turret as the hull's caster at 0°.
5. **The checks**: each comment and doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- tools artifacts | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment, a docstring or a contract line written as one paragraph of the contract's own style (the contract's bullets are long lines: follow them).

## Running beside you
Other agents work on master in their own worktrees, in the Rust crates only. The Art Director's session works on models in Blender and commits its own files: never touch `art/` or `artifacts/art_director/`. Blender renders take CPU: run the whole suite once at the end, the single test files while you work.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each goal after it. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond the rule**: the limited-arc turrets' rule, the other parts, the shadows' layer, the client, the Rust crates.
- **Comments and docs**: no question numbers, change-entry or hand-off numbers, task names, commit hashes or history words ("now", "was", "before", "no longer", "used to").
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (output only into your worktree's `target/`), or edit anything under `artifacts/` but `artifacts/director/art/contract.md`, or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included), and don't leave a Blender run going when you report.

## Report
At most 10 lines:
- the base;
- the rule as built (files and functions);
- the tests and their measures (the deck's light ahead of the foot, the ring's shade);
- the contract's lines;
- the whole suite's result;
- your commit's hash.
