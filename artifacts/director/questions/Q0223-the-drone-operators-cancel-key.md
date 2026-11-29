# Q0223 — The Drone Operator's cancel: which key, and is it shown?

- **Date**: 2026-11-29T08:38:57-05:00
- **Blocking**: no. Proceeding on V: Cancel Purchase, shown while a Build Drone is under way, as on the Twister.
- **Docs**: `factions/gdo/units/drone_operator.md > Placeholder stats`, `factions/gdo/units/twister.md > Placeholder stats`, `systems/mechanics/spawned_objects.md > Stock and purchase`

## Question
Which key cancels the Drone Operator's Build Drone, and is it shown only while a build is under way?

## Context
0504 makes a carrier's purchases a production queue: a cancel refunds the last one. It names the Twister's key, V: Cancel Purchase, shown while a purchase is queued. It says the Drone Operator's Build Drone follows the same rules.

The Drone Operator's doc names F (Build Drone) and R (Launch Drone), but no cancel key. Without one its player can't cancel a build, although the rules allow it.

## Options
1. **V: Cancel Purchase**, shown while a build is under way, as on the Twister. This is what is being built.
2. **Another key,** or a different name (for example "Cancel Build"). A one-line client change.
3. **No cancel key:** the refund applies only when the Operator dies. The client's V is then removed.
