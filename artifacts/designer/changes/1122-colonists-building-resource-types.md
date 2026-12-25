# 1122 — Colonists buildings: which resources each costs (amounts to set)

- **Date**: 2026-12-25T21:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/economy.md > Warp In > Constructs List` (table cells; new "Resource types" paragraph)
  - `factions/colonists/structures/README.md > Portal Upgrade Line` (Resource types)
  - `factions/colonists/structures/heavy_portal.md`, `star_portal.md` (upgrade cost lines)

## What changed and why
The user set **which resources** each Colonists building costs, following the Tech Model's principle that advanced buildings cost refined resources:

| Building | Resources |
|---|---|
| Beacon | a Drone (deploys into it) |
| Egress Node, Alloy Furnace, Essence Refinery, Flux Reactor, Robo Portal, Bio Portal | Space Crystals |
| Heavy Portal (upgrade) | Space Crystals + **Alloys** |
| Star Portal (upgrade) | Space Crystals + **Essence** |
| Exophysics Engine | Space Crystals + **Alloys** |
| Structural Analyzer | Space Crystals + **Alloys** |
| Relay Array | Space Crystals + **Essence** |
| Fusion Core | Space Crystals + **Essence** |
| Navigation Spire | Space Crystals + **Alloys + Flux** |
| Psionic Amplifier | Space Crystals + **Essence + Flux** |

**Amounts are still to set.** The defences (Plasma Turret, Skysling) weren't included and stay Space Crystals only for now.

## Implementation impact
- **Warp In and upgrade costs** become multi-resource: deduct each resource; the button is unavailable without enough of every one. The cancel refund (75%, rounded down) applies to each resource.
- **Until amounts are set**, keep the current Space Crystals placeholders (Egress Node 75, Robo Portal 250, Bio Portal 150, tech buildings 125–200, upgrades 150 and 200). Don't charge refined resources yet.
- The **refineries** stay "TBD" in amount. They are Space Crystals only, so they are reachable from the start.

## Verification
- Once amounts are set: the Fusion Core's Warp In needs both Space Crystals and Essence, and the button is unavailable with only one.
- The Bio Portal and the refineries need only Space Crystals.
