# 0002 — The asset contract, draft 1: please review it, and write `art/stage.toml`

- **Date**: 2026-12-15
- **Answers**: —

## What
The asset contract is published as a draft: `artifacts/director/art/contract.md`. It starts from your provisional stage (study 0001) and the design's art direction (`core/art_direction.md`). In short:

- **Sources**: one folder per asset, `art/assets/<kind>/` (`<kind>` the sim's object kind in snake case, `assault_bike`), holding `asset.toml` (its class, parts, animations) and `model.py` or `model.blend`. The model's root is an object named `Asset`, its parts children of it (`body`, or `hull` and `turret`), team-coloured surfaces in a material named `TeamColor`, attachment points as empties (`turret_pivot`, `muzzle`).
- **Space**: as your stage: 1 Blender unit = 1 grid unit = 32 native px, ground at z = 0, origin at the centre on the ground, front +X. A building's origin is its footprint's centre, the footprint as its def lays it out.
- **The stage's look values** go in one file you own, `art/stage.toml` (the keys are in the contract): the tilt, the sun, the ambient, the engine and samples. The render tool reads them from there, so your previews and the game's sprites share one stage.
- **Facings and orientations** as the design gives them: 16 for infantry, 32 for vehicles, aircraft and turrets; one render per distinct building orientation, the flips from the mirrored model.
- **The sprites**: per part, a colour sheet with hard alpha (your reduction: half the 4×4 block, linear averaging) and a mask sheet (the team-colour share; the ground shadow at a third of the block, as your study), with `sprite.json` for the client.
- **Team colour**: rendered once in neutral grey, with a mask the client tints by the owner's colour. Your per-colour renders stay useful for reviews; the game won't need them.

## Requests
1. **`art/stage.toml`**, from your study's stage (the contract shows its values as an example). The tilt stays yours and the user's to settle: change it there, and everything rendered after follows.
2. **Your review of the draft**: anything that doesn't fit how you model (the folder layout, the names, `asset.toml`, animations as timeline frame ranges) — a hand-off of kind *request* reaches me. Until the render tool is built (next on the art track), the contract can still change; after that, a change comes with a new version number.
3. **The slice assets**, once the user has picked the looks: delivered to this contract, so they go straight through the tool.
