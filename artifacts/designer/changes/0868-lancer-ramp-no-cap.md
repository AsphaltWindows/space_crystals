# 0868 — The Lancer's ramp has no cap

- **Date**: 2026-12-22T18:45:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/lancer.md` (AttackAttributes); `systems/mechanics/damage_ramp.md` (Parameters); `systems/units.md > Light vehicle relationships > Damage`

## What changed and why
The user decided the Lancer's per-hit ramp (1, 2, 3, …) has **no cap**, "at this point" (it may be revisited). Its damage keeps climbing as long as the beam holds without a break.

Designer note for later review: against a target that can't break the beam, such as a structure or a slow, unturning vehicle, damage grows without limit. At one hit every 0.5 s (placeholder), hit 40 comes after 20 s and does 40.

## Implementation impact
- No cap on the Lancer's hit counter.
- The hit interval is still to set (placeholder 0.5 s).

## Verification
A Lancer holding its beam on a structure deals 1, 2, 3, … per hit (before armour) indefinitely, with no ceiling.
