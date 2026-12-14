# 0627 — Forge: Syndicate armour lines (Combat Suits, Armored Chassis, Hardened Fuselages)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/structures/forge.md` (intro, Commands, new Research section)
  - Upgrades per level: `factions/syndicate/units/agent.md`, `guard.md`, `grenadier.md`, `assault_bike.md`, `shadebringer.md`, `laser_battery.md`, `subterranean_transport.md`, `phantom.md`, `specter.md`, `prism.md`; `factions/syndicate/structures/laser_turret.md` (no armour line)
  - Indexes: `README.md`, `factions/syndicate/structures/README.md`

## What changed and why
The user: the Forge researches **all three Syndicate armour lines**, 3 levels each, names chosen by the user:
- **Combat Suits** (infantry): Agent, Guard, Grenadier.
- **Armored Chassis** (ground vehicles): Assault Bike, Shadebringer, Laser Battery (both modes), Subterranean Transport.
- **Hardened Fuselages** (aircraft): Phantom, Specter, Prism (designer reading, proposed without objection).
Structures get no armour line.

## Implementation impact
- Forge gains a research panel: Q Combat Suits, W Armored Chassis, E Hardened Fuselages, X Cancel Upgrade; queue 5.
- Per-level placeholders (PointArmor / FullArmor): infantry +1/+1; Assault Bike +1/+1, Shadebringer +1/+1, Laser Battery +1/+2, Subterranean Transport +1/+2; Phantom +1/+1, Specter +1/+2, Prism +1/+1.
- Costs as the weapon lines (placeholders).
- **TBD**: level 2/3 requirements (only "previous level done" for now).

## Verification
- Build a Forge: Q/W/E show Combat Suits 1, Armored Chassis 1, Hardened Fuselages 1.
- After Combat Suits 1, a Guard shows PointArmor 2, FullArmor 2; after Armored Chassis 1, a Laser Battery shows 4 / 5.
