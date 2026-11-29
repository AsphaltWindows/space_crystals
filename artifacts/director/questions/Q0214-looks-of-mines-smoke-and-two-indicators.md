# Q0214 — Looks the design doesn't give: a mine set off, the smoke, and two order indicators

- **Date**: 2026-11-29T03:40:00Z
- **Blocking**: no. Each is built as the placeholder below (phases GMb, SCb and R7). Each can change without touching the rules.
- **Docs**: `factions/gdo/units/twister.md`; `factions/syndicate/units/shadebringer.md > Cover (toggle)`; `systems/mechanics/energy_and_effects.md > Ground fields`; `systems/controls/hud.md > Indicator assignments`; `factions/gdo/units/prospector.md`

## Question
How should these look?
1. **A mine that has been set off:** an enemy is in its trigger radius and its fuse is burning down to the blast.
2. **The Shadebringer's smoke** (its Cover).
3. **The order indicators** for the Twister's **Lay Mine** and the Prospector's **Deploy into Outpost**. `> Indicator assignments` has no row for either.

## Context
The rules for all three are built and tested; only their looks are missing from the docs.
- **The mine:** its owner sees it, and other players never do (`factions/gdo/units/twister.md`). Nothing says whether its owner can tell when one has been set off.
- **The smoke:** `> Ground fields` (0483) says a field is drawn over the tiles the player sees, as the sludge is. The smoke's own look isn't given. The smoke hides what is behind it from the enemy, and the fog already shows that shadow.
- **The indicators:** every other order with a target has a row: its colour, and its mark at the point or on the target.

## Options
Each "(built)" option is in the game now.
1. **The mine set off:**
   - (a) **(built)** it turns red until the blast;
   - (b) it looks the same until the blast;
   - (c) it blinks, or shows its fuse running out.
2. **The smoke:**
   - (a) **(built)** a grey disc of the patch's radius, almost opaque, drawn over the ground units and under the aircraft, HP bars and effects. It appears at full size and vanishes when its time ends, with no fade.
   - (b) the same, but it fades out over its last moments;
   - (c) a lighter, see-through haze, so its owner can still see their units inside it.
3. **The indicators:**
   - (a) **(built)** both in the Move colour. Lay Mine marks its point as a Drop does. Deploy into Outpost marks the site's centre beside its ghost, as a Build does.
   - (b) give each a row of its own in `> Indicator assignments`.
