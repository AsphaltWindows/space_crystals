# 0817 — Arena: no map, an open arena; the Director's readings confirmed

- **Date**: 2026-12-17T08:05:00Z
- **Answers**: Q0299
- **Docs**: `core/arena.md` (Setup, Running cost totals, The fight, After a fight, Vision and energy); `README.md`

## What changed and why
**Point 5 changes the design.** The Arena is **not on a map**. It is **an open combat arena**: a segment of open ground outside any map, not a game started on a map. This replaces 0814's "the player chooses a map". The user suggested the menu entry sit with game setup ("maybe under skirmish", i.e. Custom Game); its exact place is open.

The designer's reading, to be confirmed, is flat ground with nothing else on it: no terrain features or neutral objects. The Director chooses its size.

The user accepted the Director's other readings as assumed:
1. Defensive structures are the ones that fight: turrets, Bunker and Garrison, and the Shield Battery, Laser Battery and Shrine.
2. Structures that need a parent Tunnel work without one.
3. Supplies appear in the cost totals as their own figure.
4. Each placed Cults unit has Constitution and Metabolism on or off. Their strength follows the side's Temple levels. Augmentation orders count in the army total, Temple research in the research total.
6. "Nothing left" counts units and structures, including units inside structures. It doesn't count illusions, launched drones or mines.
7. Hidden objects stay hidden despite full vision.
8. Restart, Edit and Quit are available during a fight.
9. Caster energy: click the caster and type a value.
10. Facing: placed objects are turned as in the map editor; new ones face east.
11. No resources. Aircraft start airborne and armed, and don't rearm without an Airfield.
12. Results include units inside structures.

## Implementation impact
- Drop the map choice. The Arena loads its own open ground.
- Everything else proceeds as the Director assumed.

## Verification
1. Opening the Arena shows open, flat ground with no map list.
2. Place a GDO Bunker with 2 Rocketmen and a Syndicate Laser Turret. Both fire in the fight with no power plant and no Tunnel.
3. A side left with only mines loses.
