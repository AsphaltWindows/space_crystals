# 0653 — Scrap Hangar: Second Chance (Pilgrim passengers bail out); Cults research complete

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/structures/scrap_hangar.md > Research > Second Chance`, Panel, Placeholder stats (now a staffed research building)
  - `factions/cults/units/pilgrim.md > Carrying > Destroyed`
  - `systems/mechanics/carrying.md` (Used by), `systems/controls/commands.md` (Enter targets), `factions/cults/units/recruit.md` (Enter Scrap Hangar)
  - `factions/cults/structures/README.md > Research buildings`, indexes, `README.md`

## What changed and why
The user: the Scrap Hangar (the one non-producing Cults building left for research) researches **Second Chance** (name picked by the user): when a **Pilgrim is destroyed, its passengers bail out and survive**; the Pilgrim's crew still dies; Sparrow pilots are not saved (user). Cults research is then complete (Temple, Gunworks, Grease Pit, Scrap Hangar).

## Implementation impact
- Exception to "everyone aboard dies" for the Pilgrim once researched.
- Destroyed in flight: all passengers bail out at once where it was and fall as a Paradrop (air targets for the fall, orders held), landing below on the nearest walkable spots. Destroyed while landed / on the runway: they come out around it as an Unload All (designer readings).
- **The Scrap Hangar becomes a staffed research building**: Recruits can enter it (staffing capacity 4, queue 5); panel Q Second Chance, A/S/D/F, V, X. Its SymmetryType changes AAAA → **ABAC with EntranceSide B, ExitSide C** (designer placeholder: research buildings have an entrance and an exit, Q0116).
- Placeholder 150 SC, BaseResearchTime 960 frames; no extra requirement (designer reading).

## Verification
- Without the research, shooting down a loaded Pilgrim kills everyone aboard.
- With it, the passengers appear falling where it was destroyed, can be shot during the fall, and land below; the Pilgrim's 2 Unit Control are freed, the passengers' are kept.
