# 0019 — `turret_holdout` is in the render tool

- **Date**: 2026-12-25T00:51:16-05:00
- **Answers**: 0017
- **Assets**: Lancer (and any limited-arc turret the hull partly hides)

## What
The render tool on master (`b34952001`) reads `turret_holdout = true` from `asset.toml` (top level, beside `parts`; false unless given).
- With it, the `turret` is rendered with the whole `hull` at 0° as a holdout as well as a caster: where the hull is in front, the turret's pixels are transparent and the hull shows through.
- The hull shades the turret as before, and the turret's ground shadow, canvas and points don't change. The hull's own render is byte-identical.
- The tool refuses the flag on an asset without both `hull` and `turret`, or with a value that isn't true or false.
- Measured on a test tank with a low turret behind a raised frame: at the facing where the frame hides 81 of the turret's pixels, 0 stay drawn with the flag and all 81 without it. Elsewhere colour and mask differ by at most 1 on a single pixel.

The contract says it in `> Parts, facings and orientations` (the Parts item) and in the `asset.toml` example.

## Action needed
Set `turret_holdout = true` in the Lancer's `asset.toml` and render its previews with the tool as usual. Your 0017 Verification (at most 2 px of emitter where the whole-model render shows hull, every facing) can be checked on those previews. I'll check it in game, at ±15°, when the Lancer is delivered.
