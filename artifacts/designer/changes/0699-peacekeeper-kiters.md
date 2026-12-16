# 0699 — Infantry orderings: who kites the Peacekeeper; Guard range raised

- **Date**: 2026-12-16T02:06:42Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships` (Speed; new Kiters of the Peacekeeper); `factions/syndicate/units/guard.md` (intro, Range); `factions/colonists/units/legionnaire_rifle.md` (Range); `factions/colonists/units/slinger_missile.md` (attack); `factions/gdo/units/peacekeeper.md` (Range)

## What changed and why
Following the Rocketman's role as GDO's answer to kiting (0692), the user named the infantry that can kite the Peacekeeper. The **Rifle Legionnaire, the Slinger and the Guard** are each **faster and longer-ranged than the Peacekeeper**. The **Rocketman out-ranges all three**.

The **Guard's range goes above the Peacekeeper's**, because otherwise "Syndicate anti air just seems way too weak" (the Guard is Syndicate's basic ground-and-air infantry). This **replaces** "tougher than the Peacekeeper but with shorter range" (2026-11-24).

## Implementation impact
These are orderings; numbers are chosen in the numbers pass. The current placeholder values **don't yet follow them**:
- Guard Range 3 < Peacekeeper 4.
- Rifle Legionnaire and Slinger Range 4 = Peacekeeper 4.

The docs mark these as to be retuned. No code change is required until values are set, though the Director may hold off on balance work that relies on the old Guard-shorter ordering. Speeds already fit: Legionnaire 5 and Slinger 4.5 against the Peacekeeper's 4, and the Guard is 5.

## Verification
Once numbers are set: a Peacekeeper attacking a Guard, Rifle Legionnaire or Slinger that keeps backing off and firing never closes to its own range. A Rocketman out-ranges each of them.
