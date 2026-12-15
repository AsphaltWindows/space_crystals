# 0679 — A Drone's partial last load takes a full load's time

- **Date**: 2026-12-15T14:00:00-05:00
- **Answers**: Q0270
- **Docs**: `systems/mechanics/gathering.md > Last load of a patch`, `> Interrupted mining`; `factions/colonists/units/drone.md > MiningDuration`

## What changed and why
(user, 2026-12-15) When a Drone mines a patch with fewer crystals left than its CarryCapacity, it mines for **a full load's time** and takes what is left. The time is set by its current researches:

| Researches | Full load's time |
|---|---|
| None | 32 frames |
| Plasma Drills | 25 frames |
| Compact Storage | 40 frames |
| Both | 32 frames |

The time per resource (from 0658) only sets the length of a full load. It is never multiplied by a smaller amount. This keeps the user's 2026-11-24 rule, which matches the GDO Extraction Plate's last partial load.

## Implementation impact
- This reverses the Director's Q0270 assumption (option 1) and the "smaller loads take less" part of 0658's impact note. A load is timed by the full CarryCapacity, not by the amount taken.
- Interrupted mining is reworded to "its MiningDuration", which is the researched full-load time.
- The Extraction Plate is unchanged.

## Verification
- Leave 3 crystals in a patch and send a Drone to mine it.
  - With no research, it mines for 32 frames and returns with 3.
  - With Compact Storage, it mines for 40 frames.
  - With Plasma Drills, it mines for 25 frames.
  - With both, it mines for 32 frames.
