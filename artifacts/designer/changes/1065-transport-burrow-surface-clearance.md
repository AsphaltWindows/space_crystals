# 1065 — Transport burrow and surface: what the length ahead must be clear of

- **Date**: 2026-12-25T08:25:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/units/subterranean_transport.md`: `> Burrowing and surfacing drive it forward one length` ("What the length ahead must be clear of"); `> Surface (ability)`; `> Entering the Tunnel Network loaded` (two clauses)
  - `systems/units.md > Underground Collision > Reserved while surfacing` (Transport note)

## What changed and why
This settles the case 1064 left open. The user chose **option A**, the designer's proposal, which follows the geometry: the drill bit goes in first and comes out first.
- **Burrow**: the part still above ground never leaves its starting spot, so the length ahead is crossed underground.
  - It needs only **drillable ground for one length ahead** (`core/map.md > Drillable`).
  - Buildings and units on the surface ahead don't matter; it passes beneath them.
  - If that ground isn't all drillable, Burrow isn't available there.
- **Surface**: it rises onto the spot one length ahead.
  - The existing Surface checks apply to **that end spot**: no building, ground passable for a tracked vehicle, and no above-ground unit overlapping.
  - The reservation (`systems/units.md > Reserved while surfacing`) also covers the end spot, not where it is underground.

Option B, requiring the whole strip clear on the surface for both orders, was not taken.

## Implementation impact
- **Burrow availability**: the check is that the footprint one length ahead is on drillable tiles. Surface obstacles ahead are ignored.
- **Surface availability and reservation**: these move from the current footprint to the footprint one length ahead along its heading.
- **Surfacing to enter a Tunnel**: an Enter on a burrowed Transport surfaces it from where it is, ending one length ahead. Where that end spot fails the checks, it drives on underground towards the Tunnel and surfaces at the first spot on the way whose end spot passes (Q0217, adjusted).
- **Visibility**: unchanged. It is visible and targetable on the surface from the start of surfacing and until burrowing completes, at its moving position.

## Verification
- **Burrowing beside a building**: park a Transport nose-first one tile short of a building and Burrow. It dips under and ends burrowed partly beneath the building.
- **Undrillable ground**: facing undrillable ground within one length, Burrow is refused.
- **Surface spot ahead**: with a burrowed Transport under open ground but a building one length ahead, Surface is refused. Turned to face open ground, Surface works and it comes up one length ahead.
- **Reservation**: while it surfaces, other ground units can't move onto the end spot.
