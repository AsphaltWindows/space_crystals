# 0663 — Relay Array: Low-Latency Control

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/structures/relay_array.md > Research > Low-Latency Control`, ObjectInterfaceState
  - `factions/colonists/units/observer.md`, `transporter.md`, `drone.md` (movement stats)
  - `factions/colonists/structures/README.md > Upgrade Layout`, indexes

## What changed and why
The user: the Relay Array researches **Low-Latency Control** (user's name), a one-off making the **Observer, Transporter and Drone** faster, **+20%** (user's placeholder). Drones are included knowingly: it lowers patch saturation (not maximum output) and speeds logistics and Beacon deployment.

## Implementation impact
- ForwardAcceleration and OmniDirectionalAcceleration ×1.2, DragRatio and TurnRate unchanged (designer reading): Observer 7 → 8.4, Transporter 8 → 9.6, Drone 8 → 9.6 su/frame.
- Relay Array panel: Q Low-Latency Control, X Cancel Upgrade; queue 5. Placeholder cost: one-off (0661).

## Verification
- Time a Drone across a fixed distance before and after: about 20% faster; same for Observer and Transporter. Other units unchanged.
