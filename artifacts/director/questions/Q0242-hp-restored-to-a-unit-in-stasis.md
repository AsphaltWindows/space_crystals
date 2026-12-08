# Q0242 — Is HP restored to a unit in stasis by a healing area or a repairer?

- **Date**: 2026-12-07T22:25:00-05:00
- **Blocking**: no. Proceeding on option 1: nothing restores its HP or Shields during stasis.
- **Docs**: `factions/colonists/units/shield_battery.md > Stasis Shield` (Frozen in time); `systems/mechanics/hp_restoration.md` (`> Archetype: Repair (by a repairer)`, `> Archetype: Healing area`, `> Archetype: Regeneration`)

## Question
A unit in stasis gets "no HP or Shield regeneration". Does that also stop the other two ways HP comes back: a **healing area** (e.g. a First Aid Tent's) and a **repairer** working on it (e.g. a GDO Field Engineer repairing a vehicle that a Shield Battery put in stasis)?

## Context
`systems/mechanics/hp_restoration.md` names three archetypes: Repair (by a repairer), Healing area, and Regeneration. The Stasis Shield's "Frozen in time" line names only regeneration, but its spirit ("frozen in time": every effect under way pauses, and attacks on it land and do nothing) suggests that nothing changes the unit. The first half of the build pauses natural regeneration, Shield regeneration (with a Regeneration Field's aura) and a healing area's healing. A repairer's repair is not paused yet.

The case occurs in play: a Colonists player can put their own damaged vehicle in stasis next to an ally's or their own repairers; an enemy can repair its own unit after a Colonists player froze it.

## Options
1. **Nothing restores HP or Shields in stasis** (my working assumption): healing areas skip it, and a repairer's work on it lands and does nothing, as attacks do, costing nothing. The order stays on, so it repairs once stasis ends.
2. **Only regeneration stops** (the literal reading): a healing area heals it and a repairer repairs it as usual. The first half's healing-area pause is undone.
3. **Healing areas stop, repairers still repair** (as built today, by accident): an asymmetry that has no reason in the docs.

Implementation: each is a one-line check at the healing area's step and at the repair step.
