# 0554 — Damage Ramp: an Attack on the same target keeps the ramp

- **Date**: 2026-12-07T16:30:00-05:00
- **Answers**: Q0236
- **Docs**: `systems/mechanics/damage_ramp.md > Rules` (reset list wording; "Not a reset")

## What changed and why
Already answered by the docs; wording clarified. The ramp resets when the attack **leaves its target** (user, 2026-12-06). An Attack order on the target the attack is already held on doesn't leave it, and its attack sequence runs on (systems/combat.md > Aiming: only a different command interrupts). So **the ramp is kept**; "a new Attack" in the reset list now reads "a new Attack on another target". Re-clicking the target by habit costs nothing.

## Implementation impact
None: matches the Director's working assumption (option 1).

## Verification
- A Demolisher ramped up on a tank; right-click (or A-click) the same tank: the next hit keeps the ramped multiplier.
- Right-click a different enemy: the ramp restarts at ×1 on it.
