# 0620 — Relay: Battery-to-Prism uses the deployed weapon Range; Precision Collimators is Prism-to-Prism only

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/units/laser_battery.md > Relay` (Giving the order, The relay), Placeholder stats (Range, Relay), Research upgrades
  - `factions/syndicate/structures/optics_lab.md > Research > Precision Collimators`
  - `factions/syndicate/units/prism.md` (pointer)

## What changed and why
The user:
- **Battery to Prism is no longer a separate range**: a deployed Laser Battery relays to a Prism within its **anti-air (deployed) weapon's Range** (placeholder 8 grid units, unchanged value). Measured **as that weapon's range, edge to edge** (designer reading), replacing the centre-to-centre rule (Q0205/0498) for this link. Prism to Prism stays centre to centre.
- **Precision Collimators raises Prism-to-Prism only** (8 → 9). Replaces 0619's designer reading (both link ranges).

## Implementation impact
- Relay highlighting, locking onto the nearest Prism, and chain-break/reroute checks use the deployed Battery's weapon Range, edge to edge, for the first link; anything that changes that Range changes the link.
- Precision Collimators no longer affects the Battery's first link.

## Verification
- A Prism whose shape is within 8 grid units (gap between shapes) of a deployed Battery is highlighted by Relay, even if their centres are a bit over 8 apart.
- After Precision Collimators, two Prisms 9 grid units apart centre to centre chain; a Prism 9 grid units (gap) from a Battery is still out of its reach.
