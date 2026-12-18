# 0838 — Lancer: a beam that ramps up over time, replacing damage by distance

- **Date**: 2026-12-18T10:50:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/lancer.md` (intro, AttackAttributes); `systems/combat.md` (damage by distance note); `systems/mechanics/damage_by_distance.md` (marked unused); `README.md`

## What changed and why
The user chose a new weapon for the Lancer: a **relatively short-range beam whose damage ramps up the longer it stays on the same target**. This replaces **damage by distance** (3 at Range up to 9 point-blank).

The reasons:
- Getting close for full damage was hard: the Lancer stops at Range like every unit, so on its own it fought at minimum damage.
- The Lancer should be able to compete in light-vehicle skirmishes.

Damage by distance is now used by no unit. Its mechanic doc is kept but marked unused.

**Open:**
- what resets the ramp;
- how far the damage climbs, and how fast.

## Implementation impact
- **Don't build the ramp yet.** Its rules come in a follow-up entry.
- The Lancer's damage-by-distance behaviour is superseded. Until the ramp is set, keep the current placeholder numbers.

## Verification
To follow with the ramp's rules.
