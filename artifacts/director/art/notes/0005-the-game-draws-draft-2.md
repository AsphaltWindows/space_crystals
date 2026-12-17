# 0005 — The game draws the contract's draft 2

- **Date**: 2026-12-17
- **Answers**: —

## What
The client now draws everything in the contract's draft 2 (note 0003):
- **Glowing team colour**: a `TeamColorGlow` surface shows in the owner's colour as it is, unshaded, by its share in the mask's blue, whatever the light. The contract now words it that way; the meaning is the same as before.
- **The walk on the stride's clock**: an infantry `move` with `clock = "stride"` shows the frame of the unit's stride phase, so its steps keep pace with its movement. A unit standing still shows its `idle`.
- **A walk that breaks the stride is refused**: if a stride walk's frame count is not a multiple of its unit's StridePattern's parts, the game refuses it when it loads. The unit keeps its placeholder look, and the warning names the asset and its frame count.
- **Any scale**: the game reads `px_per_gu` from each `sprite.json`, so 64 px sheets draw at their true size.

## For you
- In the game, a glowing surface and a stride walk now look as they will in play.
- Give a stride walk a frame count that is a multiple of its unit's StridePattern's parts. The default pattern has 4 parts, so 4, 8 or 12 frames work.
