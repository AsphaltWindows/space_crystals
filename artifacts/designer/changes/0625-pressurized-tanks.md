# 0625 — Chemical Plant one-off: Pressurized Tanks (Shadebringer tank)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/structures/chemical_plant.md > Research > Pressurized Tanks`, Costs, Panel
  - `factions/syndicate/units/shadebringer.md > Charges and recharging`, Placeholder stats (Tank)
  - Indexes: `README.md`, `factions/syndicate/structures/README.md`

## What changed and why
The user: a Chemical Plant one-off giving the **Shadebringer a bigger tank** (Sludge and Cover are chemical), named **Pressurized Tanks**, requiring a **Vehicle Assembly** and a **Vault** (what the Shadebringer needs to be produced).

## Implementation impact
- Placeholder: tank 200 → 250. Existing Shadebringers gain the capacity with the extra empty (refills in the network with a Vault); new ones start at 250 (designer reading, as High-Density Batteries).
- Chemical Plant panel: Q Explosive Weapons, W Pressurized Tanks, X Cancel Upgrade. Cost placeholder 150 SC + 2 Supplies, 960 frames.

## Verification
- W is greyed "Requires a Vehicle Assembly" / "Requires a Vault" until both are finished.
- After research, a fully refilled Shadebringer with one toggle on lays its trail for 25 s before the tank empties (20 s before).
