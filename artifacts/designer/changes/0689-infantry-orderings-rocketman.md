# 0689 — Infantry relationships (orderings): the Rocketman, and a slower Gunner

- **Date**: 2026-12-15T17:45:00-05:00
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships` (new section); `factions/gdo/units/rocketman.md` (Placeholder stats); `factions/cults/units/gunner.md` (MaxSpeed); `factions/syndicate/units/grenadier.md` (ProjectileSpeed)

## What changed and why
(user, 2026-12-15) The numbers pass has started with a first batch: the **basic and tier 1 / 1.5 infantry, plus the workers**. The user sets **orderings** first, and numbers are then chosen to fit them. A new section, `systems/units.md > Infantry relationships`, collects the settled orderings and the considerations the user wants kept in mind:
- early engagements must be balanced;
- small units are stronger in large fights;
- costs aren't compared across factions;
- faster-and-longer-ranged is a hard counter;
- Colonists Shields give a big small-fight advantage.

Settled so far:

| Attribute | Ordering |
|---|---|
| Speed | **Rocketman and Gunner tied as the slowest infantry**; heavy infantry faster than light, as a rule (0688) |
| Range | **Rocketman longest** in the batch |
| Projectile speed | **Rocketman's missile among the slowest projectiles**; grenades about as slow, maybe slower, with the Grenadier moving faster instead |
| Toughness | **Rocketman frailer than the Peacekeeper** |

## Implementation impact
- **Gunner MaxSpeed 4 → 3 su/frame** (designer placeholder), to tie with the Rocketman as the user's ordering requires.
- No other value changes. The Rocketman's current placeholders already fit: 0.75 GU/s, Range 6, missile 16 su/frame against the grenade's 8, 45 HP against the Peacekeeper's 50.
- **Art Director**: the Rocketman and the Gunner are the slowest walkers. Their gear may look heavy and cumbersome. Their speeds are still placeholders (0687), so don't time animations to them.

## Verification
- A Gunner walks at the Rocketman's pace, slower than a Militant or a Recruit.
