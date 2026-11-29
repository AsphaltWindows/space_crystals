# 0515 — Inspire's attack speed applies to all infantry, including borrowed attacks

- **Date**: 2026-11-29T12:30:00-05:00
- **Answers**: Q0221
- **Docs**: `factions/cults/units/prayer_mobile.md > Energy` (Inspire, Who) and `> Placeholder stats`

## What changed and why
The user widened Inspire's **×1.25 attack speed** from Recruits only to **every own infantry unit**: Recruits, Militants, Gunners and Disciples. Illusions are included as copies of Disciples (my reading). The bonus applies to **whatever attack the unit fires**, including the Militant's attack that a Recruit borrows inside a Garrison or Bastion. Movement speed is unchanged: all infantry already got it.

**Not changed:** augmentations still don't change a Recruit's borrowed attack (Q0115). Raised with the user; it stands unless they decide otherwise.

## Implementation impact
- **Changes:** the attack-speed factor goes to every infantry type in the cast, and to an occupant's borrowed attack while the buff lasts.
- **Combat math:** follows systems/combat.md > AttackSpeed. Augmentations add, Inspire multiplies, and the result is rounded once to frames.
- **Inside buildings:** units already inside a building are still not reached by a cast. They aren't in its area.

## Verification
1. Inspire a group of Militants. Their attack cycle drops from base to base ÷ 1.25.
2. An inspired Recruit entering a Garrison fires the Militant attack ×1.25 faster until the buff ends.
