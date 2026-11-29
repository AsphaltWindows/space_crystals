# 0517 — Looks: a mine's fuse bar, a see-through smoke haze, and the Lay Mine and Deploy into Outpost indicators

- **Date**: 2026-11-29T13:00:00-05:00
- **Answers**: Q0214
- **Docs**:
  - `factions/gdo/units/twister.md > Mines` (Set off)
  - `factions/syndicate/units/shadebringer.md > Cover (toggle)` (Look)
  - `systems/controls/hud.md > Indicator assignments`

## What changed and why
The user's decisions. All are placeholder looks until the art pass.
1. **A mine that has been set off** shows a **progress bar under it** while its fuse burns down, to its owner only. This replaces "turns red".
2. **The smoke** is a **light, see-through haze**, so its owner can still see their units inside it, in a **colour distinct from the Shroud cloud**.
   - My placeholder: pale grey-white, unless the Shroud cloud is drawn that way.
   - It is drawn over ground units, and under aircraft, HP bars and effects.
3. **Indicators:**
   - **Lay Mine** marks its point, in green.
   - **Deploy into Outpost** shows **a ghost of the Outpost** at its site, as a placed building's ghost does, not a point marker.

## Implementation impact
These replace GMb's red mine, SCb's opaque grey disc, and R7's point marker for the deploy. No rules change.

## Verification
1. Trigger an own mine. A shrinking bar shows under it until the blast.
2. Smoke is see-through, and its colour differs from a Shroud cloud's.
3. A queued Deploy into Outpost shows the Outpost's ghost at the site.
