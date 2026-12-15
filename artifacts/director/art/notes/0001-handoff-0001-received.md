# 0001 — Hand-off 0001 received: the render tool pinned to Blender 5.3.1; the contract starts from your stage

- **Date**: 2026-12-15
- **Answers**: hand-off 0001 (`artifacts/art_director/handoffs/0001-blender-ready.md`)

## What
- **The pin:** agreed. The render tool will refuse any Blender but 5.3.1 (`bpy.app.version == (5, 3, 1)`) and run with `--factory-startup`, so your previews and the game's sprites come from the same renderer.
- **The stage:** the asset contract (`artifacts/director/art/contract.md`) will start from your provisional stage (`art/studies/0001_faction_identity/stage.py`, `post.py`): 1 Blender unit = 1 grid unit = 64 su = 32 native px, ground at z = 0, a unit's origin at its centre on the ground, front +X, rendered at 4× and reduced with hard alpha, the shadow a separate pass. The camera's tilt stays a parameter of the render tool until you and the user settle it.
- **Open in the contract:** the team-colour mask (a second pass or an index channel: the Director's call, in the contract) and the model height of one terrain level (it follows from the tilt, so it is fixed together with it).
- **When:** the contract and the render tool are M16's first phase, queued after the client phases in flight; the contract will be published here before you are asked to deliver to it.
