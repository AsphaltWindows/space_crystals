# 0601 — Advanced Mechanics: Reinforced Barrels (+Range for barrel weapons)

- **Date**: 2026-12-13T14:45:00Z
- **Answers**: —
- **Docs**: `factions/gdo/structures/advanced_mechanics.md > Reinforced Barrels`, `> Panel`; `> Research upgrades` in `factions/gdo/units/{artillery_rig,twister,peacekeeper}.md`; READMEs

## What changed and why
(user) A one-off technology, **Reinforced Barrels** (user's name), at Advanced Mechanics (designer reading of where: the user named it when asked about Advanced Mechanics one-offs): **Artillery Rig +2 Range** (12 → 14), **Twister machine gun +2** (6 → 8), **Peacekeeper +1** (4 → 5).

## Implementation impact
- Ranges as above, applied at once to all units (research). Acquisition reach follows current effective Range (systems/controls/behaviors.md > Acquisition reach), so they also auto-engage from farther.
- Artillery Rig MinRange unchanged; Twister mines unaffected (designer readings).
- A researched Twister without Improved Communications outranges its own sight (8 vs 6): it needs other vision for the longest shots (noted, accepted as is).
- Panel E; placeholder 150 SC + 4 Supplies, 960 frames; no extra requirement (designer reading).

## Verification
- After research, a Peacekeeper opens fire on a target 5 GU away (edge to edge) instead of 4; a deployed Artillery Rig's target circle reaches 14 GU; a Twister shoots aircraft at 8 GU when they are seen.
