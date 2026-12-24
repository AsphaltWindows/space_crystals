# Task TS1: one ground shadow, shadows across parts, muzzle choice, limited-arc turret facings

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The Art Director's reviews of the first turreted vehicles asked for four things, which the asset contract says (`/home/iv/dev/space_crystals/artifacts/director/art/contract.md`, read only these items: `> Parts, facings and orientations`, the Parts item's last three sentences and the Unit facings item; `> The model's names`, the Points item; `> The sprites`, the mask's green):
1. **One ground shadow per unit** (the client).
2. **Shadows across parts** (the render tool).
3. **Muzzle choice** (the client).
4. **Limited-arc turret facings** (the client).

No game sprites are committed yet. Build and test each on the render tool's fixture tank (`tools/render/tests/assets/test_tank`) and the client's fixture sprites (`crates/game/tests/fixtures/sprites/raptor`, a hull and a turret). Render no real asset and commit no sprites.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache from master's, then list the sprite tests' state, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --lib sprites 2>&1 | grep -E '^test .* FAILED|^test result' > target/ts1_base.txt`
The render tool's tests run under the same lock: `flock …/build.lock blender -b --factory-startup --python tools/render/tests/run.py -- test_pure.py` (Blender 5.3.1 is on the path; the full run, with no pattern, takes about four minutes; `docs/architecture/art-pipeline.md` has the tests' map).

## The map
- **The client's sprites**: `crates/game/src/sprites.rs` (module doc), `sprites/draw.rs` (a part and its shadow, each a quad: `SpritePart`, `spawn_parts`, `cells`, `place_sprite_parts`, `part_transform`), `sprites/material.rs` (`SpriteMaterial`, its `shadow`), `sprites/sprite.wesl`, `sprites/format.rs` (`sprite.json`: `points`, `point`, `turret_offset`, `nearest_row`).
- **The shadow's look**: `crates/game/src/tuning/look.rs`, `sprite_shadow_alpha` (0.35); `crates/game/src/coords.rs`, `DrawLayer::Shadows`.
- **Shots**: `crates/game/src/combat_effects.rs` (module doc), `combat_effects/draw.rs` (`MUZZLE_LIFT`, `muzzle`, the tracers' and missiles' starts).
- **Turrets**: `sc_sim::combat::turret_facing`; `TurretAttrs::turn_angle` (`crates/sim/src/defs/units.rs`: the full arc, a limited turret's less than a full turn).
- **The render tool**: `tools/render/render.py`, `tools/render/render_tool/scene.py` (Cycles; the ground a shadow catcher; each part rendered with the others hidden, about line 219), `tools/render/tests/test_pure.py`, `test_render.py` (its Tank tests), `tests/assets/test_tank`.
- **Docs**: `docs/architecture/art-pipeline.md` (the render tool, its tests, In the client).

## The work
1. **One ground shadow per unit** (`contract.md > The sprites`, the mask's green). Each part's shadow is its own quad in `DrawLayer::Shadows`, drawn at `sprite_shadow_alpha`, so where a hull's and a turret's shadows overlap the ground darkens twice (to about 0.58). Make the shadows' layer darken any pixel once, however many shadows cover it.
   - **The union covers the whole layer**, not only one unit's parts (the Director's call: under one sun, two units' shadows that meet don't darken each other either).
   - **The way is yours; take the simplest that holds.** For example, the shadow material writes depth and tests it strictly, every shadow at the layer's one depth, so a pixel takes its first shadow only and every other is refused (a shadow's unset texels discarded, so they write nothing). Or an off-screen mask of every shadow, darkened once.
   - **The shadow's look stays as it is**: a flat translucent dark at `sprite_shadow_alpha`, under the units and where the layer puts it.
   - **Placeholders**: any placeholder shadow in that layer joins the union.
   - **Test** what runs without a GPU: the shadow pipeline's depth or blend set-up as specialized, and the shadows' depth in the layer. Then take one screenshot of the fixture Raptor at facing 16 in the running game: `cargo run -- --sprites crates/game/tests/fixtures/sprites` with a game that has a Raptor turned so (an `--input-script`, a scenario or a replay; `cargo run -- --help` lists them), and `--screenshot <tick>:target/ts1_shadow.png`. In it the ground under the hull's and the turret's shadows shows one even dark: report the pixel values you read across the overlap.
2. **Shadows across parts** (`contract.md > Parts, facings and orientations`, the Parts item): the render tool renders a vehicle's `hull` with its `turret` present as a shadow caster the camera doesn't see.
   - **Posing**: the caster sits on the hull's `turret_pivot`, straight ahead on the hull. The `turret` is rendered with the `hull` present the same way: the turret's facing `j` with the hull at facing `j`.
   - **Which parts**: only those two. A `body` or a `pool` has no casters.
   - **A caster only blocks light.** The camera and the diffuse and glossy rays don't see it, so it neither hides the rendered part nor shows in it.
   - **The ground shadow stays the part's own.** A caster darkens the rendered part's own surfaces only, so its ground shadow (the mask's green, from the shadow catcher) is that part's alone. For example, use Cycles' shadow linking (the caster not linked to the ground), or a second pass for the ground shadow without the caster.
   - **Tests** (`test_render.py`, the Tank):
     - the hull rendered with its turret as caster has a deck darker under the turret than without it, by at least a stated margin over at least a stated count of pixels;
     - its alpha is unchanged, and so is its green;
     - the turret's alpha is unchanged.
   - `test_pure.py` covers any pure helper you add.
3. **Muzzle choice** (`contract.md > The model's names`, the Points item). Wire the muzzle points in.
   - **The point**: a shot from a unit drawn by its sprites leaves from one of the muzzle points of the part that has them (`muzzle`, `muzzle.001`, …), at that part's current row and frame. Its screen offset from that part's anchor is `(dx, dy − h)` native px, as `contract.md > The sprites` says for a muzzle flash.
   - **The pick**: by a hash of the unit's id and the tick the shot is fired, among the muzzles numbered from 0 in name order, each equally likely. It is the same in a replay. The hash is a plain integer mix in one function, for the animation variants to use later.
   - **The fallback**: a unit without muzzle points keeps the fixed lift (`MUZZLE_LIFT`).
   - **Which shots**: every one that starts at its shooter's muzzle (the tracers, the missiles, the lasers).
   - **Tests**:
     - the pick is the same for the same unit and tick;
     - it spreads evenly over `n` muzzles: a count over many ticks, within a margin you state;
     - a shot's start is the chosen point's position on a fixture with two muzzles;
     - a unit without muzzle points starts at the fixed lift.
4. **Limited-arc turret facings** (`contract.md > Parts, facings and orientations`, the Unit facings item). The turret's row comes from `nearest_row(aim, facings)` in `sprites/draw.rs`' `cells`.
   - **A limited turret** (`turn_angle` less than a full turn) draws the hull's row plus its angle to the hull, rounded to a facing: (aim − heading) wrapped, divided by a facing's angle, rounded, added to the hull's row, modulo the facings.
   - **A full-turn turret** keeps `nearest_row(aim, …)`.
   - **Tests**:
     - a hull at a heading that rounds worst (half a facing off), with a limited turret at +15° and at −15° to it: the drawn turret row is within one row of the hull's;
     - a full-turn turret's row is unchanged;
     - the placeholder barrels (`object_render/turret.rs`) are unchanged.

## Your goals, in this order (one commit of your own, `TS1: one ground shadow, shadows across parts, muzzle choice, limited-arc turret facings`, amended after each)
1. **The base**: your first command's list, and `test_pure.py`'s run.
2. **Limited-arc turret facings** (4).
3. **Muzzle choice** (3).
4. **One ground shadow per unit** (1), with its screenshot.
5. **Shadows across parts** (2), then the render tool's full run (no pattern).
6. **The docs**: `docs/architecture/art-pipeline.md` says each rule where it belongs: the casters with the render tool and its tests, and the shadows' union, the muzzle pick and the limited turret's row under In the client.
7. **The checks**, once each at the end:
   - `cargo test --workspace --lib --bins --test game --test tuning --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: nothing fails;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - the render tool's full run passes;
   - every comment line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs tools | grep '^+' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
Other agents work on the sim: MV2 (movement, `crates/sim/src/movement`), NU1 (unit numbers, `crates/sim/src/defs`), and SB1 (the Shadebringer: the sim and the client's `patches_view`). None of them touches `crates/game/src/sprites`, `combat_effects`, `tuning/look.rs` or `tools/render`. The Designer's and the Art Director's sessions commit their own files to master. Other agents' builds hold the build lock for a while.

## Commit
One commit of your own on top of origin/master, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each goal. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The sim**: nothing under `crates/sim` or `crates/ai` changes.
- **Other files**: the contract, anything under `artifacts/` or `art/`, and `art/stage.toml`'s values stay as they are. Render no real asset.
- **Comments**: no question numbers, change-entry numbers, hand-off numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite the contract's or the design's locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`).
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave cargo or Blender runs going when you report.

## Report
At most 12 lines:
- the base;
- each of the four: how it's built, in one or two clauses, and its tests;
- the screenshot's pixel values across the shadows' overlap;
- the checks, and the render tool's full run;
- your commit's hash.
