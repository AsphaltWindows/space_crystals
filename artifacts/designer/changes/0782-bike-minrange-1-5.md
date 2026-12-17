# 0782 — Assault Bike MinRange 1.5; a moving Bike may hit itself

- **Date**: 2026-12-17T01:20:00Z
- **Answers**: Q0292
- **Docs**: `factions/syndicate/units/assault_bike.md > Placeholder stats` (Mortar: MinRange)

## What changed and why
The MinRange exists so that a **stationary** Bike never hits itself with its own blast. Now that range is measured from the centre, 1 grid unit no longer guarantees that. The user's intent leads to **option B: MinRange 1.5 grid units (96 su)**. At that distance no part of the Bike (about 32 su from its centre at most) can be within the 48 su blast, whatever its facing.

**A moving Bike is not guarded against.** It fires while moving and moves fast, so it can drive into its own blast and take its share. The user accepts this. All Bike values remain provisional.

## Implementation impact
- MinRange changes from 1 to 1.5 grid units.
- Tests should assert that a stationary Bike, firing at any facing, is never hit by its own shell.
- No test should expect a moving Bike to be safe from its own blast.
- Area damage still hits its own firer (no self-immunity rule).

## Verification
- Order a stationary Bike to Attack Ground at 1.5 grid units, in different directions. It is never damaged.
- Order it to fire at a spot closer than 1.5. It refuses, or moves back out, as for any MinRange.
- A Bike that fires while driving toward the impact point can take damage from its own shell.
