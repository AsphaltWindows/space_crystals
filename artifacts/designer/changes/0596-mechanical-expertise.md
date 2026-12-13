# 0596 — Career Campus: Mechanical Expertise (faster, cheaper Field Engineer work)

- **Date**: 2026-12-13T13:00:00Z
- **Answers**: —
- **Docs**: `factions/gdo/structures/career_campus.md > Mechanical Expertise`, `> Not here`, `> Panel`; `factions/gdo/units/field_engineer.md > Research upgrades`; `systems/mechanics/hp_restoration.md > Archetype: Repair` (rate and cost note); READMEs

## What changed and why
(user) A second Career Campus one-off, **Mechanical Expertise** (user's name): the Field Engineer **builds and repairs faster**. While repairing, its **Space Crystals spend per second stays the same** (user, option a), so a faster repair also **costs less in total**. Also (user): the Rocketman gets nothing at the Career Campus.

## Implementation impact
- Field Engineer construction time (Bunker, First Aid Tent) ×⅔; repair rate ×1.5; repair cost per HP ×⅔ (spend per second unchanged): a full repair costs ⅓ of the target's price instead of ½. All placeholders (+50%).
- Applies at once to sites under construction and repairs under way (designer reading). Other repairers (Recruits etc.) are unaffected.
- Several Engineers on one target still scale linearly.
- Career Campus panel: W Mechanical Expertise. Cost placeholder 150 SC + 4 Supplies, 960 frames.

## Verification
- Before: a Field Engineer repairing a vehicle from 0 to full takes half its build time and spends half its price. After research: two thirds of that time, and the Space Crystals counter drops at the same rate per second as before, ending at a third of the price.
- A Bunker built after the research takes ⅔ of its normal construction time; one under construction when the research completes speeds up from then on.
