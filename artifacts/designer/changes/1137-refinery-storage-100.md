# 1137 — Colonists refineries: storage 100 in, 100 out

- **Date**: 2026-12-26T00:15:00Z
- **Answers**: —
- **Docs**: `factions/colonists/economy.md > Refining` (Storage); the three refineries' attribute lines

## What changed and why
The user set each refinery's storage:
- **100 input, 100 output** for every refinery;
- the **Flux Reactor holds 100 of each input**: 100 Alloys and 100 Essence in separate stores, with 100 Flux out.

At 8 per second (1136):
- a full input store lasts 12.5 s;
- the Flux Reactor's two full stores make 200 Flux, which takes 25 s and fills its output store twice over;
- an empty output store fills in 12.5 s.

## Implementation impact
- MaxInputStorage 100 (per input for the Flux Reactor), MaxOutputStorage 100.
- The existing full-store rules apply:
  - output full pauses conversion;
  - input full makes arriving Drones wait, with a notification.
- **Still TBD**: each refinery's size, sides, HP, shields, armour, sight and panel.

## Verification
- An Alloy Furnace accepts deliveries until it holds 100 Space Crystals. The next Drone waits, and a notification appears.
- With nobody collecting, it stops converting once 100 Alloys are stored.
