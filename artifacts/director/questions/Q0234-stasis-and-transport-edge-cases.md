# Q0234 — Stasis and Transport: what a frozen unit still does

- **Date**: 2026-12-07T13:20:00-05:00
- **Blocking**: no. Their phases come late in M7; proceeding on the readings marked below.
- **Docs**: `factions/colonists/units/shield_battery.md > Stasis Shield`, `> Regeneration Field`; `factions/colonists/units/transporter.md > Transport`; `factions/colonists/units/weapon_conversion.md`; `systems/units.md > Crushing`

## Question
Six cases the two docs leave open:
1. **Energy in stasis:** does a unit's energy regenerate, and does a drain toggle that is on (a Shield Battery's own Regeneration Field) keep draining and keep healing others? Proceeding: both paused (frozen in time); the toggle stays on and resumes after.
2. **Stasis on a unit being transported** (frozen in its delay): refused, the transport fails, or it arrives once the stasis ends? Proceeding: refused, as a Transport of a unit in stasis is.
3. **A Transporter put in stasis during a delay:** does the transported unit still arrive at the end of its delay, at the frozen Transporter? Proceeding: yes; the delay belongs to the transported unit.
4. **Crushing:** is Light Infantry in stasis crushed by a vehicle, or does it block like an idle vehicle? Proceeding: it blocks and isn't crushed (it takes no damage).
5. **A unit mid-conversion** (Weapon Conversion's 4 frames) targeted by Transport: does it finish converting while frozen? Proceeding: yes; the freeze stops moving, turning and attacking, and a conversion is none of these.
6. **Reloads during a transport's delay:** does a weapon's reload keep running? Proceeding: yes (the unit isn't in stasis).

## Context
Stasis freezes a unit in time (no regeneration, timed effects paused, no damage) and Transport freezes its target for its delay (no move or attack). The two freezes meet in these cases, and the design states only that a Transport aimed at a unit in stasis is refused.

## Options
For each case, the reading given above, or its other answers as listed.
