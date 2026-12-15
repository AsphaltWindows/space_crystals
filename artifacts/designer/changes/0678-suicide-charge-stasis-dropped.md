# 0678 — A charger put in stasis drops its charge

- **Date**: 2026-12-15T13:55:00-05:00
- **Answers**: Q0269
- **Docs**: `systems/mechanics/suicide_charge.md > Rules` (Stasis, disabled)

## What changed and why
(user, 2026-12-15) A Seeker or Sparrow put in stasis during a Last Resort charge **drops the charge**, along with all its other orders, as every unit in stasis does (`systems/mechanics/stasis.md > Orders are dropped`). When the stasis ends, it is idle. This replaces my earlier reading that the charge waits. The charge is an ordinary order, not a process, so it gets no exception.

The other cases are unchanged:
- A **disabled** charger keeps its orders, so its charge waits.
- A charge against a **target in stasis** waits for the target.

## Implementation impact
None beyond the Director's assumption in Q0269 (option 1). There is no special case.

## Verification
1. Send a Seeker on a Last Resort charge, and put it in stasis with a Shield Battery before it reaches its target.
2. When the stasis ends, the Seeker stands idle and doesn't detonate.
3. Disable a charging Seeker instead: when the disable ends, it resumes the charge.
