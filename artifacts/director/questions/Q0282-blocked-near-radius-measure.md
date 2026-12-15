# Q0282 — Blocked near the target: are its 3 grid units measured from the attacker's centre, as Range now is?

- **Date**: 2026-12-15T23:23:31Z
- **Blocking**: no — proceeding on assumption: B, edge to edge as built (like Proximity), the radius unchanged by 0683.
- **Docs**: `systems/controls/command_behaviors.md > MovingToObject > Blocked near the target`, `> AttackingObject > Blocked by its own side`; `systems/combat.md > Range Measurement`

## Question
An attacker blocked by units that aren't moving, within **3 grid units** of its target, counts as arrived, and gives up the target if it isn't in weapon range there. With Range measured from the attacker's centre (0683), should those 3 grid units also run from the attacker's centre to the target's edge, or stay edge to edge?

## Context
Implementing 0683 (M18-R1). The code measures the 3 grid units edge to edge, as before. Before 0683 a unit with Range 3 grid units (the Guard, Range 3, 36 su across) blocked within the radius was always in Range. Now it can count as arrived up to its half-width (18 su) short of its Range and give up the Attack. In a test, eight Guards in a line 36 su apart attack a target: the fifth, wedged behind its neighbours at a 191 su gap (209 su from its centre, Range 192), gives up, is idle, re-acquires the target by auto-targeting and gives up again. Units with Range above 3 grid units aren't affected; melee units behind the front rank give up as the rule intends.

## Options
- **A**: from the attacker's centre to the target's edge, as Range. A unit with Range of 3 grid units or more is always in Range when it counts as arrived; only units with a shorter Range (melee) give up behind the front rank.
- **B (proceeding)**: edge to edge, unchanged (an order's reach, like Proximity). A unit whose Range is about 3 grid units can count as arrived out of Range and give up behind its friends.
