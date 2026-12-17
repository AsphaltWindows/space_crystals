# 0805 — Drone gathering numbers kept for the re-test

- **Date**: 2026-12-17T05:45:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/drone.md > Gathering`

## What changed and why
The user kept the Drone's gathering numbers for the economy re-test:
- carries 8 per trip;
- mines for 0.25 s per crystal (2 s per load);
- drops off in 2 frames;
- one Drone mines a patch at a time.

The only change to the Drone is its new top speed (0799).

## Implementation impact
None beyond 0799. **The economy re-test can now run** (0798, 0800, 0803, 0804). It should cover:
- lone-worker rates for the Recruit (1 s mining), the Agent (192 su/s) and the Drone (192 su/s);
- each faction's income over time to 6:00: GDO plates, the Colonists' Drones, the Cults' One Hall and Two Halls, and the Syndicate expanding to 2–3 Tunnels with its 2nd Tunnel at a Supply station.

## Verification
—
