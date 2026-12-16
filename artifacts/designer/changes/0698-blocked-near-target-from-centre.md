# 0698 — Blocked near the target: 3 grid units from the attacker's centre

- **Date**: 2026-12-16T00:56:49Z
- **Answers**: Q0282
- **Docs**: `systems/controls/command_behaviors.md > MovingToObject > Blocked near the target`; `> AttackingObject` (Within 3 grid units of the target)

## What changed and why
The user chose **A**. The 3-grid-unit "blocked near the target" radius for object targets is measured **from the unit's centre to the target's edge**, as Range is (0683). The rule exists so that units blocked behind their own front rank (melee) stop pushing. Measured edge to edge, it also made units with Range 3 count as arrived up to half their width short of their Range and give up, looping with auto-targeting (the Director's eight-Guard test).

## Implementation impact
Replaces the Director's assumption B. A unit with Range ≥ 3 grid units is always in range when it counts as arrived, so it never gives up for being blocked by friends. Melee reach (radius + 8 su) is well under 3 grid units, so melee units still give up behind the front rank, as intended. MovingToLocation's radius (to a point) is not part of this change. The 3 grid units remain a placeholder.

## Verification
Eight Guards in a line attack one target: those wedged behind their neighbours within 3 grid units of it fire from where they stand (or keep waiting in range); none gives up and re-acquires in a loop. Melee units behind a front rank still give up and go idle.
