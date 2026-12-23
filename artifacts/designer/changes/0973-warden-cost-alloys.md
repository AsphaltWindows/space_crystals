# 0973 — Warden cost: 175 crystals + 75 Alloys

- **Date**: 2026-12-24T05:10:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > Placeholder stats` (Cost), `factions/colonists/structures/heavy_portal.md` (production list)

## What changed and why
- **Warden: 175 Space Crystals + 75 Alloys** (user: "warden should also cost alloys"). It was 175 crystals only. The build time is still the placeholder 25 s.
- **Heavy Portal list corrected**: it still showed the Lancer at 125 crystals. It now shows 175 crystals and 15 s, as set on 2026-12-22.

## Implementation impact
- The Warden costs 75 Alloys as well as 175 crystals.
- The Lancer's price in the Heavy Portal list is 175, if the list was built from it.

## Verification
- Building a Warden takes 175 Space Crystals and 75 Alloys, and is refused without enough Alloys.
