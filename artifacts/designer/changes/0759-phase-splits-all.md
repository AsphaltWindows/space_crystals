# 0759 — Phase splits for every batch-1 infantry weapon

- **Date**: 2026-12-16T22:30:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Phase splits` (table); Aim / Firing / Cooldown / Reload lines of the Militant, Guard, Recruit, Legionnaire (Sabre), Agent, Peacekeeper, Legionnaire (Rifle), Slinger (Rifle), Gunner, Grenadier, Rocketman, Slinger (Missile)

## What changed and why
The user approved the designer's proposed phase splits. They follow each unit's attack-feel description and the user's earlier choices (0754, 0757, 0758). The one change from the proposal: the **Rocketman's Aim was halved** (0.5 → 0.25 s), with that time pushed into Reload. Values are in seconds, all multiples of 1/32 s:

| Unit (cycle) | Aim | Firing | Cooldown | Reload |
|---|---|---|---|---|
| Militant (0.625) | 0.125 | 0.0625 | 0.125 | 0.3125 |
| Guard (0.75) | 0.09375 | 0.0625 | 0.21875 | 0.375 |
| Recruit (0.75) | 0.125 | 0.125 | 0.375 | 0.125 |
| Legionnaire (Sabre) (0.875) | 0.15625 | 0.125 | 0.4375 | 0.15625 |
| Agent (0.875) | 0.09375 | 0.0625 | 0.0625 | 0.65625 |
| Peacekeeper (1) | 0.125 | 0.0625 | 0.125 | 0.6875 |
| Slinger (Missile) (1) | 0.09375 | 0.09375 | 0.125 | 0.6875 |
| Rifle, Legionnaire and Slinger (1.25) | 0.3125 | 0.0625 | 0.4375 | 0.4375 |
| Gunner (1.5) | 0.5625 | 0.0625 | 0.4375 | 0.4375 |
| Grenadier (1.5) | 0.125 | 0.09375 | 0.53125 | 0.75 |
| Rocketman (2.5) | 0.25 | 0.09375 | 0.25 | 1.90625 |

How these match the feel orderings:
- **Microable (Reload share):** Agent 75%, Peacekeeper 69%.
- **Guard:** 50% Reload, with more Cooldown than the Peacekeeper.
- **Clunky (Aim + Cooldown share):** Gunner 67% > Rifle 60% > Guard 42% > Peacekeeper 25%.
- **Melee (Sabre, Recruit):** half Cooldown, the rest even.
- **Rocketman:** about three-quarters of its cycle in Reload.

## Implementation impact
- Replace every batch-1 placeholder phase with these values. In frames at 32 fps, each value × 32 is a whole number; 16 fps can't represent the odd 1/32 values, so this assumes the planned 32 fps switch.
- Augmentation and Inspire still scale the Recruit's (and others') cycles as in `systems/combat.md > AttackSpeed`.
- With this entry, the attack-timing part of the numbers pass for batch 1 is complete.

## Verification
- A Peacekeeper ordered to attack and then immediately to move after each shot can walk for about 0.69 s of each 1 s cycle.
- A Gunner stands still for about 1.06 s of each 1.5 s cycle (Aim, Firing and Cooldown).
- The Slinger (Missile)'s three missiles leave on consecutive frames.
