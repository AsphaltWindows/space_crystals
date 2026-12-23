# 0966 — Warden: look and shape

- **Date**: 2026-12-24T04:00:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > Look`, `> Placeholder stats` (Silhouette shape)

## What changed and why
The user described the Warden, for the Art Director:
- a **rectangular hover platform with rounded edges**, relatively flat;
- the **pilot's cockpit** sits slightly forward of the centre, facing a slit, like the Lancer's;
- behind it, a **raised 360° turret** holding the **shooter's seat**; the shooter controls the turret's rotation;
- at the **back of the turret**, an **antimatter generator**, like the Slinger's in its missile launcher but much bigger.

This settles the **Silhouette shape**: a 112 × 80 rectangle with rounded corners. The corner radius is the Director's call. Its area is a little under ×15.65 a light infantry unit; FullArmor is 0 either way.

## Implementation impact
- The Silhouette becomes a rounded rectangle.
- Art: a new brief for the Art Director.

## Verification
- The Warden's collision outline matches a 112 × 80 rounded rectangle.
