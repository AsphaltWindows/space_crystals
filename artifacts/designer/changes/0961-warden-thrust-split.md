# 0961 — Warden thrust split: 30% omnidirectional

- **Date**: 2026-12-24T03:15:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > Placeholder stats` (UnitBaseAttributes[HoverVehicle])

## What changed and why
The user confirmed the Warden's thrust split: **30% omnidirectional**, ForwardAcceleration **448** and OmniDirectionalAcceleration **192 su/s²**. The Lancer's is 7%.
- Going forward, both thrusts work together, so its top speed is (448 + 192) ÷ drag = 160 su/s.
- Sideways or backwards, only omnidirectional thrust works, giving about 48 su/s.

The torpedoes also **keep the name antimatter** (user). The Warden's look line said "proton".

**Still to confirm**: drag 4 per second, which gives 95% of top speed in about 0.75 s.

## Implementation impact
Forward 448 and omnidirectional 192 su/s². With drag 4 per second, top speed is 160 su/s.

## Verification
- A Warden ordered to move sideways without turning drifts at about 48 su/s.
