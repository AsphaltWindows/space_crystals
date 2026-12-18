# 0839 — Lancer: any break in the beam resets the ramp

- **Date**: 2026-12-18T11:05:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/lancer.md` (intro, AttackAttributes)

## What changed and why
The user decided that **a brief break resets the ramp** from 0838. The beam's damage drops back to its starting value whenever the beam stops being on its target. There is no decay. Holding the beam steady while sliding is the Lancer's skill.

**What counts as a break** (designer reading):
- switching to another target;
- the target leaving Range, the 30° turret arc or the Lancer's vision;
- the Lancer stopping its attack (another order, or being disabled);
- the target dying.

How far and how fast the damage climbs are **numbers for later** (user).

## Implementation impact
- The ramp keeps a per-Lancer count of consecutive hits on the current target. Any of the breaks above resets it.
- Still don't build the ramp until its numbers are set. Until then the Lancer keeps its current placeholder numbers.

## Verification
To complete with the numbers. Expected behaviour:
- A Lancer that keeps its target inside its arc and Range deals more per hit over time.
- If the target slips out of the arc for even one hit, the next hit is back at the starting damage.
