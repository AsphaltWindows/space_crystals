# 0903 — Seeker Last Resort: 250 over a 64 su full circle

- **Date**: 2026-12-23T02:35:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/seeker.md` (placeholder stats: Last Resort)

## What changed and why
The user found 300 "too hard". Last Resort now does **250 total over a 64 su radius, kept as a full circle**. A forward half-circle (shaped charge) was offered and not taken.

The blast is centred on the point of the target the Seeker touched. As the user observed, a convex target is at most half covered, so it takes **at most 125**. The back half lands where the Seeker was and hurts only what trails behind it, friends included.

Designer arithmetic, before armour:

| Target | Damage |
|---|---|
| Raptor touched mid-side | about 95 |
| Light infantry unit fully inside | about 11 |

## Implementation impact
Last Resort Damage 300 → 250. Radius and shape unchanged.

## Verification
- A Seeker using Last Resort on a large building deals at most 125 to it before armour.
- Units right behind the Seeker are also hit.
