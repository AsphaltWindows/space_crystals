# 0522 — Attack upgrades, like armour, apply once per damage instance

- **Date**: 2026-11-29T14:10:00-05:00
- **Answers**: —
- **Docs**: `systems/combat.md > Multi-hit attacks` (Each delivery is its own damage event)

## What changed and why
The user added this to 0521. **Armour applies once to every instance of damage**, and so do **attack upgrades**: a research damage bonus of +N per level is added to each hit. A 3-hit salvo gains 3 × N per cycle and loses armour three times. Many small hits are therefore weak against heavy armour but gain the most from attack upgrades.

## Implementation impact
When attack upgrades are built, add the bonus per delivery, not per cycle. This is the same for single-hit attacks, where one instance gets one bonus.

## Verification
A HitCount 3 attack with 10 damage per hit and a +1 upgrade, against PointArmor 2, deals 3 × (11 − 2) = 27 per cycle.
