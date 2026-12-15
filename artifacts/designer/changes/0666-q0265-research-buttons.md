# 0666 — Q0265: research buttons — one rule for every faction

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: Q0265
- **Docs**:
  - `core/tech_and_research.md > Research > Research buttons` (new)
  - Research panels reworded to match: GDO `arsenal.md`, `advanced_mechanics.md`, `propulsion_labs.md`, `career_campus.md`; Syndicate `optics_lab.md`, `chemical_plant.md`, `forge.md`; Cults `gunworks.md`, `grease_pit.md`, `temple.md`; Colonists `fusion_core.md`, `exophysics_engine.md`, `structural_analyzer.md`

## What changed and why
The user, after discussing the options (neither 1 nor 2 exactly): a **level line's button greys** because it **shows the next level**, which can't be queued until the current one completes. A button with **no next level** has nothing to show, so:
- **A one-off, or a line's last level, disappears from the panel once queued** (and stays gone once completed); **cancelling brings it back**.
- A line with levels remaining: shows the next level, greyed while the previous is queued or in progress.
- The same on every building of that type (shared rule 4).

## Implementation impact
- **Changes the current client behaviour** for one-offs (now greyed while queued): they must vanish when queued, for every faction, including the GDO (whose docs said "greyed while queued").
- Level lines: unchanged, except the last level: once level 3 is queued, the line's button is gone (previously shown greyed until done).
- Unmet requirements still grey with the reason.

## Verification
- Queue a one-off: its button disappears at that building and at any other building of the same type; cancel it: the button returns.
- Queue a line's level 2 (level 1 done): the button shows level 3, greyed; when level 2 completes it becomes pressable; queue level 3: the button disappears.
