# 1147 — Observer: the Drone's movement and shape, flying; 50 Space Crystals + 50 Essence

- **Date**: 2026-12-26T02:05:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/observer.md` (Look; Placeholder stats: Silhouette, SeparationRadius, UnitBaseAttributes, BeaconCapacityCost, Cost); `factions/colonists/structures/robo_portal.md` (Observer line)

## What changed and why
The Observer's numbers pass, after its toughness in 1145. The user set:
- **Movement**: "the same exact movement stats as the drone except flying":
  - ForwardAcceleration 345.6 su/s², OmniDirectionalAcceleration 115.2 su/s², DragRatio 2.4 per second;
  - top speed **192 su/s**, TurnRate **720°/s**;
  - it was 112 su/s top speed, turning 240°/s, an old value never rescaled.
  - Low-Latency Control still adds 20%.
- **Shape**: "same as drone". It is **36 × 36, turned 45° to its facing**, with a corner of the octahedron as its nose (was 32 × 32). SeparationRadius is 44 su (side + 8 su, Q0181; was 40).
- **Cost**: **50 Space Crystals + 50 Essence** (was the designer's 50 + 25 Essence from 1127). Under 1142's interim rule this is charged as 100 Space Crystals.
- **Kept**: BeaconCapacityCost 1; sight and detection 7 (10 with Wideband Sensors).
- **Not given**: the build time stays 20 s (placeholder).

## Implementation impact
- The Observer's movement constants and Silhouette now match the Drone's, in the air domain.
- Its SeparationRadius is 44 su.
- **For the Art Director**: the Observer is 36 × 36, flying corner first like the Drone (it was briefed at 32 × 32).

## Verification
- An Observer keeps pace with a Drone (192 su/s) and turns as fast.
- Its selection diamond matches the Drone's.
