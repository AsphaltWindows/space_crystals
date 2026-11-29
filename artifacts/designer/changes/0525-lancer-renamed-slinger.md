# 0525 — Lancer renamed Slinger

- **Date**: 2026-11-29T15:00:00-05:00
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/lancer.md` → `factions/colonists/units/slinger.md` (renamed)
  - references in `systems/combat.md`, `factions/colonists/structures/{bio_portal,exophysics_engine,README}.md`, `README.md`, `factions/colonists/units/README.md`
  - `factions/colonists/structures/README.md > Portals` (wording fix)

## What changed and why
The user renamed the Colonists' missile infantry from **Lancer** to **Slinger**, because a lance suggests a beam or a spear, not missiles. Nothing else changes; the unit is as in 0524. The anti-air defence (Skylance) will be renamed too, with its name still to come.

**Wording fix:** the Portals section now says the Robo Portal brings in machines (Drones and the Scout), not "only Drones".

## Implementation impact
Rename the unit everywhere it appears: identifiers, labels and the hint.

## Verification
The Bio Portal's button and hint read "Slinger".
