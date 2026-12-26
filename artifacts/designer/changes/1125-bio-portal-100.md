# 1125 — Bio Portal: 100 Space Crystals

- **Date**: 2026-12-25T21:50:00Z
- **Answers**: —
- **Docs**: `factions/colonists/economy.md > Warp In > Constructs List` (Bio Portal row)

## What changed and why
The user lowered the Bio Portal to **100 Space Crystals** (was 150, settled in 1124), "given that it takes a drone which is 50": its Beacon costs a Drone.
- **Effective cost** with the Drone: about **150**, 50 under GDO's Barracks (200).
- The old 150 was kept on 2026-11-24 to be about 200 effective, level with the Barracks.
- The Robo Portal stays at 250.

## Implementation impact
- Bio Portal Warp In: 150 → **100 Space Crystals**. The time is unchanged (30 s).
- The cancel refund follows the new cost (75 Space Crystals).

## Verification
- Warping in a Bio Portal deducts 100 Space Crystals.
