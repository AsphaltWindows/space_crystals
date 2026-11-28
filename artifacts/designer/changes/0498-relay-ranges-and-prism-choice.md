# 0498 — Relay: ranges centre to centre; each Battery locks onto the nearest Prism that leads to the target

- **Date**: 2026-11-28T17:50:00-05:00
- **Answers**: Q0205
- **Docs**: `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only) > The relay`

## What changed and why
The user chose (1a) and (2b), both as built.
- **Ranges:** the Relay's link ranges, Battery to Prism and Prism to Prism (8 GU each), are measured **centre to centre**, unlike weapon ranges.
- **Prism choice:** each Battery locks onto the **nearest Prism that leads to the target Prism**. A nearer Prism that isn't on a chain to the target is passed over.

## Implementation impact
None. Remove the SRa placeholder marks.

## Verification
- **Range:** a Prism whose centre is 8 GU from a Battery's centre is highlighted. At 8.1 GU it is not.
- **Prism choice:** with a nearer, unconnected Prism and a farther one on the chain, the Battery beams to the farther one.
