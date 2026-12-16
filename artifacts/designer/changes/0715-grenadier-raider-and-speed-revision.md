# 0715 — Grenadier: a raider; speed tiers revised (Grenadier fastest, Guard at the Peacekeeper's speed)

- **Date**: 2026-12-16T04:39:45Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/grenadier.md` (new Gameplay uses, Lore / theme; MaxSpeed note); `factions/syndicate/units/guard.md` (intro, MaxSpeed note); `factions/gdo/units/rocketman.md` (Against the Grenadier); `factions/gdo/units/peacekeeper.md` (Range note, Gameplay uses); `systems/units.md > Infantry relationships` (Speed, Base range and speed tiers, Kiters, Peacekeeper, Militant; new Area damage and Grenadier bullets)

## What changed and why
**The Grenadier is a raider, the offensive version of the Guard** (user):
- **Harassment**: with longer range and a disjointed projectile (prone to misses), it harasses and does good damage to buildings.
- **Against the Rocketman**: **less damage per shot, a larger blast**. So despite having the speed and range to kite much infantry, it isn't very effective against infantry unless they're grouped up.
- **The EMP Grenade is its escape tool** when a vehicle chases it during a raid.
- **Theme**: a one-armed, hand-held grenade launcher (like an under-barrel launcher, e.g. the M4A1's) firing a slow projectile. Dark Syndicate theme, with a **longer-legged exoskeleton** to explain its speed.

**Speed tiers revised** (replaces the speed line of 0710), to set the defensive Guard apart from the raiding Grenadier:
**Grenadier > {Agent, Legionnaire (both forms), Slinger (both forms)} > {Guard, Peacekeeper, Militant, Recruit} > {Rocketman, Gunner}**
- **The Guard drops to the Peacekeeper's speed.** It's the exception to "heavy infantry faster than light". It still out-ranges the Peacekeeper but can no longer out-run it, so it **leaves the Peacekeeper's kiters** (0699).
- The kiters are now the **Rifle Legionnaire, the Slinger and the Grenadier**.
- **Partly replaces 0699 and 0713**: "Guard faster than the Peacekeeper". The Peacekeeper doc's "slower than both heavy generics" now notes the Guard's equal speed.
- The Range tiers are unchanged.

## Implementation impact
None in code; these are orderings for the numbers pass. The placeholders don't fit them yet:
- **Guard**: 5 su/frame against the Peacekeeper's 4.
- **Grenadier**: 5, not above the other heavy infantry.

The docs mark both. For the Art Director: Grenadier look as above, distinct from the Guard by its longer-legged exoskeleton and one-handed launcher.

## Verification
None until values are set. Then:
- The Grenadier outpaces every other infantry.
- A Guard and a Peacekeeper keep pace.
