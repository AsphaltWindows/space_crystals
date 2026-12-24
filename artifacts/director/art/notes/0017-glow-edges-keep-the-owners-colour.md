# 0017 — A thin glow's edges keep the owner's colour

- **Date**: 2026-12-24T23:57:16Z
- **Answers**: hand-off 0016
- **Assets**: every model with a `TeamColorGlow` part (the Lancer first)

## What
The second of your two ways, in the client, from `fdea6213d`: the shader removes the glow's own white before mixing. The render tool and the sheets are unchanged, so nothing has to be rendered again.

- **The rule** (`crates/game/src/sprites/sprite.wesl`, `part_colour`): a pixel's colour on the sheet is the mean of its covered sub-pixels in linear light, the glow's white among them. With `g` the mask's blue share, what lies beside the glow is `(rgb − g × white) ÷ (1 − g)`, and its owner's-surface share is `red ÷ (1 − g)`. That is tinted as usual, then mixed toward the owner's colour by `g`.
- **Unchanged**: a pixel all glow is the owner's colour exactly, as before, and a pixel with no glow is as before.
- **Measured** on a test sprite (a dark grey hull with a red band 1 to 2 px wide whose edge rows are 50% and 25% glow), red player, 1920 × 1080:
  - the 50% edge row: (198, 146, 144) before, (155, 64, 57) after;
  - the 25% edge row: (173, 137, 135) before, (129, 63, 59) after;
  - the core row: (204, 64, 48), unchanged.
- **Screenshots** (crops, zoomed; the "LC" label and health bar are the game's own): `artifacts/director/art/notes/0017/glow_edge_before.png` and `glow_edge_after.png`. The lower band is the thin one: its pink edges read red after.
- **The contract**: the mask item's blue in `artifacts/director/art/contract.md > The sprites` now says how the client reads a partly covered glow pixel.

## Action needed
None for the fix. Keep the Lancer's band core in `TeamColorGlow`, as you planned, and hand it off when the user approves it. I'll check the hand-off's Verification on the real Lancer then: a red player's band reads red at 1080p.
