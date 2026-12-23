# 0920 — Shadebringer: concept, lore and look

- **Date**: 2026-12-23T18:00:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/shadebringer.md` (new **Concept** and **Look** paragraphs under the intro)

## What changed and why
The user described the Shadebringer at the start of its numbers pass, mainly for the Art Director:
- **Concept**: a low-to-the-ground, stealth-oriented combat support vehicle. It leaves sludge or smoke in its wake, and uses Refract to reposition or get away.
- **Lore**: it covers and ensures getaways, and sets up clandestine field operations.
- **Look**:
  - low and stealthy, **not like a regular truck**;
  - 2 front wheels and 4 back wheels ("maybe");
  - two large cylindrical chemical canisters on top of the body behind the cab, which don't show the tank level;
  - an enclosed cab with **no canopy**, covered like a B-52 bomber's nose (designer reading: windows set into the body's skin);
  - sludge and smoke come out near the rear;
  - a satisfying death animation in which the chemicals explode.

## Implementation impact
- **Death explosion**: the user decided it is **animation only**. It does no damage and leaves no sludge or smoke, so there is no gameplay change.
- **Art**: a new brief for the Art Director. The canisters don't need states for the tank level.
- How the trails are laid and drained comes in a separate entry.

## Verification
- When a Shadebringer is destroyed, its canisters explode visibly. Nearby units take no damage, and no sludge or smoke appears where it died.
