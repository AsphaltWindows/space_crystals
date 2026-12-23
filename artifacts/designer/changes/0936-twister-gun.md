# 0936 — Twister gun: 12 per shot every 0.625 s

- **Date**: 2026-12-23T23:05:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/twister.md > Placeholder stats` (Gun), `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
The user compared the Twister with the per-second damage of every ground unit that shoots air: Militant 6.4, Seeker 10, Guard about 10.7, Slinger (Missile) 15, Raptor up to about 17, and a locked Rocketman up to 40. Aircraft numbers are provisional, so they were left out of the comparison. The gun is:
- a **relatively high-calibre** gun: "0.25 s is too fast";
- **12 damage per shot, one shot every 0.625 s**. The user said 0.6 s, which isn't a whole number of frames, and chose 0.625 (20 frames). That makes **19.2 per second**, the highest steady anti-air on the ground except a locked Rocketman's;
- **multiple barrels firing in turn**, but **each shot is one hit** with one damage effect. Which barrel fires is look only.
- **Phase split** (designer's proposal, not yet confirmed): Aim 0.125, Firing 0.0625, Cooldown 0.125, Reload 0.3125 s. It's quick to aim, to track fast aircraft.
- Range stays **6** for now.

It replaces 4 damage every 0.25 s (16 per second).

## Implementation impact
- New damage and cycle for the Twister's gun. It is still air only and can't miss.
- Turret turn rate, upgrade bonus, toughness, cost and mine numbers come next.
- Draw shots alternating between the barrels.

## Verification
- A Twister firing at an aircraft fires one shot every 0.625 s, each doing 12 before armour, with the muzzle flash moving from barrel to barrel.
