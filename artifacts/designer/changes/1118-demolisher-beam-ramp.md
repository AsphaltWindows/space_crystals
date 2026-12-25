# 1118 — Demolisher beam: a hit every 0.75 s, starting at 2, +2 per hit; upgrades +2

- **Date**: 2026-12-25T19:40:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/demolisher.md`: Placeholder stats (Attack, Ramp, Upgrades per level)
  - `systems/mechanics/damage_ramp.md > Rules` (Parameters, Demolisher)

## What changed and why
The user set the Demolisher's beam:
- **one hit every 0.75 s**, the Lancer's interval (was one every 0.5 s);
- the ramp **starts at 2** and adds **+2 per uninterrupted hit** (2, 4, 6, …), twice the Lancer's ramp;
- **Energy Weapons adds +2 per level** (was +1), added to every hit, so level 1 runs 4, 6, 8, ….

**Phases** (designer split, as the Lancer's): Aim 0.125 s, Firing 0.0625 s, Cooldown 0.0625 s, Reload 0.5 s. The old short phases are kept; only Reload is lengthened, to make 0.75 s.

**Designer arithmetic**, before armour:
- the n-th hit does 2n, about 2.7n damage per second;
- it passes a Seeker's 10 per second on its 4th hit, 2.25 s after the first;
- a 270 HP target falls on its 16th hit, 11.25 s after the first.

**Cap**: still to confirm with the user. The Lancer has none.

## Implementation impact
- Replaces the old values: 6 per hit, one hit every 0.5 s, and the time-based ×3 ramp over 5 s.
- Ramp parameters: start 2, step 2. The cap is pending; until confirmed, implement none, like the Lancer.
- Upgrade bonus per Energy Weapons level: +2 per hit.

## Verification
- **First hits**: a Demolisher's beam held on an unarmoured target deals 2, 4, 6, 8, … at 0.75 s intervals.
- **Reset**: breaking the beam (e.g. the target leaves its forward line) restarts the ramp at 2.
- **Upgrade**: with Energy Weapons level 1 the hits run 4, 6, 8, ….
