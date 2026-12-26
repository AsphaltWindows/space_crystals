# 1154 — A cast source with a turn rate: returns to the front at rest; a target leaving range mid-turn turns the cast into an order

- **Date**: 2026-12-26T04:15:00Z
- **Answers**: Q0351
- **Docs**: `systems/mechanics/energy_and_effects.md > Cast source (like a turret)` (A cast source with a turn rate: two new sub-bullets) and `> Targeted unit cast > Casting and the caster's orders` (Castable without changing its movement); `factions/colonists/units/shield_battery.md > TurretAttributes - The cabin`

## What changed and why
The user answered both points, against the build's assumptions on each.

**1. At rest (option b).** With no cast left to aim, the cast source **turns back to face the caster's front**, at its turn rate. The Shield Battery's cabin returns to the hull's front at 180°/s. Weapon turrets keep their last facing; this applies only to cast sources.

**2. The target leaves the cast range while the cast source is turning (option c).** The cast **becomes an order**, as an out-of-range cast is. It **replaces the caster's orders**:
- the caster drives until the target is back in range;
- the cast source finishes turning and the cast goes off;
- the caster then **stands**.

Designer readings:
- the replaced orders are dropped, not resumed, as with any order given without Shift;
- both rules apply to every cast source with a turn rate. So far that is only the Shield Battery's cabin.

## Implementation impact
- **Replaces the build's two assumptions**: the cabin holding its facing, and the cast being dropped with refusal feedback.
- **Idle cabin**: when the cabin has no cast to aim, it rotates to the hull's front.
- **Cast on the move**: while the cabin turns, a target leaving the cast range (by the battery's movement or its own) converts the pending cast into a cast order, with the usual approach-then-cast behaviour, ending in a stand.
- **Not changed**: a new cast still overrides an earlier cast order, and Shift-queued casts are still queued steps.
- No asset impact.

## Verification
- **Returning to the front**: have a Shield Battery cast Overcharge on a unit behind it. After the cast, its cabin swings back to face forward.
- **Target leaving range**:
  1. Order a Shield Battery to move away from an own unit at the edge of the cast range.
  2. At once, cast on that unit while the cabin faces the other way.
  3. When the unit drops out of range before the cabin faces it, the battery abandons its move, drives back into range, casts, and stands.
- **Normal case**: a cast whose target stays in range still goes off on the move, and the battery keeps its move order.
