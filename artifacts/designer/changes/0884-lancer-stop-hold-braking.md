# 0884 — The Lancer brakes on Stop and Hold Position without turning round (corrects 0882's coasting)

- **Date**: 2026-12-22T22:30:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/lancer.md` (Braking on Stop and Hold Position; HoverVehicle note); `systems/units.md > Light vehicle relationships > Speed > Movement numbers`

## What changed and why
**Correction.** 0882 said the Lancer has no brakes and coasts to a stop. That was wrong. DragMovement already says ground hover units **thrust against their motion** to slow down.

**New rule (user, 2026-12-22):** **Stop** and **Hold Position** never make the Lancer **turn around** to brake with its forward thrust. It keeps its facing and brakes with **omnidirectional thrust and drag only**, so it stops slowly, matching the "floaty" braking ordering (0858).

Being revised (user: both are too high):
- the hull **TurnRate**, 45°/frame = 720° per second at the old 16 fps;
- **OmniDirectionalAcceleration**, the 96 su/s² placeholder.

The values follow in a later entry.

## Implementation impact
- On Stop or Hold Position, the Lancer applies counter-thrust from OmniDirectionalAcceleration only, keeps its hull facing, and lets drag help.
- Whether other orders may turn it round to brake is not yet decided. Treat it as unspecified, not as allowed.
- Hull TurnRate and the thrust split will change.

## Verification
A Lancer moving at top speed that is given Stop keeps facing the same way while it slows to a halt. It never spins round.
