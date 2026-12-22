# 0862 — Seeker 88 × 60, Raptor 96 × 52

- **Date**: 2026-12-22T17:05:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/seeker.md`, `factions/gdo/units/raptor.md` (placeholder stats: Silhouette)

## What changed and why
The user set new rectangle Silhouettes:

| Vehicle | New size (length × width) | Was | Area vs light infantry |
|---|---|---|---|
| Seeker | **88 × 60 su** | 56 × 40 | ×9.22 |
| Raptor | **96 × 52 su** | 48 × 32 | ×8.72 |

The user wrote "60 x 88" and "52 x 96". Designer reading: the longer side is the length.

Designer arithmetic for blasts centred on them, before armour:
- Seeker: about 98 of a Rocketman's 100, about 53 of a grenade's 75.
- Raptor: about 91 and 49.

Their FullArmor (0860) rises with area.

## Implementation impact
- New Silhouettes. Collision, crowding, turning sweeps and blast overlap use them.
- **Both are now bigger than most heavier vehicles** (e.g. Demolisher 80 × 56, Twister 52 × 36). The designer has raised re-scaling the other vehicles with the user.
- Placement, Factory/Junkyard exits and transport rules involving vehicle size may need checking.

## Verification
- In the debug view, the Seeker's outline is 88 × 60 su and the Raptor's 96 × 52 su.
- A Raptor is about 1.5 tiles long.
