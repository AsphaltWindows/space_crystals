# 1151 — Supply Chopper: 120 × 120; squares up to the grid when landing on a Supply Tower or Supply Delivery Station

- **Date**: 2026-12-26T03:15:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/supply_chopper.md` (Silhouette; SeparationRadius; new section "Squaring up on the Supply Tower and Supply Delivery Station"); `factions/gdo/economy.md > SupplyTower > Landing and Attachment`

## What changed and why
The user wanted the Supply Chopper larger, and chose **120 × 120** (was 60 × 60). At that size it sits inside the structures it lands on:
- a 2 × 2 **Supply Delivery Station** (128 × 128), with 4 su to spare on each side;
- a 3 × 3 **Supply Tower** (192 × 192), with 36 su to spare.

SeparationRadius follows the side + 8 rule (Q0181): **128 su** (was 68).

Landed at an angle, a 120 × 120 square's corners reach about 85 su from its centre, past a station's edge. So the user set that the Chopper **squares up** when landing on a **Supply Tower or a Supply Delivery Station**.

Designer reading:
- it turns to the nearest of the four grid-aligned facings (at most 45°);
- it turns at its TurnRate as it comes down (at most about 0.3 s at 160°/s), within the 1 s landing.

On open ground, when landing to load or unload units, it still lands facing however it arrived.

## Implementation impact
- **New Silhouette and SeparationRadius.** While landed, the Chopper blocks ground units with its whole Silhouette (`systems/mechanics/aircraft_landing.md > Landed aircraft`), so it now blocks a much larger area when it lands on open ground.
- **New landing behaviour** on these two structure types only.
- **For the Art Director**:
  - the Chopper is now **120 × 120**, twice the old side, and is drawn inside it (thin parts such as rotors may overhang by up to 8 su);
  - its cargo, up to the Artillery Rig with Expanded Cargo Bay (1150), rides out of sight aboard.
  - Lore and look are still to come with the user.

## Verification
- A Chopper landing on a Supply Delivery Station from a diagonal approach turns to sit square inside the station's footprint.
- A Chopper landing on a Supply Tower does the same.
- Landing on open ground to unload, it keeps the facing it arrived with.
