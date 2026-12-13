# 0583 — Every unit ability is Shift-queueable by default; Shift on the others uses them at once

- **Date**: 2026-12-12T17:00:00Z
- **Answers**: Q0252 (completes the answer begun in 0581)
- **Docs**: `systems/mechanics/energy_and_effects.md > Queueing` (rewritten)

## What changed and why
User chose (a):
- **Every unit ability is Shift-queueable unless its doc says otherwise.** This covers instant casts, targeted direction, area and unit casts, and channels.
- The abilities that are not queueable keep that in their docs: mode switches and drain toggles (Weapon Conversion, Riot Shield, Sludge, Cover) and the Laser Battery's Amplify. **Shift on these uses them at once**, as without Shift, and the queue is untouched (as "holding Shift changes nothing" already said for mode switches).
- Rationale: planned sequences (move, then cast) are as useful for every caster as for the Psion; the exceptions are instant switches, where queueing means nothing.

## Implementation impact
- **Newly queueable**: Inspire and Suppress (Prayer-mobile), Shroud (Disciple; a queued channel runs until it ends, then the next step), Overcharge and Stasis Shield (Shield Battery). Mirage, Transport and the Psion's abilities were already queueable.
- A queued step is used when its turn comes if there is enough energy or its cooldown is ready (and a targeted cast's target is still valid), paying then; otherwise it is dropped with the refusal feedback.
- Shift on Convert, Riot Shield, Sludge, Cover or Amplify: used at once (the Director's built behaviour for non-queueable casts, now confirmed as the rule).
- **Designer reading**: buildings have no order queue (e.g. the Shrine's casts): Shift changes nothing.

## Verification
- Shield Battery: Shift: Move A, Overcharge a unit near A. It drives to A, then casts.
- Prayer-mobile: Shift: Move, Suppress a point. It aims and casts on arrival.
- Legionnaire: Shift + R converts at once, and its queued moves are untouched.
- A queued cast without enough energy when its turn comes is dropped with the refusal feedback.
