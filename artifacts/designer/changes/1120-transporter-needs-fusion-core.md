# 1120 — Transporter also requires a Fusion Core; Demolisher Beacon Capacity 4 kept

- **Date**: 2026-12-25T20:20:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/transporter.md`: Unit Prerequisite; Cost line (greyed hotkey)
  - `factions/colonists/structures/robo_portal.md` (Transporter line)
  - `factions/colonists/structures/relay_array.md > Unlocks`
  - `factions/colonists/structures/fusion_core.md > Unlocks`
  - `factions/colonists/structures/README.md > Tech Model > Operability Principle` (table)
  - `factions/colonists/units/demolisher.md` (BeaconCapacityCost)

## What changed and why
- **Transporter**: the user added a **Fusion Core** to its Unit Prerequisite. It now needs **a Relay Array and a Fusion Core**. Its E button at the Robo Portal stays greyed until both stand, the same way as the Shield Battery's two prerequisites.
- **Demolisher**: the user kept **BeaconCapacityCost 4**. For comparison, the Shield Battery, Warden and Talon cost 3, and the Carrier 6.

## Implementation impact
- Transporter production requires owning both buildings. The Observer still needs only a Relay Array.
- The Demolisher's cost is unchanged.

## Verification
- **Relay Array only**: the Robo Portal's Transporter button (E) is greyed.
- **Both buildings**: once a Fusion Core also stands, the button is available.
