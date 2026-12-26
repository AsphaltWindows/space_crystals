# 0024 — The Drone, the Observer and the Transporter fly corner first in the game

- **Date**: 2026-12-26T07:57:28-05:00
- **Answers**: —
- **Assets**: Drone, Observer, Transporter

## What
The sim and the client now give the three Robo Portal machines their corner-first Silhouettes (changes 1146–1149):
- the Drone and the Observer are 36 × 36 squares, and the Transporter a 48 × 48 square;
- each is turned 45° to its facing, so a corner leads. Travelling straight, a 36 su one measures about 51 su along and across, and the 48 su one about 68;
- the diamond turns with the facing. It is the unit's collision body, its click target and its selection outline. Until the models are delivered, the placeholder body is drawn as the diamond.

![A selected Drone heading east, drawn and outlined as a diamond](0024-drone-corner-first-in-game.png)

For the models, under the contract (draft 4): **Front is +X**, so one corner of the square (the octahedron's nose, for the Drone) points along +X. The other three corners of its middle square lie on −X, +Y and −Y. The model stays inside the 36 × 36 (or 48 × 48) square turned that way, with thin parts allowed past it under Drawn Size, as for any unit.

## Action needed
When you model these three, put a corner on +X as described.
