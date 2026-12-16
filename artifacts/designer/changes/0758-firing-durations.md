# 0758 — Firing durations: 0.0625 s for ranged weapons; 0.094 s for missiles and grenades

- **Date**: 2026-12-16T22:05:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Phase splits`; FiringDuration lines of the Peacekeeper, Agent, Guard, Militant, Legionnaire (Rifle) and Slinger (Rifle); timing notes of the Rocketman and Grenadier; `factions/colonists/units/slinger_missile.md` (Firing, HitInterval)

## What changed and why
The user set the Firing phase lengths:
- **Ranged weapons: 0.0625 s** (1/16 s, the minimum). This covers the Peacekeeper, Agent, Guard, Militant, Rifle (Legionnaire, Slinger) and Gunner (0757). For instant-hit weapons, Firing only sets the window that can't be interrupted.
- **Slinger (Missile), Grenadier, Rocketman: 0.094 s** (3/32 s).
- **Melee** (Sabre, Recruit): unchanged; the even split from 0754 still applies.

**Slinger (Missile) salvo**: with 3 deliveries, the last at the end of Firing, and the 1-frame lead-in (`systems/mechanics/multi_hit_attacks.md`), 3/32 s at 32 fps puts the missiles **1/32 s apart**: they leave in quick succession. At 16 fps, 3/32 s can't hold three deliveries, so this assumes the planned switch to 32 fps.

## Implementation impact

| Firing | Frames at 16 fps | Frames at 32 fps |
|---|---|---|
| 0.0625 s | 1 | 2 |
| 0.094 s | (rounds to 2) | 3 |

- The Slinger (Missile) HitInterval becomes 1 frame at 32 fps.
- The cycles are unchanged (0745–0753). The other phases are still to set per unit.

## Verification
- Phase timings in the debug view match these values at 32 fps.
- A Slinger (Missile) salvo's three missiles launch on three consecutive frames.
