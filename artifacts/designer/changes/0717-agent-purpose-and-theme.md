# 0717 — Agent: microable pistol, reasonably tough, as fast as the Grenadier

- **Date**: 2026-12-16T04:45:35Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/agent.md` (new Gameplay uses, Lore / theme; MaxSpeed and timing notes); `factions/syndicate/units/grenadier.md` (speed notes); `systems/units.md > Infantry relationships` (Base range and speed tiers; Grenadier bullet; new Agent bullet)

## What changed and why
The user set the Agent:
- **Theme**: a **cyborg, exoskeleton-assisted worker**, using **the same exoskeleton chassis as the Grenadier** (longer-legged), in the dark Syndicate theme.
- **Pistol**: **very microable**, with most of its attack cycle in Reload.
- **Toughness**: **reasonably tough**.
- **Speed**: **the same as the Grenadier's**, justified by its need to deliver resources and explore new locations for the Tunnel Network.

**Speed tiers revised again** (replaces 0715's speed line):
**{Grenadier, Agent} > {Legionnaire (both forms), Slinger (both forms)} > {Guard, Peacekeeper, Militant, Recruit} > {Rocketman, Gunner}**
The Grenadier is still the fastest, now tied with the Agent. Range tiers are unchanged.

## Implementation impact
None in code; these are orderings for the numbers pass. Placeholders to fix:
- **Agent and Grenadier speed**: the Agent is at 6, the Grenadier at 5. They must be equal and above the Legionnaires and Slingers.
- **Agent timings**: they must put most of the cycle in Reload.

For the Art Director: the Agent and the Grenadier share an exoskeleton chassis, so they can share a base rig, told apart by their kit (worker gear and pistol against the one-handed launcher).

## Verification
None until values are set. Then:
- An Agent and a Grenadier keep pace with each other and outrun every other infantry.
- An Agent ordered to move right after a shot moves at once.
