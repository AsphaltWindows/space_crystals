# 0553 — Invisible units show as a refraction to enemies

- **Date**: 2026-12-07T15:10:00-05:00
- **Answers**: —
- **Docs**: `systems/mechanics/stealth_and_detection.md > Hidden`, `> Invisible units show as a refraction` (new); `factions/colonists/units/observer.md > Stealth and detection`

## What changed and why
User: an undetected **invisible unit** appears to enemies as a **refraction / blur** in its shape, as cloaked units do in StarCraft (the user's reference), so an attentive player can spot it without a detector. Shown wherever the enemy has vision of it, moving or still.

Designer readings from the reference: the refraction **can't be selected or targeted** (only detection makes the unit targetable); **not shown on the minimap**; **underground objects** (mines, Syndicate expansions, lowered Laser Turrets, burrowed DrillUnits) still **show nothing** until detected.

## Implementation impact
Changes 0535's "hidden = not drawn at all" for invisible units only (today: the Observer): the enemy client draws a distortion effect in the unit's silhouette while it is undetected and inside that player's vision. It must not be pickable by selection or targeting. Underground hidden objects are unchanged.

## Verification
- An enemy Observer inside your sight, with no detector of yours near: a faint blur in its shape is visible on the map, moving or hovering still; clicking or box-selecting it selects nothing; Attack can't target it; it isn't on your minimap.
- Out of your sight: nothing is drawn.
- Bring your own detector within range: it is drawn normally and can be targeted.
- A GDO mine or Syndicate expansion in your sight: nothing at all is drawn.
