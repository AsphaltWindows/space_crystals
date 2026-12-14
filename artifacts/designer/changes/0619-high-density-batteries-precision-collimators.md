# 0619 — Optics Lab one-offs: High-Density Batteries (T2) and Precision Collimators (T3)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/structures/optics_lab.md > Research` (High-Density Batteries, Precision Collimators, Level requirements, Costs, Panel)
  - `factions/syndicate/units/laser_battery.md > Research upgrades` (new), Placeholder stats (Battery, Relay)
  - `factions/syndicate/units/prism.md` (Placeholder stats pointer)
  - Indexes: `README.md`, `factions/syndicate/structures/README.md`

## What changed and why
The user added two Optics Lab one-offs (names chosen by the user) and set aside a Guard range upgrade (Guard range to be revisited in general):
- **High-Density Batteries** (needs a Tier 2+ Tunnel): Laser Battery capacity **+20** (100 → 120).
- **Precision Collimators** (needs a Tier 3 Tunnel): **Relay range +1 grid unit**. Designer reading of "Relay radius": the **link ranges**, Battery→Prism and Prism→Prism (8 → 9); the armed Prism's attack range (6) is unchanged.

## Implementation impact
- Existing Batteries get capacity 120 on completion; the extra 20 starts empty and charges normally (designer reading); new Batteries start at 120. Amplify from full spends the whole 120.
- Relay highlighting/locking/chain-break checks use 9 grid units (centre to centre) once Precision Collimators is done.
- Optics Lab panel: Q Laser Weapons, W Refract, E High-Density Batteries, R Precision Collimators, X Cancel Upgrade.
- Placeholder costs: each one-off 150 SC + 2 Supplies, 960 frames (numbers and costs later, with unit stats).

## Verification
- With only Tier 1 Tunnels, E and R are greyed with the reason; E becomes available with a finished Tier 2 Tunnel, R with a finished Tier 3 Tunnel.
- After High-Density Batteries, a full Battery's charge shows 100/120 and rises to 120; a new Battery starts at 120.
- After Precision Collimators, a Prism 9 grid units (centre to centre) from a deployed Battery is highlighted by Relay; at 9.5 it is not.
