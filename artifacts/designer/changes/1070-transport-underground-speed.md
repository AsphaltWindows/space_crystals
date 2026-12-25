# 1070 — Subterranean Transport: underground top speed 160; undrillable tiles block it

- **Date**: 2026-12-25T09:10:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/subterranean_transport.md`: `> Burrow (ability)` (undrillable tiles); Placeholder stats (underground MaxSpeed)

## What changed and why
The user set:
- **Underground MaxSpeed 160 su/s**, up from 56 (3.5 su/frame at 16 fps). That is five-sixths of its surface speed (192).
- **It can't go through tiles that aren't drillable.** Of the default presets these are Mountain and Water (`core/map.md > DefaultTilePresets`). Underground they are impassable to it, so its underground path goes round them. The docs already said "across all drillable terrain"; this makes the blocking explicit.

Underground acceleration and braking are being confirmed with the user. Until then, the above-ground values apply.

## Implementation impact
- Underground top speed: 56 → **160 su/s**.
- **Underground pathing**:
  - undrillable tiles are obstacles;
  - buildings, cliffs, underground structures and hidden objects are not (unchanged);
  - it is planned on tiles wide enough for its 88 su width (designer reading, as for every vehicle).
- Burrow already requires drillable ground one length ahead (1065).
- No reversing underground (1062).

## Verification
- Burrowed, the Transport travels at up to 160 su/s, under buildings and cliffs.
- Ordered across a Mountain or a lake, it drives round it underground.
