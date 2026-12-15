# 0676 — All Colonists infantry are HeavyInfantry, 36x36 (Slinger, Psion)

- **Date**: 2026-12-15T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/slinger_missile.md` (UnitBase, Role, Placeholder stats), `slinger_rifle.md` (UnitBase)
  - `factions/colonists/units/psion.md` (Silhouette)
  - `systems/units.md > Infantry by faction` (new)
  - `factions/colonists/units/README.md`, `README.md`

## What changed and why
The user: **all Colonists infantry are HeavyInfantry**; the established standard is **Syndicate and Colonists infantry HeavyInfantry, GDO and Cults infantry LightInfantry**. The Slinger's "LightInfantry" (and its "flexible light infantry" role text) had been recorded by the Designer as the user's without the user having said so: corrected. **Every Colonists infantry is 36x36 su** (user), as the Legionnaire.

## Implementation impact
- **Slinger (both forms)**: UnitBase LightInfantry → **HeavyInfantry**: **no longer crushable** by tracked vehicles, **loses its 50% rugged-terrain defence bonus**; Silhouette **28x28 → 36x36**. Other stats unchanged (MaxSpeed 4.5).
- **Psion**: Silhouette **32x32 → 36x36**.
- **Assets** (Art Director): the Slinger and Psion are now the Legionnaire's size class (heavy infantry build).

## Verification
- A tracked vehicle driving over Slingers doesn't crush them.
- Slingers on Rugged terrain take full damage.
- Slingers, Psions and Legionnaires have the same footprint in collisions and selection.
