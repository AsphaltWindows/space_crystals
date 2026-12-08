# 0562 — Nothing can affect a unit in stasis

- **Date**: 2026-12-07T22:55:00-05:00
- **Answers**: Q0242
- **Docs**: `factions/colonists/units/shield_battery.md > Stasis Shield` (Nothing can affect it); `systems/mechanics/hp_restoration.md` (Units in stasis)

## What changed and why
User (Q0242 option 1): "Nothing can affect the unit." Besides damage, no **healing or repair** reaches a unit in stasis: healing areas skip it; a repairer's work lands and does nothing, costs nothing, and its repair order stays on, so it repairs once stasis ends.

Designer reading from the user's wording: **no new buffs or debuffs** are applied to it either (Inspire, Suppress, Overcharge, another Stasis Shield), nor other effects (already: not crushed, not transported, not loaded). Exception already decided: stasis itself breaks a channel (0561).

## Implementation impact
Matches the working assumption for healing areas; **adds** the repairer case (as built, repair still worked). Also skip a unit in stasis when applying any new timed effect (area buffs/debuffs simply don't reach it; a targeted cast on it is refused with the unavailable-command feedback, as Stasis Shield on a unit in stasis already is).

## Verification
- A damaged vehicle in stasis beside a GDO First Aid Tent / Field Engineer repairing it: HP doesn't change for 8 s; no resources are spent; repair starts when stasis ends without a new order.
- Cast Overcharge on an own unit in stasis: refused, no energy spent. A Prayer-mobile's Inspire/Suppress over it: it gets no buff/debuff.
