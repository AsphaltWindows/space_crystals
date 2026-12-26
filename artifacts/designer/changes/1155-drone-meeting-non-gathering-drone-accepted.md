# 1155 — Corner-first Drones going round a non-gathering Drone: accepted as it is

- **Date**: 2026-12-26T04:30:00Z
- **Answers**: Q0352
- **Docs**: `factions/colonists/units/drone.md > Gathering Drones pass through each other` (new sub-bullet "Meeting a Drone that isn't gathering")

## What changed and why
The user chose **option a**: accept the behaviour as it is. No rule changes:
- no push exception for hover vehicles;
- no local avoidance;
- no wider pass-through between own Drones.

A Drone meeting a Drone that isn't gathering follows the ordinary contact rules. Because it flies corner first (1146), going round such a Drone costs it most of its pace, as the Director measured.

An **enemy Drone parked in a mining strip is a fair nuisance**, for the player to deal with. Mining at saturation is unaffected, since gathering Drones pass through each other.

The doc now records the accepted behaviour and the measured figures:
- one gatherer: 3 to 6 loads a minute round an enemy Drone parked in its strip, against 12 with nothing in the way;
- a Drone on a Move through a miner may shove it or fail to get past.

## Implementation impact
- **No behaviour change.** The build's current contact handling stands.
- The three set-aside tests can be rewritten to the measured numbers, as the Director proposed under (a).
- No asset impact.

## Verification
- Gathering at saturation still meets the Colonists' income targets.
- A Drone going round an enemy Drone parked in its strip slows but keeps delivering, at about the measured rate.
