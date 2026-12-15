# 0673 — Infantry walk in strides (StrideMovement)

- **Date**: 2026-12-15T00:00:00Z
- **Answers**: —
- **Docs**:
  - `systems/units.md > StrideMovement` (new movement model); `> LightInfantry`, `> HeavyInfantry` (MovementModel); movement model count
  - `systems/combat.md > LocomotionOrientationConstraints[StrideMovement]`
  - Infantry stat blocks (TurnRate placeholder, stride line): GDO Peacekeeper; Syndicate Agent, Guard, Grenadier; Cults Recruit, Militant, Gunner, Disciple; Colonists Legionnaire (Sabre, Rifle), Slinger, Psion. Other infantry (GDO Field Engineer, Rocketman, Drone Operator) follow their base.

## What changed and why
The user wants infantry to move like Brood War's walkers: **real movement in strides**, not constant-speed gliding. New movement model **StrideMovement** for all LightInfantry and HeavyInfantry (Mech keeps TurnRateMovement):
- A repeating **stride cycle** (StrideCycle, seconds) split into equal parts, each covering a share of the cycle's distance (StridePattern); the average is MaxSpeed. **Each infantry type has its own stride** (user).
- **Speed buffs/debuffs change the tempo** (cycle shorter/longer), not the step lengths (user). An effect's doc may instead give a different stride pattern (possibly Cults augmentations; undecided).
- **Start**: from the stride's first step, on the first frame (no acceleration).
- **Stop at once, mid-stride**, final step trimmed so it never overshoots (user).
- **Always walks the curve** when turning: rotate by at most TurnRate, then step along the new facing; no stop-and-turn rule (user).
- Collisions as every ground unit; the rhythm runs on (designer reading).

Placeholders (designer): every infantry type uses a **default stride, 0.5 s cycle, 40/10/40/10%**, until each gets its own (numbers pass / walk animations). **TurnRate 90°/frame at 16 fps (1440°/s)**, was 180 (user open to slowing it a little).

Not decided here: the **start jitter** (random 0–2 frame delay vs random stride phase) and the **simulation rate** — both in Q0267, to follow. The stride is written in seconds so it works at any rate.

## Implementation impact
- Replaces infinite acceleration/deceleration for infantry: positions advance in pulses; the walk animation must sync to the stride phase.
- Turn rate becomes finite (90°/frame): infantry curve slightly into new directions instead of snapping.
- Attack stops for infantry are still instant; Pursuit braking (0672) doesn't apply to them.
- Goldens with infantry movement will change.

## Verification
- An infantry unit walking in a straight line advances in an uneven rhythm (two quick pushes per half-second), averaging its MaxSpeed.
- Under Urgency (+20%), its steps come faster, not longer.
- Ordered to a point, it stops exactly on it, even mid-stride.
- Ordered to reverse direction, it walks a small loop (2 frames of turning) rather than snapping round.
