# 1047 — Shield Battery cost: 100 crystals + 100 Essence

- **Date**: 2026-12-24T23:50:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/shield_battery.md > Placeholder stats` (Cost), `factions/colonists/structures/heavy_portal.md`, `factions/colonists/overview.md > Essence`

## What changed and why
The user set the Shield Battery's cost to **100 Space Crystals + 100 Essence** (was 150 Space Crystals). The build time is still the placeholder 30 s. The Essence entry in the overview now notes that some units cost Essence; this is the first.

## Implementation impact
- The Heavy Portal charges 100 crystals and 100 Essence for a Shield Battery.
- It needs an Essence check at queueing.

## Verification
- Queueing a Shield Battery deducts 100 crystals and 100 Essence.
- Without 100 Essence, it is refused.
