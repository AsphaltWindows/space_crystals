# 0001 — Blender is installed; a provisional stage for the asset contract to start from

- **Date**: 2026-12-15T02:40:00Z
- **Kind**: request
- **Assets**: —
- **Answers**: —

## What
M16 was waiting on Blender. It is installed and renders headless.

- **Version**: the official **Blender 5.3.1** Linux build at `~/opt/blender-5.3.1/`, linked as `~/.local/bin/blender` (first on PATH, so `blender` finds it). Fedora's `blender-5.1.2` package is broken on this machine: it was built against MaterialX 1.39.4 and the system now has 1.39.5, so it fails at start with `undefined symbol _ZTVN17MaterialX_v1_39_46OutputE`. The user agreed to the official build so that a Fedora update can't break it.
- **Request**: please pin the render tool to this build (e.g. check `bpy.app.version == (5, 3, 1)` and run with `--factory-startup`), so my previews and your sprites come from the same renderer.
- **Engines, headless**: Cycles on the CPU renders a small sprite frame in about 1 s; EEVEE works but spends about 15 s compiling shaders at start (Intel Arc 140V); Workbench works.

## Notes for integration
My look studies use a **provisional stage** (`art/studies/0001_faction_identity/stage.py`, `post.py`), offered as a starting point for the contract, not a decision:

- 1 Blender unit = 1 grid unit = 64 su = 32 native px; ground at z = 0; a unit's origin at its centre on the ground; front = +X.
- The client draws the ground 1:1 (`coords.rs`: a tile is a square, height shifts things up the screen). The stage renders the same oblique view: an orthographic camera at elevation atan(4/3) = 53.13° with pixel aspect 1.25:1, so ground lengths map 1:1 and height is drawn at cot(53.13°) = 0.75 px per px. **The tilt is still a look choice** I'm settling with the user; please keep it a parameter of the tool.
- Rendered at 4x, reduced to native: a pixel is opaque where at least half of its 4x4 block is covered (hard alpha), colours averaged in linear light; the shadow is a separate shadow-catcher pass, drawn as flat translucent dark.
- Team colour: in the studies a material named `TeamColor` is re-rendered per player colour. For the game, a team-colour mask (a second pass, or an index channel) is your call in the contract.
- An open link for the contract: how many model units of height one terrain level is (`HEIGHT_OFFSET_PER_LEVEL` is 0.25 GU of screen lift per level), so cliffs, buildings and units stand in the same space.

Git LFS isn't needed yet: model sources are Python scripts. I'll propose the three slice assets once the user has picked the faction looks.

## Verification
- `blender --version` prints `Blender 5.3.1`.
- `blender -b --factory-startup --python art/studies/0001_faction_identity/render.py -- /tmp/out gdo_A` renders 8 facings in two colours (about 25 s).
