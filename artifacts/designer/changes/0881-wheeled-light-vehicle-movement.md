# 0881 — Movement numbers for the Assault Bike, Raptor and Seeker

- **Date**: 2026-12-22T21:45:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Light vehicle relationships > Speed > Movement numbers`; `factions/syndicate/units/assault_bike.md`, `factions/gdo/units/raptor.md`, `factions/cults/units/seeker.md` (placeholder stats: FixedTurnRadiusMovement)

## What changed and why
These are the numbers for the user's movement orderings (0858). The designer proposed them, the user sped everything up about 20% ("in both directions"), then raised reverse ("things shouldn't be that much slower going in reverse").

| | Assault Bike | Raptor | Seeker |
|---|---|---|---|
| ForwardMaxSpeed | 384 su/s | 288 su/s | 288 su/s |
| ForwardAcceleration | 960 su/s² (0.4 s) | 360 su/s² (0.8 s) | 288 su/s² (1.0 s) |
| Deceleration (braking) | 1920 su/s² (0.2 s) | 720 su/s² (0.4 s) | 480 su/s² (0.6 s) |
| ReverseMaxSpeed | 160 su/s | 224 su/s | 256 su/s |
| ReverseAcceleration | 2560 su/s² (0.0625 s) | 560 su/s² (0.4 s) | 384 su/s² (about 0.67 s) |

The old values were per frame at 16 fps (e.g. the Bike was 12 su/frame = 192 su/s). All of these are faster than the fastest infantry's 192 su/s (0857).

## Implementation impact
- New FixedTurnRadiusMovement values for the three vehicles.
- **MinimumTurnRadius is unchanged** for now (Bike 128, Raptor 80, Seeker 64 su), pending the user's confirmation.
- The Lancer's top speed (320 su/s, reached in 2 s) is decided, but its thrust split and drag follow in a later entry.

## Verification
From a standstill on open ground:
- the Bike reaches 384 su/s in 0.4 s and stops from it in 0.2 s;
- the Raptor reaches 288 su/s in 0.8 s;
- the Seeker reaches 288 su/s in 1.0 s and reverses at 256 su/s.
