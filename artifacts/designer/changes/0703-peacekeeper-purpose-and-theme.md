# 0703 — Peacekeeper: gameplay uses, attack profile and theme

- **Date**: 2026-12-16T03:38:50Z
- **Answers**: —
- **Docs**: `factions/gdo/units/peacekeeper.md` (Theme, Equipment, new Gameplay uses, timing note); `systems/units.md > Infantry relationships` (new Peacekeeper bullet)

## What changed and why
The user set the Peacekeeper's purpose:
- **Attack built for combat and micro.** It's not too fast, so armour doesn't blunt it much. Most of its cycle is in **Reload**, during which units may move, so it can **shoot and move**.
- **No worker cost.** It has good stats and, unlike a Militant, doesn't use up a worker.
- **Needs support.** It's **slower and shorter-ranged than both heavy-infantry generics** (Guard, Rifle Legionnaire), so it needs the Rocketman or another long-range unit. This matches 0699.
- **Riot Shield.** It opens up micro in prolonged engagements.
- **No houses.** GDO needs no house-style buildings for a large army, which favours it.

**Theme**: a hired operator, well armed for combat but usually not expecting any. **Equipment**: a helmet, an ergonomic weapon, and a shield for cover. This adds to the existing look (corporate private security: polished armour, branded, standardised gear).

## Implementation impact
Nothing new in code. The placeholder timings (Aim 2, Firing 1, Cooldown 2, Reload 12 frames) already put most of the cycle in Reload. The numbers pass must keep that, and keep the rate moderate. For the Art Director: the attack animation should suit shoot-and-move, and the unit carries a helmet, an ergonomic weapon and a shield.

## Verification
- A Peacekeeper ordered to move right after a shot moves at once.
- With alternating attack and move orders, it keeps firing at close to its full rate while repositioning.
