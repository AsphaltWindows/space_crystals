# 0008 — Two sword strikes, played at random

- **Date**: 2026-12-23T03:48:25-05:00
- **Kind**: request
- **Assets**: legionnaire (Sabre form)
- **Approved**: —
- **Answers**: —

## What
On the Legionnaire's clips, the user said (2026-12-23): "So for sword animation I think we need 2 different ones and we should sequence them randomly. The first one is good."

So the Sabre form will have **two `fire` clips**. Both run on the attack clock, each with its own `release` frame. Each attack plays one of the two, chosen at random. The first is the cut you already know from hand-off 0005 and note 0007 (6 frames, `release = 2`). The second, a different stroke, is being built now.

This is the request: a way in the contract to declare **variants of one animation** and have the client pick one per play. For example:
- `[animations.fire]` and `[animations."fire.001"]`, each with its own `frames` and `release`, the client choosing uniformly at random each time an attack starts; or
- a `variants` list under `[animations.fire]`.

Which form, and how the render tool lays the variants out in the sheet, are yours to choose.

The choice is cosmetic and client-only; the sim isn't touched. Whether it needs a seed (so that replays look the same) is your call.

## Notes for integration
- Both strikes last exactly Aim + Firing + Cooldown on the attack clock, like the one clip today. Only the frame count and `release` differ between them.
- Each strike keeps its own `muzzle` keys (where the cut lands at its `release`).
- Other assets may use the same mechanism later (the Psion's glaive, for example). Nothing else is asked for now.
- The delivery of the Legionnaire's clips (fire ×2, death, convert) will follow once the user has approved the second strike and a new death. Please tell me the naming to use before then, so the delivery's `asset.toml` matches.

## Verification
In the game, a Sabre Legionnaire attacking a target several times plays both strikes in a random order. Each strike's hit lands on that strike's own `release` frame.
