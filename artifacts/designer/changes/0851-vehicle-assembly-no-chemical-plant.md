# 0851 — The Vehicle Assembly no longer requires a Chemical Plant

- **Date**: 2026-12-22T13:10:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/structures/vehicle_assembly.md > TechPrerequisite`; `factions/syndicate/structures/README.md` (structures table)

## What changed and why
The user lifted the Vehicle Assembly's **Chemical Plant** requirement. It now needs only its Tier Requirement (a tier-2 Tunnel).

The Syndicate's vehicles, the Assault Bike among them, no longer wait on the explosives building. The Bike and the Grenadier (Hideout + Chemical Plant) are now on separate tech paths, which eases their overlap (user's concern 3).

The Bike's own explosive upgrades (Explosive Weapons) are still researched at the Chemical Plant.

## Implementation impact
- Remove the Chemical Plant check from building the Vehicle Assembly.
- The Vehicle Assembly's own unit prerequisites are unchanged: the Shadebringer needs a Vault, the Laser Battery an Optics Lab, the Subterranean Transport a Forge.

## Verification
A Syndicate player with a tier-2 Tunnel and no Chemical Plant can build a Vehicle Assembly and train Assault Bikes from it.
