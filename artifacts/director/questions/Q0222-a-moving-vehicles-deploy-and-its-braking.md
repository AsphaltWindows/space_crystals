# Q0222 — A moving vehicle's Deploy: do its frames run while it brakes?

- **Date**: 2026-11-29T07:57:19-05:00
- **Blocking**: no — proceeding on option 1, as built: the frames run from the order while a vehicle with momentum brakes to a stop, driving nowhere and attacking nothing meanwhile
- **Docs**: `systems/mechanics/modes.md > Archetype: Deploy (an order)`

## Question
When a moving vehicle (the Artillery Rig, the Laser Battery) is given Deploy without Shift, do the deploy's frames run while it brakes to a stop? Or does the switch start only once it has stopped?

## Context
The doc has a Deploy without Shift start at once, and a switching unit neither moves nor attacks. A vehicle with momentum can't stop at once, so both can't hold literally.

As built (`crates/sim/src/vehicle_deploy.rs`, its module docs), the frames start in the order's tick. The vehicle brakes meanwhile, as at any order that stops it. M6's new soak check of deploying units found this: it now allows that braking and nothing else.

## Options
1. **As built:** the frames run while it brakes. It coasts at most its braking distance, then stands. No change.
2. **The switch starts once it has stopped:** the deploy takes its braking time longer. The frames start in the tick its momentum reaches zero. A small sim change, and the soak check becomes strict.
