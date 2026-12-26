# 1124 — Colonists building costs: amounts; portal upgrades in refined resources only

- **Date**: 2026-12-25T21:40:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/economy.md > Warp In > Constructs List` (table; Resource types paragraph)
  - `factions/colonists/structures/README.md > Portal Upgrade Line` (Costs; old placeholders marked superseded)
  - `factions/colonists/structures/heavy_portal.md`, `star_portal.md` (upgrade cost lines)
  - Warp In lines in `factions/colonists/structures/{exophysics_engine,fusion_core,relay_array,navigation_spire,psionic_amplifier,structural_analyzer}.md` (updated later, 2026-12-25: they still read the old Space Crystals placeholders)

## What changed and why
The user set the amounts for the resource types of 1122. Three changes to it:
- **The portal upgrades cost refined resources only**: **Bio → Heavy: 100 Alloys**, **Heavy → Star: 100 Essence**.
- **The Egress Node (75), Robo Portal (250) and Bio Portal (150) are settled**, not provisional.
- The rest is the designer's proposal, accepted by the user as provisional costs.

| Building | Cost | Status |
|---|---|---|
| Egress Node | 75 Space Crystals | settled |
| Robo Portal | 250 Space Crystals | settled |
| Bio Portal | 150 Space Crystals | settled |
| Alloy Furnace | 100 Space Crystals | provisional |
| Essence Refinery | 100 Space Crystals | provisional |
| Flux Reactor | 150 Space Crystals | provisional |
| Heavy Portal upgrade | **100 Alloys** | user |
| Star Portal upgrade | **100 Essence** | user |
| Exophysics Engine | 100 Space Crystals + 50 Alloys | provisional |
| Structural Analyzer | 100 Space Crystals + 50 Alloys | provisional |
| Relay Array | 75 Space Crystals + 50 Essence | provisional |
| Fusion Core | 100 Space Crystals + 50 Essence | provisional |
| Navigation Spire | 100 Space Crystals + 50 Alloys + 50 Flux | provisional |
| Psionic Amplifier | 100 Space Crystals + 50 Essence + 75 Flux | provisional |

- **Unchanged**:
  - Warp In and upgrade times;
  - the defences (Plasma Turret, Skysling: 150 Space Crystals each, provisional).
- **Value of refined resources**: they convert one for one (1 Space Crystal → 1 Alloy or 1 Essence; 1 Alloy + 1 Essence → 2 Flux). So each is worth a Space Crystal plus the Drone time to refine it.

## Implementation impact
- **Replaces 1122's** "keep the Space Crystals placeholders until amounts are set": charge these costs now.
- **Multi-resource costs**: deduct each resource; the button is unavailable without enough of every one. The cancel refund (75%, rounded down) applies per resource. Cancelling a portal upgrade refunds in full, in its own resource.
- **Portal upgrades**: the Bio Portal's V (Upgrade to Heavy Portal) costs 100 Alloys and no Space Crystals. The Heavy Portal's upgrade to a Star Portal costs 100 Essence.
- **Game flow**: a Colonists player now needs an **Alloy Furnace** feeding Alloys before any vehicle can be built (Heavy Portal), the Exophysics Engine or the Structural Analyzer. They need an **Essence Refinery** before aircraft (Star Portal), the Fusion Core or the Relay Array. Refineries cost Space Crystals only, so they are reachable from the start.

## Verification
- **Upgrade to Heavy Portal**: with 100 Alloys and no Space Crystals, the Bio Portal's upgrade is available, and starting it deducts 100 Alloys.
- **Fusion Core Warp In**: unavailable with 150 Space Crystals and 0 Essence; available with 100 Space Crystals and 50 Essence.
- **Psionic Amplifier**: deducts 100 Space Crystals, 50 Essence and 75 Flux.
