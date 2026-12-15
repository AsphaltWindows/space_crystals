# 0662 — Navigation Spire: Charge Accelerators, Hangar Fabricators

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/structures/navigation_spire.md > Research`, ObjectInterfaceState
  - `factions/colonists/units/carrier.md` (Placeholder stats: Repair, Charging)
  - `factions/colonists/structures/README.md > Upgrade Layout`, indexes

## What changed and why
The user: the Navigation Spire researches two Carrier one-offs (names by the user):
- **Charge Accelerators**: the Carrier charges Talons faster (placeholder 128 → 80 frames per Talon).
- **Hangar Fabricators**: the Carrier repairs faster (placeholder 10 → 15 HP/s).
A capacity upgrade was considered and dropped: the Carrier stays at 6 Talons.

## Implementation impact
- Navigation Spire panel: Q Charge Accelerators, W Hangar Fabricators, X Cancel Upgrade; queue 5.
- Applies to existing Carriers (shared rule 1); a charge under way continues at the new rate (designer reading).
- Cost: one-off placeholder (150 SC / 960 frames, 0661).

## Verification
- With Charge Accelerators, a Talon aboard becomes Charged after 5 s instead of 8; with Hangar Fabricators, a Talon at 40/100 HP is full after 4 s.
