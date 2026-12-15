# 0654 — Scrap Hangar one-off: Reliable Frames (Sparrow and Pilgrim MaxHP)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/structures/scrap_hangar.md > Research > Reliable Frames`, Panel
  - `factions/cults/units/sparrow.md`, `pilgrim.md` (Placeholder stats MaxHP)
  - Indexes: `README.md`, `factions/cults/structures/README.md`

## What changed and why
The user: a second Scrap Hangar one-off, **Reliable Frames** (user's name), raising the **MaxHP of the Sparrow and the Pilgrim**.

## Implementation impact
- Placeholders: Sparrow 50 → 70, Pilgrim 600 → 800. Existing aircraft gain the MaxHP and the same HP (designer reading).
- Scrap Hangar panel: Q Second Chance, W Reliable Frames. 150 SC, BaseResearchTime 960 frames; no extra requirement (designer reading).

## Verification
- A full-health Sparrow reads 50/50 before and 70/70 right after completion; a damaged Pilgrim at 300/600 becomes 500/800.
