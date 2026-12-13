# 0592 — Cults detectors: Garrison and Bastion

- **Date**: 2026-12-13T10:30:00Z
- **Answers**: —
- **Docs**: `factions/cults/structures/garrison.md > Detector` (new); `factions/cults/units/bastion.md > Detector` (new); `systems/mechanics/stealth_and_detection.md > Not yet designed`, Used by

## What changed and why
The Cults' detectors (user): the **Garrison** and the **Bastion** (the Garrison on treads). They are detectors **always**, whether or not anyone is inside (user, option a). Every faction now has a detector.

## Implementation impact
- Two new detectors. Placeholder **DetectionRadius 5 GU** each (designer), under their SightRange of 6. Not tied to occupants.
- Like every detector, they reveal underground objects too.

## Verification
- An empty Cults Garrison reveals an invisible Colonists Observer within 5 GU; the Cults player sees it drawn normally and can attack it with other units.
- A moving Bastion reveals GDO Twister mines it passes within 5 GU.
