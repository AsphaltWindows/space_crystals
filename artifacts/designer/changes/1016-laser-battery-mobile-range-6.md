# 1016 — Laser Battery mobile range 6 (replaces 5 from 1015)

- **Date**: 2026-12-24T19:00:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/laser_battery.md > Attack` (Range), `> Placeholder stats` (Range)

## What changed and why
Range is measured from the attacker's centre, and the Laser Battery's nose is 1 grid unit ahead of its centre. So range 5 only reached about 4 past its nose. The user raised the **mobile range to 6**, which reaches about 5 past its nose. **This replaces the 5 in 1015.** The deployed (anti-air and Relay) range stays at 7.

## Implementation impact
Mobile range is 6.

## Verification
- A mobile Laser Battery engages a ground target whose edge is within 6 grid units of its centre.
