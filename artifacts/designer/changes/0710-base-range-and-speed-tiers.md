# 0710 — Infantry base range and speed tiers

- **Date**: 2026-12-16T04:07:11Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships` (new "Base range and speed tiers" bullet, replacing 0709's "so far" chains; Range, Kiters and Gunner bullets); `factions/colonists/units/slinger_missile.md`, `slinger_rifle.md`, `legionnaire_rifle.md`, `legionnaire_sabre.md`; `factions/syndicate/units/agent.md`, `grenadier.md`, `guard.md`; `factions/cults/units/gunner.md` (range and speed notes)

## What changed and why
The user set the infantry's **base** tiers, before any range or speed upgrade. Units in braces share a tier.
- **Range**: Rocketman > Slinger (Missile) > {Grenadier, Gunner} > {Legionnaire (Rifle), Slinger (Rifle), Guard} > {Peacekeeper, Militant} > Agent > {Legionnaire (Sabre), Recruit}
- **Speed**: {Grenadier, Guard, Agent, Legionnaire (both forms), Slinger (both forms)} > {Peacekeeper, Militant, Recruit} > {Rocketman, Gunner}. The Disciple moves with the Militant (0708).

Changes against earlier entries:
- **Slinger (Missile)**: its range is now **longer than the Rifle Legionnaire's**, second only to the Rocketman's. This **replaces** "similar to the Legionnaire (Rifle)'s" (2026-11-29). The Slinger (Rifle) is in the Rifle Legionnaire's tier.
- **Gunner**: the "≥" in 0709 becomes **>** over the Guard, Rifle Legionnaire and Slinger (Rifle). It is equal to the Grenadier. The Slinger (Missile) out-ranges it, but hits air only.
- **Grenadier**: faster and longer-ranged than the Peacekeeper, so it too can kite it.
- **Agent**: top speed tier, with range between the Peacekeeper's tier and melee.

Still unplaced: the Drone.

## Implementation impact
None in code; these are constraints for the numbers pass. Placeholders that break them, to be fixed there:
- **Guard**: Range below the Peacekeeper's.
- **Rifle Legionnaire and Slinger (Rifle)**: Range equal to the Peacekeeper's.
- **Slinger (Missile)**: Range not above the Rifle Legionnaire's.
- **Gunner and Grenadier**: Range not yet in one tier.
- **Speed**: the top tier isn't yet one speed, and the Slinger is below the Legionnaires.

The docs mark each of these.

## Verification
None until values are set.
