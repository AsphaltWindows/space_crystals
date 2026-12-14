# 0623 — Chemical Plant: Explosive Weapons line

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/structures/chemical_plant.md` (intro, Commands, new Research section)
  - Upgrades per level: `factions/syndicate/units/grenadier.md`, `assault_bike.md`, `specter.md` (Placeholder stats)
  - Indexes: `README.md`, `factions/syndicate/structures/README.md`

## What changed and why
The user: the Chemical Plant researches **Explosive Weapons** (user's name), mirroring Laser Weapons at the Optics Lab: 3 levels raising the Damage of the Grenadier's grenade, the Assault Bike's mortar and the Specter's bomb. Level 2 needs a Tier 2+ Tunnel, level 3 a Tier 3 Tunnel (Syndicate weapon line rule, 0618). Chemical Plant one-offs still to discuss.

## Implementation impact
- Chemical Plant gains a research panel: Q Explosive Weapons, X Cancel Upgrade; research queue 5.
- Per-level placeholders (total area Damage): Grenadier +10 (100), Assault Bike +12 (120), Specter +40 (400).
- Sonic and EMP Grenades are unaffected (no damage).
- Costs as Laser Weapons (placeholders): 100 SC / 60 s; 175 SC + 2 Supplies / 75 s; 250 SC + 4 Supplies / 90 s.

## Verification
- Build a Chemical Plant: Explosive Weapons 1 can be queued; level 2 greyed until a Tier 2 Tunnel is finished, level 3 until a Tier 3 Tunnel.
- After level 1, a Grenadier's grenade deals 110 total over its circle (a 36x36 infantry fully inside takes about 29 instead of 26 before armour).
