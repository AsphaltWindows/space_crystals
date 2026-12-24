# 1005 — Suppress: drain toggles can be switched off (replaces 1004's point 2)

- **Date**: 2026-12-24T16:20:00Z
- **Answers**: Q0337 (corrects 1004)
- **Docs**: `factions/cults/units/prayer_mobile.md > Abilities` (Suppress: Three edge cases), `systems/mechanics/energy_and_effects.md > Timed effects`, `> Drain toggle`

## What changed and why
The user changed point 2 to **A**. Q0337 is now **1 A, 2 A, 3 A**, which is all as built: a suppressed unit **can switch a drain toggle off**, but not on. **This replaces 1004's "toggles frozen".**

## Implementation impact
None. Keep today's behaviour (off allowed, on refused). Ignore the change requested in 1004.

## Verification
- A suppressed Shadebringer can switch Sludge off, but pressing it again to switch it on is refused until Suppress ends.
