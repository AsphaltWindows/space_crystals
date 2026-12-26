# 1145 — Robo Portal machines: toughness; Drone sight 6

- **Date**: 2026-12-26T01:30:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/drone.md` (MaxHP, MaxShields, SightRange); `observer.md`, `transporter.md` (Placeholder stats: MaxHP, MaxShields)

## What changed and why
The user set the three Robo Portal machines' toughness, starting their numbers pass:

| Machine | HP + shields | Was |
|---|---|---|
| Drone | **30 + 10** | 20 + 10 |
| Observer | **30 + 10** | 40 + 20 |
| Transporter | **50 + 10** | 60 + 40 |

**Drone sight 5 → 6**. The other workers (Agent, Recruit) see 7.

Armour stays 0 for all three.

## Implementation impact
- Six MaxHP/MaxShields values and one SightRange change.

## Verification
- The InfoPanels show the new values. A Drone sees 6 grid units.
