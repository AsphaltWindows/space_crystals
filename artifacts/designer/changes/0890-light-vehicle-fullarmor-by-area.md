# 0890 — Light vehicles' FullArmor written out by the area rule (consistency fix)

- **Date**: 2026-12-22T23:45:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/seeker.md`, `factions/gdo/units/raptor.md`, `factions/colonists/units/lancer.md` (placeholder stats)

## What changed and why
No new decision. The three units' stat lines still said "FullArmor 1", which is stale since the area rule (0860): FullArmor = PointArmor × area ÷ light infantry area.

With PointArmor 1 and the silhouettes from 0862/0863:

| Vehicle | FullArmor |
|---|---|
| Seeker | about 9.22 |
| Raptor | about 8.72 |
| Lancer | about 7.37 |

The Assault Bike is 0 (0889).

## Implementation impact
None if FullArmor is already computed from the rule. Otherwise, use these values.

## Verification
A blast that wholly covers a Seeker has its damage reduced by about 9.22 (shields first, where a unit has them).
