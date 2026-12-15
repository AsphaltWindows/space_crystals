# 0658 — Colonists economic one-offs: Plasma Drills, Compact Storage, Field Catalysts

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/structures/fusion_core.md > Research > Plasma Drills`
  - `factions/colonists/structures/structural_analyzer.md > Research > Compact Storage`
  - `factions/colonists/structures/exophysics_engine.md > Research > Field Catalysts`
  - `factions/colonists/units/drone.md` (CarryCapacity, MiningDuration, gathering table)
  - `factions/colonists/economy.md > Refining` (conversion rate)
  - `factions/colonists/structures/README.md > Upgrade Layout`, `README.md`

## What changed and why
The user: three economic one-offs, spread over the tech buildings (names by the user):
- **Plasma Drills** (Fusion Core): Drones mine faster, **32 → 25 frames** per load of 8: higher maximum output per patch.
- **Compact Storage** (Structural Analyzer): Drones carry **8 → 10** per load. **Mining time grows with the load** (per resource mined), so alone it gives 10 in 40 frames (same patch output, fewer Drones to saturate); with Plasma Drills, 10 in 32 frames: **+25% output at about the original saturation** (the user's intent). Independent: neither requires the other (user).
- **Field Catalysts** (Exophysics Engine): refineries convert faster (placeholder +25%; base rates TBD).

## Implementation impact
- MiningDuration becomes per resource mined: 4 frames base, 3.125 with Plasma Drills (loads: 8/32, 8/25, 10/40, 10/32).
- CarryCapacity 10 applies to every resource type a Drone carries (designer reading).
- A load in progress keeps its size/time; changes apply from the next load (designer reading).
- No building requirements; costs in the numbers pass.

## Verification
- Time a Drone's mining: 32 frames; after Plasma Drills 25; after Compact Storage alone it returns 10 per trip after 40 frames; with both, 10 per trip after 32 frames.
- With Field Catalysts, a refinery's output fills about 25% faster.
