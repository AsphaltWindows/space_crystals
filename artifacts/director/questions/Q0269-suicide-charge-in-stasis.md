# Q0269 — A charger put in stasis: does its suicide charge wait, or is it dropped?

- **Date**: 2026-12-15T02:31:00-05:00
- **Blocking**: no — proceeding on assumption: the charge is dropped with every other order when its unit is put in stasis (`systems/mechanics/stasis.md`, the user's rule), so the Seeker or Sparrow is idle when the stasis ends
- **Docs**: `systems/mechanics/suicide_charge.md > Rules` (its Stasis, disabled line), `systems/mechanics/stasis.md` (its Orders are dropped line), `systems/mechanics/disabled.md`

## Question
When a Seeker or a Sparrow on a Last Resort charge is put in stasis, does its charge wait until the stasis ends, or is it dropped with all its orders?

## Context
I'm implementing Last Resort (0645). The two docs disagree for this one case:
- `systems/mechanics/suicide_charge.md > Rules` says a unit in stasis or disabled can't move, so its charge waits. It is marked as a designer reading.
- `systems/mechanics/stasis.md` says a unit put in stasis drops all its orders, current and queued. That is the user's rule (2026-12-12, Q0253), which replaced an earlier reading that orders resume.

The other cases agree:
- A **disabled** charger keeps its orders (`systems/mechanics/disabled.md`), so its charge waits.
- A **target in stasis** touches none of the charger's orders, and the charger waits because the target can't be affected.

## Options
1. **Dropped**, as every order is (`stasis.md`): the charger is idle when the stasis ends, and the code needs no special case. This is my assumption meanwhile.
2. **Kept**: the charge is an exception to the drop and resumes after the stasis. This is implementable: the stasis code already keeps one thing through stasis, a vehicle's deploy under way, as a process rather than an order.
