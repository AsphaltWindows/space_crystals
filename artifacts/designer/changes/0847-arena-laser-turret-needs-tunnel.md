# 0847 — Arena: the Laser Turret needs a Tunnel, as in a game

- **Date**: 2026-12-22T11:55:00Z
- **Answers**: —
- **Docs**: `core/arena.md > Setup > What can be placed` (complete and working)

## What changed and why
**This replaces Q0299 point 2 (0817), "structures that need a parent Tunnel work without one".** Syndicate structures that need a parent Tunnel now need one in the Arena too. The Laser Turret fires only while a placed Tunnel of its side encloses it, as in a game.

This follows the user's choice in 0846 to keep the Arena faithful to the game for Tunnel rules.

The GDO's power exemption is unchanged: structures are still powered without a power plant.

## Implementation impact
- Drop the Arena's parent-Tunnel exemption.
- A Laser Turret placed outside every Tunnel Area of its side doesn't fire. The setup may flag it, as with expansions.

## Verification
1. In the Arena, a Laser Turret with no Tunnel doesn't fire in the fight.
2. Add a Tunnel whose area encloses it. Now it fires.
