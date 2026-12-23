# 0963 — Every hover unit brakes on Stop and Hold Position without turning round

- **Date**: 2026-12-24T03:30:00Z
- **Answers**: —
- **Docs**: `systems/units.md > DragMovement`, `factions/colonists/units/lancer.md > Braking on Stop and Hold Position`

## What changed and why
The Lancer's rule now applies to **all hover units** ("all hover units use that rule"): every DragMovement unit, ground hover vehicles and hover aircraft alike, brakes on **Stop** or **Hold Position** with **omnidirectional thrust and drag only**. It never turns round to use its forward thrust. Before, this was the Lancer's own rule and open for the others.

Designer arithmetic for the Warden (drag 4 per second, omnidirectional 128): it stops from 160 su/s in about 0.45 s, over about 26 su. Turning round would take 2 s anyway.

## Implementation impact
Stop and Hold Position braking for every DragMovement unit: the Drone, Warden, Observer, Transporter, Hornet, Drone Operator, Phantom, Prism, Supply Chopper and Carrier, as well as the Lancer. Other orders still let the pathing choose the best controls.

## Verification
- Order Stop on any moving hover unit: it keeps its facing and slows to a halt without turning round.
