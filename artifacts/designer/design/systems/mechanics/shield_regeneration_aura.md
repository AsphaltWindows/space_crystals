# Mechanic: Shield Regeneration Aura

(Mechanics doc, 2026-12-12; user. Defined independently of any unit. Gathers the rules of the Colonists Shield Battery's passive Regeneration Field, so a second source (the Colonists carrier, in design) can use it; no rule changed in the move.)

A **passive aura** around a unit that makes nearby own objects **regenerate Shields faster** (systems/combat.md > ShieldRegenRate).

## Parameters (per source)
- **Who it affects** (e.g. own ground units and buildings; own air units).
- **Bonus**: Shields per second added.
- **Radius** (grid units, from the source's centre).

## Rules
- **Passive** (user, 2026-12-12): **always on**, **no energy cost**, no toggle, no button.
- **Inside**: an affected object whose **centre** is within the radius. It applies only while the object is inside; not a timed effect.
- **A flat bonus** added to the object's regeneration rate (designer reading, 2026-12-12): Fusion Core shield upgrades raise the base rate, not the bonus.
- **Auras don't stack** (user, 2026-12-12): an object inside several Shield Regeneration Auras, from the same or different sources, gets **one bonus** (the largest).
- **Off while the source can't act** (user, 2026-12-12): while the source is **disabled** (systems/mechanics/disabled.md) or in **stasis** (systems/mechanics/stasis.md), the aura gives **nothing**; it comes back when the source is released.
- Rationale (user, 2026-12-12): a support unit helps an army by being near it; the bonus is kept small because it costs nothing and never stops.

## Used by (index only)
Colonists Shield Battery's **Regeneration Field** (own ground units and buildings, +2/s, radius 5; factions/colonists/units/shield_battery.md). Colonists **Carrier** (own air units, itself included, +2/s, radius 6; factions/colonists/units/carrier.md).
