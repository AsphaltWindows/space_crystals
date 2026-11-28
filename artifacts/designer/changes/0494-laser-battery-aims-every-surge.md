# 0494 — Laser Battery: it aims before every surge, inside the interval, and starts full

- **Date**: 2026-11-28T17:10:00-05:00
- **Answers**: Q0201
- **Docs**: `factions/syndicate/units/laser_battery.md > Attack: constant beam with surges`, `> Placeholder stats`

## What changed and why
The user's decisions:
- **Point 1 (b).** Each surge is **one attack of the normal cycle**, and Aim + Firing + Cooldown + Reload equals the 16-frame surge interval. The aim is **part of the delay between surges, not added to it**, so it is kept very short. The beam stays drawn between surges while the target is held.
- **Point 2 (b).** A new target is aimed at like any attack. Because the aim is inside the cycle, the first surge at the new target comes one normal cycle, 16 frames, after the last surge at the old one, plus any turret turn needed.
- **Point 3 (a), as built.** A newly produced Battery starts **full**.

## Implementation impact
- **Replaced** (SLa's "aim once on engaging, then surges every 16 frames"): AimDuration 8 → **2 frames**, and the cycle is Aim 2 + Firing 2 + Cooldown 2 + Reload 10 = 16 frames. The phase split is a designer placeholder.
- **Unchanged:** the surge spacing stays 16 frames, and the battery arithmetic (a normal surge draws twice one interval's charge) is unchanged.
- **Interrupting:** the Aiming phase is interruptible as for every weapon.
- AttackSpeed effects scale the whole cycle (systems/combat.md > AttackSpeed). None apply to the Syndicate today.

## Verification
1. Held on one target, surges come every 16 frames.
2. Kill the target with another enemy in the arc. The next surge comes 16 frames after the last.
3. A freshly built Battery shows 100/100 and fires full surges at once.
