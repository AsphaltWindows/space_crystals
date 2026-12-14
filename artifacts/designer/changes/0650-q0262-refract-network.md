# 0650 — Q0262: entering the Tunnel Network ends Refract; cooldowns run inside

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: Q0262
- **Docs**:
  - `systems/mechanics/refract.md > Rules` (Entering the Tunnel Network ends it)
  - `systems/mechanics/ability_cooldowns.md` (Run off the map too)

## What changed and why
The user (option 3): **entering the Tunnel Network ends a running Refract**, and **ability cooldowns keep running inside the network**. Carrying invisibility through the network would let a unit emerge invisible at any Tunnel; ending it matches the Shadebringer's toggles switching off on entry. Time passing inside lets units wait out cooldowns while sheltered.

## Implementation impact
- **Replaces the current build** (both paused inside): on entering, Refract ends at once; cooldown timers (Refract's and any other) count down while the unit is in the network.
- Stasis remains the only pause for cooldowns.

## Verification
- Refract an Assault Bike, drive it into a Tunnel, bring it straight out: it exits visible.
- Use Refract, enter the network, wait 30 s inside, exit: Refract is ready.
