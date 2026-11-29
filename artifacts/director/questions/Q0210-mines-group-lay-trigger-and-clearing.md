# Q0210 — Mines: who of a group lays, what "enters" the trigger radius, and how hard a mine is to clear

- **Date**: 2026-11-29T00:30:00Z
- **Blocking**: no. Proceeding on the assumptions below, each marked `Placeholder (Q0210 point N)` in the sim.
- **Docs**: `factions/gdo/units/twister.md > Mines` and its placeholder stats; `systems/mechanics/spawned_objects.md > Deployed object`; `systems/mechanics/energy_and_effects.md > Ground fields`

## Question
1. **A group's Lay Mine:** with several Twisters selected, R and a click on one point: does each Twister lay a mine there (so they stack on one spot), or does one of them lay, and if so which (the nearest with a mine)?
2. **The trigger:** a unit "enters" the activation radius when its **centre** comes within the radius, or when **any part** of it does?
3. **Clearing a mine** (a check of the user's numbers, 0457): at PointArmor 12 and FullArmor 12, a Grenadier's grenade (Damage 100 over its circle) does about 5 damage to a mine's 16×16 footprint, below the armour, so each hit does the minimum, 0.5. **Clearing one mine takes 80 grenades.** At the old armour of 0 it took about 8. Is 80 the intended strength?

## Context
Phase GMa is building the Twister's mines in the sim.
- **Point 1:** Lay Mine is a targeted ability, and the doc speaks of one Twister. Today every unit of a group runs the order it is given.
- **Point 2:** the energy doc's rule is that "an object is in a field when its centre is inside". It names Rugged terrain, the Shrine and the First Aid Tent too, but it is written for fields, and the mine's radius isn't called one.
- **Point 3:** 0457 says mines "shouldn't be easy to clear" and that weak hits do only the minimum. The Peacekeeper's hits do the minimum, as its Verification says. The grenade count is the same rule applied to area damage.

## Options (and what is built now)
1. **Built: each Twister of the group lays one.** The alternative is one Twister, the nearest with a mine in stock, as a Build order goes to one worker.
2. **Built: by the centre**, as for fields. The alternative is any part, which sets a mine off about half a unit's length sooner: a vehicle 52 su long, 26 su sooner.
3. **Built: 80**, by the numbers as given. If it's too many, a lower FullArmor, or a minimum damage of more than 0.5 against mines, would bring it down.
