# 0499 — Idle units respond to being attacked

- **Date**: 2026-11-28T18:05:00-05:00
- **Answers**: Q0207
- **Docs**: `systems/controls/behaviors.md > BaseAutoTargeting > Responding to attack while idle` (new)

## What changed and why
The user chose option (b). An **idle** unit that takes damage from an enemy its player sees **acquires that attacker**, wherever it stands, even beyond the acquisition reach. Attackers firing from the fog are revealed when they hit.
- It engages like any auto-acquired target: it chases within **IdleLeashDistance** of its IdleOrigin (4 GU), then returns.
- **Already engaged:** if it already has an auto-acquired target, it keeps that target.
- **Attackers it can't hit:** it doesn't respond to an attacker that isn't a ValidTarget for it, for example an aircraft hitting a ground-only unit.

My wording covers the "keeps its current target" and "only a ValidTarget" details. Report it if the build needs them otherwise.

## Implementation impact
- **New:** track each unit's last enemy attacker from attack events, and acquire it in the idle scan when there is no current target.
- **Scope:** idle only. Hold Position, AttackMove and Patrol are unchanged.
- **Recorded games move:** `syndicate_vs_gdo` no longer needs the Guards' AttackMove.

## Verification
1. Shoot idle Guards with Peacekeepers from 290 su. The Guards charge them, chasing up to 4 GU from where they stood.
2. If the Peacekeepers stay out of reach after that, the Guards return.
3. Bomb idle ground-only infantry from the air. They don't move.
