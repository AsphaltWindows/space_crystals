# Q0351 — The Shield Battery's cabin: where it faces when idle, and a cast whose target leaves range while it turns

- **Date**: 2026-12-26T05:34:18-05:00
- **Blocking**: no. Proceeding on two assumptions: (1) with no cast to aim, the cabin holds whatever facing it has, as a weapon turret with no target does in the build; (2) a cast made on the move whose target leaves the cast range while the cabin is still turning is dropped, with the usual refusal feedback, the way an attack's Aiming is cancelled.
- **Docs**: `systems/mechanics/energy_and_effects.md > Cast source (like a turret)`, `> Targeted unit cast` (Casting and the caster's orders); `factions/colonists/units/shield_battery.md > TurretAttributes - The cabin`, `> Energy`

## Question
1. **Idle facing**: when the Shield Battery has no cast to aim, where does its cabin face? Does it hold its last facing, or turn back to the hull's front?
2. **A target leaving range mid-turn**: a cast given while the target is within range is made on the move. The battery keeps driving its orders while the cabin turns, for up to about 1 s. If the target leaves the cast range during that turn, what happens to the cast?

## Context
The cabin now turns at 180° a second, and Overcharge and the Stasis Shield go off once its forward line crosses the target. The docs say how a cast within range goes off once the cabin faces the target, and how an out-of-range cast is an order that drives into range. They don't cover either point above.

- **Point 1**: a weapon turret with no target holds its facing in the build. The cabin does the same for now.
- **Point 2**: the cabin can take up to 1 s to turn, and the battery keeps moving meanwhile. So either the battery or a moving target can carry the target out of range before the cast goes off. For now the cast is dropped, and the battery carries on with its orders. The player sees the refusal feedback and can cast again.

## Options
**Point 1**
- **(a) Hold its facing** (the build's choice). The cabin points wherever it last cast.
- **(b) Return to the hull's front** at 180°/s once nothing is left to aim at. The cost is small (a rest facing for the cabin).

**Point 2**
- **(a) Drop the cast** (the build's choice). The battery keeps its orders, and the player recasts.
- **(b) Keep the cast waiting** while the target is out of range. It goes off if the target comes back into range and the cabin faces it, and it is dropped only on a new cast, a stop or the target's death. The battery's orders are still kept.
- **(c) Turn it into a cast order**: the battery drops its orders, drives back into range, and casts, as an out-of-range cast does. This changes the battery's movement, which "made on the move" was meant to avoid.
