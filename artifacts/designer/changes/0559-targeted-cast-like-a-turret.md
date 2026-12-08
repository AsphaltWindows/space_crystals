# 0559 — A targeted unit cast works like a turret

- **Date**: 2026-12-07T21:40:00-05:00
- **Answers**: Q0235
- **Docs**: `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast` (Casting and the caster's orders); `factions/colonists/units/shield_battery.md > Energy` (Cast range); `factions/colonists/units/transporter.md > Transport`

## What changed and why
User: for the Transporter and the Shield Battery the cast is **effectively done by a turret**, so:
1. **Castable without changing movement** (target in cast range, or no range: Transport): cast at once, **orders kept** (it keeps driving where it was going).
2. **Out of range**: the cast **interrupts** the orders: without Shift it replaces them; the caster moves into range (as an Attack approaches), casts, then stands.
3. **A newer cast overrides an older cast order**: driving toward a far Overcharge target, then given (without Shift) an Overcharge on a unit already in range: it casts the new one at once and the first order is dropped, so it **stops**.

Designer reading for 3: when the caster's current order is a cast approach, the new non-Shift cast replaces the whole queue (as any non-Shift order does); orders are kept only when what the caster is doing isn't a cast. The cast doesn't turn the hull.

This is option 1 of Q0235 (the working assumption) plus rule 3.

## Implementation impact
- In range / no range: as built (cast at once, orders kept).
- Out of range: as built (approach replaces orders, stands after).
- **New**: a non-Shift targeted cast given while the caster is approaching to cast replaces that order (and the queue), even when the new target is in range; the caster stands after casting.

## Verification
- A Shield Battery driving across the map; Overcharge a unit within 6 GU: it casts and keeps driving to its destination.
- Overcharge a unit 15 GU away: it turns off its route, drives until in range, casts, and stays there.
- While it is driving to that far unit, Overcharge a unit beside it: it casts on the near unit at once and stops; the far unit isn't overcharged.
- A Transporter flying a route Transports a unit: it keeps flying its route.
