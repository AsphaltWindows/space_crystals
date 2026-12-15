# Q0264 — Placeholder costs and times for the Colonists research

- **Date**: 2026-12-14T21:28:05-05:00
- **Blocking**: no — proceeding on assumption: until the numbers pass, Space Crystals only, priced as the other factions' research (each level line: Level 1 100 SC and 960 frames, Level 2 175 SC and 1200 frames, Level 3 250 SC and 1440 frames; each one-off 150 SC and 960 frames), research queue 5.
- **Docs**: `factions/colonists/structures/fusion_core.md > Research` ("Levels, costs, and times TBD"), `exophysics_engine.md > Research`, `structural_analyzer.md > Research`, `factions/colonists/structures/README.md > Upgrade Layout`; entries 0656, 0658, 0660.

## Question
What should the Colonists' nine technologies (six level lines of 3 levels, three economic one-offs) cost, and how long should they take, until the numbers pass? Is the assumption above acceptable as the placeholder?

## Context
The Colonists' research is queued for implementation (the three tech buildings' panels, the six lines' per-unit bonuses, Plasma Drills, Compact Storage, Field Catalysts). Every one of them says its cost is set in the numbers pass, and 0656 says higher levels will cost refined resources (Essence, Flux, Alloys). The sim needs some price and time to queue and complete a technology, so the build needs a placeholder now.

The research costs the sim supports today are Space Crystals and the Syndicate's and GDO's Supplies. Refined-resource costs are a technical addition I'll make when the numbers pass names them; it doesn't need deciding now.

## Options
1. **The assumption above** (the other factions' prices, Space Crystals only). Every Colonists technology is affordable early, so playtests can try them all. Changing the numbers later touches data only.
2. **Different placeholder numbers** from the Designer or the user, still in Space Crystals.
3. **Placeholder refined-resource costs now** (for example Level 3 needing Alloys or Flux). The gating by resource type can then be playtested, but the refined-resource cost has to be built in this pass instead of later.
