# 0867 — Damage Ramp counts hits, for the Demolisher and the Lancer alike

- **Date**: 2026-12-22T18:35:00Z
- **Answers**: —
- **Docs**: `systems/mechanics/damage_ramp.md` (Rules, Parameters, Attack speed, Used by); `factions/colonists/units/demolisher.md` (Damage Ramp, Ramp stats); `factions/colonists/units/lancer.md` (intro, AttackAttributes)

## What changed and why
The user made the **Demolisher's ramp work the same way as the Lancer's**: **per uninterrupted hit**. This replaces "by time, not by hit count" (2026-12-06). The user's reason: "per hit is ultimately the same as per second if interruptions reset it."

The **Damage Ramp** mechanic now counts hits:
- the first hit on a target deals the **starting damage**;
- each further hit without a reset deals **one step more**, up to a **cap**;
- a reset happens on any break, as before.

Both units use it again (it corrects 0866's "differs").

Parameters per unit:
- **Lancer**: starts at 1, +1 per hit (user); cap to set.
- **Demolisher**: starting damage, step and cap **to set**. Designer reading: "the same way" means the same per-hit rule with its own values. Its old time-based placeholder (6 per hit rising ×3 to 18 over 5 s, about 10 hits) is superseded.

Consequence: attack-speed effects now also speed up the ramp, since it counts hits.

## Implementation impact
- One per-hit ramp implementation for both units: a hit counter per target, reset on any break, damage = start + step × (hits − 1), capped.
- The Demolisher's ramp values are to set. Until then, a placeholder such as start 6, +1.2 per hit, cap 18 roughly matches its old curve (designer suggestion only).

## Verification
- A Demolisher's damage per hit rises hit by hit on one target and resets when the target leaves its arc.
- A Demolisher under an attack-speed buff reaches its cap sooner.
