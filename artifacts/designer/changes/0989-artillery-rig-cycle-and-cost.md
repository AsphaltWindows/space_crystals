# 0989 — Artillery Rig: one shell every 3 s; 350 crystals + 5 Supplies

- **Date**: 2026-12-24T07:55:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/artillery_rig.md > Placeholder stats` (Deployed attack, Cost), `factions/gdo/structures/factory.md`

## What changed and why
- **One shell every 3 s** (was 6.5 s: "way too slow"). The user's reasons: the Rig costs much more than the infantry blasters, and its 750 is spread over a much larger area. Per unit hit, it is still the least cost-efficient blast (designer arithmetic):
  - density per second is about 8.6 per 1,000 su²;
  - that is about 2.5 per 100 crystals, against the Rocketman's 12.4 and the Grenadier's 4.6.
- **Cost 350 Space Crystals + 5 Supplies** (was 250 + 5). The build time is still the placeholder 30 s. The Factory's list had left out the Supplies; it's now corrected.

## Implementation impact
- The cycle is 3 s. **The phase split is still to set.** Until then, scale the old split (Aim 1, Firing 1, Cooldown 0.5, Reload 4) down to 3 s.
- The new cost.

## Verification
- A deployed Rig fires one shell every 3 s.
- Building one takes 350 crystals and 5 Supplies.
