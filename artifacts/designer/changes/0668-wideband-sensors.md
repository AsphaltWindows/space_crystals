# 0668 — Observer sight 7 (= detection); Relay Array Wideband Sensors

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/observer.md` (description, Detector, Placeholder stats)
  - `factions/colonists/structures/relay_array.md > Research > Wideband Sensors`, ObjectInterfaceState
  - `systems/mechanics/stealth_and_detection.md` (detector note)
  - `factions/colonists/structures/README.md > Upgrade Layout`, `README.md`

## What changed and why
The user:
- The Observer's **DetectionRadius equals its SightRange** (replaces "slightly shorter").
- Both are **7 grid units** at base (were 11 sight / 10 detection).
- The Relay Array researches **Wideband Sensors** (user's name): Observer sight and detection **7 → 10**.

## Implementation impact
- Observer SightRange 11 → 7 and DetectionRadius 10 → 7; with Wideband Sensors both 10 (existing Observers too).
- Relay Array panel: Q Low-Latency Control, W Wideband Sensors, X Cancel Upgrade. Placeholder one-off cost (0661).

## Verification
- A new Observer reveals and detects 7 tiles around it; after Wideband Sensors, 10.
