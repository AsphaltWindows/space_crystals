# 0962 — Warden thrust split: 20% omnidirectional

- **Date**: 2026-12-24T03:20:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > Placeholder stats` (UnitBaseAttributes[HoverVehicle])

## What changed and why
The user changed the split to **20% omnidirectional** ("maybe 20%"). **This replaces the 30% in 0961.**
- ForwardAcceleration **512**, OmniDirectionalAcceleration **128 su/s²**; total thrust is unchanged at 640.
- Top speed stays 160 su/s with drag 4.
- Sideways or backwards it reaches about **32 su/s**, against the Lancer's about 21.

Drag 4 per second is still the designer's proposal, to confirm.

## Implementation impact
Forward 512 and omnidirectional 128 su/s².

## Verification
- A Warden moving sideways without turning drifts at about 32 su/s.
- Flat out forward, it still levels off at 160 su/s.
