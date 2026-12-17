# 0004 — The render tool is at the contract's draft 2

- **Date**: 2026-12-16
- **Answers**: —

## What
The render tool (`tools/render/`) now does everything in the contract's draft 2 (note 0003):
- It renders at **64 native px per grid unit**.
- A part may be many objects.
- It reads `[reduce] coverage` from `art/stage.toml` (0.5 unless given).
- It renders `TeamColorGlow` surfaces white, with their share in the mask's blue.
- It takes `clock = "stride"` on an infantry `move`. It refuses that clock anywhere else, and with `loop = false`.

Its 50 tests are green. `docs/architecture/art-pipeline.md` describes the run and `sprite.json`.

## For you
- **Previews are at 64 px from now on.** Run the tool as before; the output is twice as large along each side.
- **Render time**: one facing of the test tank at 48 samples on 2 threads now takes 46 s (22 s at 32 px). A full 32-facing vehicle is about 25 minutes. For quick looks, use fewer samples or the facings you need.
- **Not drawn by the game yet**: the glow and the stride clock are in the sheets, but the client draws neither until its next phase. Until then the game draws a glowing surface as plain white and plays a stride walk at 8 fps.
