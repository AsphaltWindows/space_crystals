# 0645 — Last Resort: Seeker and Sparrow suicide charge (Grease Pit one-off)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `systems/mechanics/suicide_charge.md` (new mechanic)
  - `factions/cults/units/seeker.md > Last Resort (ability)` (new), Placeholder stats, panel
  - `factions/cults/units/sparrow.md > Last Resort (ability)` (new), Placeholder stats, panel
  - `factions/cults/structures/grease_pit.md > Research > Last Resort`, Panel
  - Indexes: `README.md`, `factions/cults/units/README.md`, `factions/cults/structures/README.md`

## What changed and why
The user: one Grease Pit one-off, **Last Resort** (user's name), unlocks a suicide attack for the **Seeker** and the **Sparrow** (an EMP version for the Seeker was considered and dropped for damage):
- **Targeted on an object, not a location** (user; targeted so a stray keypress can't sacrifice every Seeker). The unit goes to the target and, **on contact**, explodes: an **area hit centred on the point of the target closest to it**; the unit is destroyed.
- **Seeker**: ground targets; Ground area hit. **Sparrow**: rams **air units**; Air area hit.
- **Seekers stay groupable** (user): every selected unit charges.

## Implementation impact
- New order type (Suicide Charge): replaces orders, Shift-queueable, follows the target; detonates when shapes touch; target lost (dead / out of vision) ends the order without detonating (designer readings).
- Friendly fire as every area hit.
- Panels: **F: Last Resort** on both (then left-click); greyed "Requires Last Resort" until researched.
- Placeholders: Seeker 300 total damage, radius 64 su; Sparrow 300, radius 48 su. Research 150 SC, BaseResearchTime 960 frames; no extra requirement (designer reading).
- Grease Pit panel: Q Welded Armor, W Aircraft Plating, E Blight Payload, R Last Resort.

## Verification
- After research, select 3 Seekers, F, click an enemy building: all three drive to it and explode on touching its wall, each blast centred on the wall point it touched; own units next to the wall take damage too.
- A Sparrow given Last Resort on an enemy aircraft chases it and explodes on contact, damaging nearby air units only.
- If the target dies first, the remaining chargers stop idle and survive.
