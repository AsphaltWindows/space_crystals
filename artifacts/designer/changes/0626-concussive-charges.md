# 0626 — Chemical Plant one-off: Concussive Charges (grenade radius)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/structures/chemical_plant.md > Research > Concussive Charges`, Costs, Panel
  - `factions/syndicate/units/grenadier.md > Sonic Grenade` (placeholders), `factions/syndicate/units/guard.md > EMP Grenade` (placeholders)
  - Indexes: `README.md`, `factions/syndicate/structures/README.md`

## What changed and why
The user: a Chemical Plant one-off, **Concussive Charges**, increasing the blast radius of **both ability grenades** (Sonic Grenade, EMP Grenade), requiring a **Vault**. Placeholders accepted by the user.

## Implementation impact
- Radius 64 → 96 su for both (placeholder). The Grenadier's normal grenade is unaffected.
- A grenade uses the radius in force when it bursts (designer reading).
- Chemical Plant panel now: Q Explosive Weapons, W Pressurized Tanks, E Concussive Charges, X Cancel Upgrade. Cost 150 SC + 2 Supplies, 960 frames (placeholder).

## Verification
- E greyed "Requires a Vault" until a Vault is finished.
- After research, a Sonic Grenade slows an infantry unit whose centre is 90 su from the burst point (not before); an EMP Grenade likewise disables a vehicle at 90 su.
