# 1095 — Blight patch keeps a 96 su radius (not the Smite blast's 48)

- **Date**: 2026-12-25T14:10:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md`: `> Payloads: Smite and Blight` (Blight Payload); Placeholder stats (Blight Payload)

## What changed and why
1088 shrank the Smite blast to 48 su. The Blight patch had been written as "over the missile's circle". The user **kept the Blight patch at 96 su**, its own radius, centred where the missile lands.

At 3 HP every 0.75 s (1094), a fresh patch holds up to about **339 HP** of poison (about 7 tiles' worth × 12 s × 4 HP/s; designer arithmetic).

## Implementation impact
- **Blight patch radius: 96 su**, independent of the Smite AoERadius (48 su). If the build derived the patch from the missile's AoERadius, decouple them.
- Unchanged: lifetime 12 s, the pick-up rules, and the layers (1093).
- **For the Art Director**: the Blight patch on the ground is a 192 su-wide circle, twice the width of the Smite explosion.

## Verification
- A Blight missile leaves a patch 192 su across; a Smite missile's blast is 96 su across.
