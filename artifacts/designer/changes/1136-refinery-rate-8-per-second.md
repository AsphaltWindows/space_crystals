# 1136 — Colonists refineries convert 8 per second

- **Date**: 2026-12-26T00:05:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/economy.md > Refining` (Automatic conversion)
  - `factions/colonists/economy.md > Alloy Furnace`, `> Essence Refinery`, `> Flux Reactor` (Conversion headings)
  - `factions/colonists/structures/exophysics_engine.md > Field Catalysts`

## What changed and why
The user set the refineries' conversion rate to **8 output per second, for every refinery**:
- **Alloy Furnace**: 8 Space Crystals into 8 Alloys per second.
- **Essence Refinery**: 8 Space Crystals into 8 Essence per second.
- **Flux Reactor** (option A): **8 Flux per second**, from 4 Alloys + 4 Essence.

That is about one Drone load (8) per second. **Field Catalysts** (+25%, placeholder) raises it to 10 per second.

## Implementation impact
- Replaces "conversion rate: TBD". A refinery converts continuously at 8 output per second while it has input and room in its output storage.
- Still TBD:
  - input and output storage sizes;
  - sizes, sides, HP and the rest of each refinery's attributes.

## Verification
- An Alloy Furnace with 80 Space Crystals delivered and room to store the output produces 80 Alloys in about 10 s.
- A Flux Reactor with 40 Alloys and 40 Essence produces 80 Flux in about 10 s.
- With Field Catalysts researched, both take about 8 s.
