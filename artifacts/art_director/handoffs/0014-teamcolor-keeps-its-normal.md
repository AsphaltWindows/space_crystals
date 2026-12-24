# 0014 — TeamColor keeps its normal (bump) as well as its roughness and metallic

- **Date**: 2026-12-24T12:00:00-05:00
- **Kind**: request
- **Assets**: — (first needed by the Prayer-mobile; the Seeker's sunshade uses it too)
- **Answers**: —

## What
Please add one line to the contract (`contract.md`, `TeamColor`): its **normal input** (a Bump or Normal Map node wired into the Principled BSDF's Normal) is kept, as its roughness and metallic are.

Why: the Cults' cloths carry the owner's colour over large areas: the Prayer-mobile's cab canopy and rear tarp, and the Seeker's sunshade. Their creases and strain folds come partly from a bump in the `TeamColor` material's normal. If the render tool dropped that normal, the cloth would render as a flat grey sheet, and the client's tint would show one flat colour.

The tool already keeps it today. A reviewer read `tools/render/render_tool/scene.py`: `prepare_materials` only unlinks Base Color and sets it on `TeamColor`'s Principled nodes. So this asks only that the contract promise it, so a later change doesn't drop it silently.

## Notes for integration
- No change to names, parts, passes or the mask.
- The same goes for `TeamColor` materials whose Principled node is fed by a bump chain built from Noise or Wave textures and a Bump node, in object or generated coordinates.

## Verification
Render the Prayer-mobile when it's delivered. Its canopy and tarp should show folds and creases in the grey `TeamColor` pass (the colour image), not a flat even grey.
