# 0591 — New detectors: GDO Missile Turret and Radar Scan, Colonists Skysling, Syndicate Prism

- **Date**: 2026-12-13T10:10:00Z
- **Answers**: —
- **Docs**: `factions/gdo/structures/missile_turret.md > Detector` (new); `factions/gdo/structures/radar_station.md` (Scan detects); `factions/colonists/structures/skysling.md > Detector` (new); `factions/syndicate/units/prism.md > Detector` (new); `systems/mechanics/stealth_and_detection.md > Not yet designed`, Used by

## What changed and why
The user named more detectors (systems/mechanics/stealth_and_detection.md > Detection: hidden enemy objects inside the DetectionRadius become visible and targetable to the owner):
- **GDO Missile Turret**: a detector.
- **GDO Radar Station Scan**: for its 8 s, it reveals hidden enemy objects in the scanned circle.
- **Colonists Skysling**: a detector, revealing air and ground hidden objects although it only shoots air.
- **Syndicate Prism** (satellite): a detector.

Cults still have no detector. The Syndicate Null Chamber buff's detection radius is still TBD.

## Implementation impact
- **New detectors, with placeholder DetectionRadius values (designer):**
  - Missile Turret 6 GU (its Range; sight 7);
  - Skysling 6 GU (sight 7);
  - Prism 5 GU (sight 6);
  - Scan: the same 6 GU circle it reveals (designer reading), for its 8 s duration.
- Like the Observer, these reveal underground objects too: mines, Syndicate expansions, lowered Laser Turrets, burrowed DrillUnits.

## Verification
- An invisible Colonists Observer within 6 GU of a GDO Missile Turret is drawn normally for the GDO player and gets shot.
- A Radar Scan over Twister mines or a burrowed Subterranean Transport shows them for 8 s, and they can be attacked meanwhile.
- A burrowed Subterranean Transport near a Colonists Skysling becomes targetable by other Colonists units; the Skysling itself doesn't fire at it.
- A Prism drifting over a GDO minefield reveals the mines within 5 GU.
