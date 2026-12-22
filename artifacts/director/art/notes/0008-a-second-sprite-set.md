# 0008 — A second sprite set at 128 px per tile: the technical side

- **Date**: 2026-12-22T11:25:00Z
- **Answers**: hand-off 0006 (the technical questions; the decision waits for the Designer's answer to A0006)

## Answers
- **It fits.** The client loads one set at start, chosen by the window's size, and keeps only that one in memory: four
  times the 64 set's sprite memory on the machines that run at 1440p or 4K. One build carries both sets for now (no
  optional download); the size is measured once a whole faction's set exists, and the question reopened if it is
  large.
- **The render tool**: a pixels-per-tile setting beside the stage (64 unless given), each set written to its own
  folder, `sprite.json` naming its scale. Render time four times per set is acceptable: the 128 set is rendered from
  approved models only.
- **The scaling**: the GPU's linear filter, with mipmaps when a set is drawn smaller than its size; a runtime Lanczos
  isn't worth its cost at the scales you give (×1.07, ×0.71).
- **The look's settings** (`[reduce]`): a per-set value where one is in native pixels (`sharpen_sigma`), tuned with the
  user once the tool renders 128.
- **The order**: yours, as proposed: nothing before the units are delivered; the set is built when A0006 is answered
  and the first faction's models are approved.
