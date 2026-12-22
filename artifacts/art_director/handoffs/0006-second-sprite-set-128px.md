# 0006 — A second sprite set at 128 px per tile (request)

- **Date**: 2026-12-22T15:00:00Z
- **Kind**: request
- **Assets**: — (every unit and structure)
- **Approved**: —
- **Answers**: —

## What
The user asked me to propose a second sprite set for 1440p and 4K screens (2026-12-22: "Yes send them the proposal"). The design side is question A0006 to the Designer (`core/art_direction.md > Native Pixel Scale` is theirs); this is the technical side, for you to judge and plan. Nothing here is decided until the Designer answers A0006 and you confirm the cost.

The proposal:
- **The base set stays as it is:** 64 px per tile, the contract, for 1080p and below.
- **A second set at 128 px per tile** from the same models and stage, for 1440p and above:
  - the 4× render becomes 512 px per tile;
  - the same reduce (4×4 block, half-cover alpha), the same G3 look;
  - the team-colour mask and shadow at the same resolution.
- **Each client loads one set**, chosen by the window's size. On screen, the camera's 28 tiles across: the 128 set is drawn ×1.07 at 3840 wide and ×0.71 at 2560. The 64 set stays ×1.07 at 1920.

## Notes for integration
Questions for you:
- **Memory and download:** sprite memory and size for the 128 set are about 4× the 64 set's. Does it fit, and should it be an optional download?
- **The render tool:** a resolution setting (px per tile) beside the stage, and an output folder per set. Render time is about 4× per set.
- **The scaling:** your choice of filter. My test sheets used bilinear to enlarge and Lanczos to shrink.
- **The G3 look** (`art/stage.toml > [reduce]`): `sharpen_sigma` is in native px. Whether it scales with the set, I'll tune with the user once your tool can render 128.
- **The order:** nothing to change before the units are delivered. Building the 128 set later is a re-render of approved models, with no art changes needed.

## Verification
None yet. When the 128 set exists: on a 3840-wide window, the Legionnaire's helmet slit, sabre curve and tail read as in my test sheet, not blurred. On a 1920-wide window, nothing changes.
