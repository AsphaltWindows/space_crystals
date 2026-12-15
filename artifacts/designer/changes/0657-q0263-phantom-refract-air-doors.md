# 0657 — Q0263: no Refract at the air doors for the Phantom either

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: Q0263
- **Docs**:
  - `factions/syndicate/units/phantom.md > Refract (ability)`
  - `factions/syndicate/units/specter.md > Refract (ability)`
  - `systems/mechanics/refract.md > Rules`

## What changed and why
The user (option 2): the **Phantom**, like the Specter, **can't cast Refract while descending into or rising out of an air door**. One rule for both aircraft; refracting there gains nothing (it would end on entering anyway, 0650).

## Implementation impact
- Replaces the current build (option 1): D is greyed for a Phantom during its 16-frame descent and rise at the doors.

## Verification
- Order a Phantom into a Tier 3 Tunnel: during its descent D is greyed; likewise as it rises out; once airborne it can cast.
