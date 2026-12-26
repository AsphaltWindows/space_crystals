# 1142 — Interim: refined costs are charged in Space Crystals until the refineries are designed

- **Date**: 2026-12-26T00:55:00Z
- **Answers**: Q0350
- **Docs**: `factions/colonists/overview.md > ColonistResources` (new "Interim, for testing" paragraph)

## What changed and why
The refineries' attributes aren't designed yet: footprint, input and output sides, combat stats, and the Drone's pick-up time. The user will design them later, and chose **option C** for testing meanwhile: **every Alloys, Essence or Flux cost is charged as the same amount of Space Crystals**.

The one-for-one exchange is a designer reading of "Space Crystals placeholders", matching how refined resources convert. Examples:
- Heavy Portal upgrade: 100 Space Crystals;
- Psion: 200 Space Crystals (from 50 Essence + 150 Flux);
- Carrier: 400 Space Crystals;
- Adaptive Plating level 3: 300 Space Crystals.

The designed costs stay in each doc. They take effect once the refineries exist.

## Implementation impact
- **Partly reverses** "charge these costs now" in 1124, 1127, 1134 and 1135, for now. Each refined amount is added to the Space Crystals cost.
- The refineries are **not** built yet. RF1 waits for their design.
- When the refineries are designed, a later entry will switch the real costs on.

## Verification
- **Heavy Portal upgrade**: a Colonists player with Space Crystals only can upgrade a Bio Portal to a Heavy Portal for 100 Space Crystals.
- **Psion**: costs 200 Space Crystals.
- **Fusion Core**: warps in for 150 Space Crystals (100 + 50).
