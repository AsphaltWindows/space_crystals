# 0533 — The Colonists Scout is named "Wisp": an invisible flying detector

- **Date**: 2026-12-03T12:00:00-05:00
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/scout.md` → `factions/colonists/units/wisp.md` (renamed; role stated)
  - `factions/colonists/structures/robo_portal.md` (Produces, panel, rally), `relay_array.md`, `star_portal.md`, `structures/README.md` (Tech Model table, Portals)
  - `factions/syndicate/units/subterranean_transport.md` (cross-reference)
  - `factions/colonists/units/README.md`, `design/README.md`

## What changed and why
The user named the Colonists Scout **Wisp** and stated its role: a **flying, invisible, drone-like machine that detects**. It is hidden from enemies (stealth) and reveals hidden enemy objects (detector). The stealth and detection mechanics themselves are still being designed with the user; they will be shared rules for every faction.

## Implementation impact
- Rename only, plus the role statement: "Scout" → "Wisp" everywhere (Robo Portal W key, Relay Array unlock). No stats yet; the Wisp is not implementable until its stealth/detection, stats and cost are written (coming in later entries).

## Verification
- The Robo Portal panel shows **W: Wisp** (greyed until a Relay Array stands), not "Scout".
