# 0960 — Warden hull turn rate: 90° per second

- **Date**: 2026-12-24T03:05:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > Placeholder stats`, `> TurretAttributes`, `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
The user set the Warden's hull TurnRate to **90° per second**, an about-face in 2 s. **This replaces the 80 in 0959.** The turret stays at 180° per second.

## Implementation impact
The hull turns at 90° per second.

## Verification
- A Warden's hull takes 2 s to turn around.
