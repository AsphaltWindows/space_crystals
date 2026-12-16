# 0713 — Guard: gameplay uses, attack profile and theme

- **Date**: 2026-12-16T04:22:24Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/guard.md` (new Gameplay uses, Lore / theme; timing note); `systems/units.md > Infantry relationships` (new Guard bullet)

## What changed and why
The user set the Guard's role:
- **Matchups and cost**: tactical advantages over Peacekeepers and Militants, but **quite expensive**. It is the **most well-rounded all-rounder**, barring the Colonists, whose Sabre Legionnaires have high DPS and are very efficient in small fights.
- **Attack profile**: a little less microable than the Peacekeeper (**less Reload, more Cooldown**) and a little less bursty. Burst per shot: **Peacekeeper > Guard > Militant**. It is nowhere near as rapid-fire as the Militant.
- **Cost to the Syndicate**: an early-expanding Syndicate also needs Agents, so a big infantry army needs an Optics Lab (or a Chemical Plant, for Grenadiers) **and an extra Hideout**, which costs Tunnel space and money.
- **Not spammable**: its price or build time is to be adjusted later so that massed Guards or Grenadiers can't easily win the early game, e.g. from a forward Tunnel.

**Theme**: the Syndicates value their manpower. The Guard is a **"tunnel guard"**: relatively elite infantry, intended for defense, assisted by an **exoskeleton** and **some cybernetics**, armed with a **hand laser weapon**, and somewhat darkly themed, as Syndicate units tend to be.

## Implementation impact
- **Numbers pass**: none in code. The Guard's timings must shift weight from Reload to Cooldown compared with the Peacekeeper. Its damage per shot sits between the Peacekeeper's and the Militant's. Its cost or build time needs an anti-spam check, which is a loose end.
- **Art Director**: the look above is the user's (exoskeleton, cybernetics, hand laser, dark tone; defensive elite, not a brawler).

## Verification
None until values are set.
