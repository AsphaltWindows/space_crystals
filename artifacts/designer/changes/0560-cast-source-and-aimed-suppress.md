# 0560 — Cast source with a CastArc; Suppress becomes an aimed cast

- **Date**: 2026-12-07T22:00:00-05:00
- **Answers**: — (follows Q0235 / 0559)
- **Docs**: `systems/mechanics/energy_and_effects.md > Cast source (like a turret)` (new), `> Cast archetypes > Instant cast`, `> Targeted direction cast` (new), `> Targeted unit cast > Casting and the caster's orders`, `> Queueing`, `> Used by`; `factions/cults/units/prayer_mobile.md` (Energy, Suppress, placeholder stats); `factions/colonists/units/shield_battery.md > Energy`; `factions/colonists/units/transporter.md > Transport`

## What changed and why
User: the casting source can be considered a **turret that may not have a full 360° range**. Generalises 0559:
1. **Every caster has a cast source with a CastArc.** A cast aimable within the arc (and range) happens at once and the caster keeps its orders; otherwise the caster must turn/move, which is an order (replaces orders without Shift; casts, then stands).
2. **CastArc 360° by default** (designer reading): Shield Battery, Transporter, Shrine never turn to cast.
3. **Prayer-mobile: CastArc 90° total** (placeholder). **Suppress becomes a Targeted direction cast** (user): press F, left-click a point; the 90°, 5 GU screech arc is centred on that direction. Within the CastArc: screeches at once, keeps driving. Outside: turns toward the point (with its fixed turn radius it drives round its turning circle; designer reading), screeches, then stands.
4. Designer readings (confirmed by the user): the click sets the **direction only** (no approach); aiming within the arc is **instant** (no turn rate of its own).

Replaces the Prayer-mobile's Suppress "instant, no target, aimed by pointing the vehicle" (2026-11-27, "for now"). Inspire is unchanged (around the vehicle, no aim).

## Implementation impact
- Suppress: now an AwaitingTarget (point) command on F; right-click/Escape cancels targeting. Its arc is centred on the direction to the clicked point instead of the current facing.
- Out-of-arc Suppress is an order: the vehicle turns (drives round) until the point is within ±45° of its facing, then casts and stands.
- Shift-queueable like other casts only if its doc says so (it doesn't today).
- Targeted unit casts (0559) unchanged in behaviour; their casters have CastArc 360°.

## Verification
- A Prayer-mobile driving north; F, click a point to the north-east (within 45°): it screeches toward that point at once and keeps driving north. Units in a 90° arc toward the click, up to 5 GU, can't attack for 4 s.
- F, click a point behind it: it curves round until facing within 45° of the point, screeches, then stops.
- Click a point 20 GU away within the arc: it screeches at once; the arc still reaches only 5 GU.
