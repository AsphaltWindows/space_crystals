# 0495 — Landed aircraft block ground units

- **Date**: 2026-11-28T17:20:00-05:00
- **Answers**: Q0202
- **Docs**: `systems/mechanics/aircraft_landing.md > Landed aircraft (every archetype)`

## What changed and why
The user chose option (b). From the end of its landing to the start of its take-off, a landed aircraft is an **obstacle to ground units**, as a ground unit of its Silhouette would be. It is a ground target while landed, so units shouldn't walk through it.
- Ground units path around it, so a landed aircraft in a narrow pass blocks the pass.
- Units boarding a landed carrier walk to its **edge**.
- While landing or taking off, ground units pass under it as under any aircraft. The landing rule already keeps its spot clear.

## Implementation impact
- **Changed from R1b/R2:** a field-landed aircraft now goes on the ground obstacle layer while landed, and boarding units stop at its edge.
- **On structures:** aircraft landed on structures (Airfield slots, Supply Tower spot, runways) are on top of a building already. No change.

## Verification
1. Land a Supply Chopper in the open and order infantry through its spot. They walk around it.
2. Order them to Enter. They board from its edge.
3. Order it to take off. Units can cross its former spot.
