# 1148 — Transporter: corner first; 160 su/s with the Drone's floatiness; turns 360°/s; 50 Space Crystals + 100 Essence

- **Date**: 2026-12-26T02:20:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/transporter.md` (Look; Placeholder stats: Silhouette, UnitBaseAttributes, Cost); `factions/colonists/structures/robo_portal.md` (Transporter line)

## What changed and why
The Transporter's numbers pass, after its toughness in 1145. The user set:
- **Shape**: **corner first**, like the Drone and Observer, with a corner of the octahedron as its nose. The size stays **48 × 48**, larger than theirs because of the generator around the frame. Travelling straight it is about 68 su across.
- **Movement**: **top speed 160 su/s**, slower than the Drone's 192, with **basically the same floatiness**:
  - the Drone's DragRatio, 2.4 per second;
  - its 3 : 1 thrust split, scaled to the lower speed (designer arithmetic): ForwardAcceleration **288 su/s²**, OmniDirectionalAcceleration **96 su/s²**;
  - it was 128 su/s, in old per-frame values.
- **TurnRate 360°/s**, half the Drone's (was 192°/s).
- **Cost**: **50 Space Crystals + 100 Essence** (was the designer's 75 + 50 from 1127). Under 1142's interim rule this is charged as 150 Space Crystals.
- **Not changed**:
  - sight 8, Beacon Capacity 2, build time 25 s;
  - energy (200 max, starts at 50, regenerates 0.75/s) and Transport (25 energy × Beacon Capacity, 1 s delay).

## Implementation impact
- New Silhouette orientation (a diamond) and per-second movement constants.
- **For the Art Director**: the Transporter flies corner first, 48 × 48.

## Verification
- A Transporter travels at 160 su/s, a little behind a Drone.
- It turns a half-circle in 0.5 s.
- It drifts to a stop in about 1 s, as a Drone does.
