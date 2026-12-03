# 0536 — Colonists Transporter: teleports one own unit to itself

- **Date**: 2026-12-03T13:30:00-05:00
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/transporter.md` (new)
  - `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast` (new archetype); `> Used by`
  - `systems/mechanics/carrying.md` (intro: the Transporter is not a carrier)
  - `factions/colonists/structures/robo_portal.md > Produces`, panel (E), rally note
  - `factions/colonists/structures/relay_array.md > Unlocks`; `factions/colonists/structures/README.md` (Tech Model table, Portals)
  - `factions/colonists/units/README.md`, `design/README.md`

## What changed and why
The user designed the Colonists' transport, the **Transporter**: a **hover aircraft** (HoverCraft) built at the **Robo Portal**, requiring a **Relay Array**, with **no cargo capacity**. It has an **energy pool** and one ability, **Transport**:
- Press it, then left-click **any own unit** (map or minimap); **any kind of unit** is valid.
- Costs **25 energy × the target's BeaconCapacityCost**.
- After a **short delay** (shorter than 2–3 s; placeholder 1 s) the unit is teleported to the **Transporter's position at completion** (following it if it moved).
- The **target is frozen** during the delay; the **Transporter is not blocked** (it keeps moving and acting).

Designer readings (flagged in the doc): paid at the cast; invalid targets are itself, a unit already being transported, a Drone deploying into a Beacon; target's orders end at the cast, orders given during the delay are held and run on arrival; it shimmers visibly; it can be damaged while frozen; the Transporter may cast again during a delay; ground units arrive below it or at the nearest free walkable spot, aircraft beside it; Transporter destroyed during the delay → fails, unit stays, energy lost; not Shift-queueable.

New cast archetype **Targeted unit cast** (energy_and_effects.md) to hold the shape of such abilities.

## Implementation impact
- New unit and ability; nothing existing changes. The Colonists have no carrier, so this is their only way to move units quickly.
- Placeholders: 48x48 su, SeparationRadius 56, 60 HP + 40 shields, armor 0/0, sight 8, not Groupable, BeaconCapacityCost 2; HoverCraft thrust 0.6 / omni 0.2 / drag 0.1 (top speed 8), TurnRate 12; MaxEnergy 200, start 50, regen 0.75/s; delay 16 frames; 125 SC, 400 frames; Robo Portal **E**; panel **F: Transport**.

## Verification
- With a Relay Array, build a Transporter at the Robo Portal (E). It starts with 50 energy.
- Select it, press F, click a Drone across the map: 25 energy is spent; the Drone shimmers and stands frozen for 1 s, then appears below the Transporter. Moving the Transporter during the delay: the Drone arrives where the Transporter is at the end.
- Try to transport a Slinger (cost 50) with 40 energy: refused.
- Order the frozen unit to move during the delay: it moves there after arriving.
- Kill the Transporter during the delay: the unit stays where it was and is free again; energy spent is lost.
- Transport a unit to a Transporter hovering over a cliff: the unit appears at the nearest walkable spot.
