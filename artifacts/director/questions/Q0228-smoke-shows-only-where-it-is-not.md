# Q0228 — The smoke shows only over Visible tiles, and its own tiles are never Visible

- **Date**: 2026-11-29T14:09:26-05:00
- **Blocking**: no — proceeding as built: the smoke is drawn only over the tiles Visible to the viewer, so it shows as fragments at its edges.
- **Docs**: `systems/mechanics/energy_and_effects.md > Ground fields` (Who sees it), `factions/syndicate/units/shadebringer.md > Cover (toggle)`, `core/vision.md`

## Question
How should the Shadebringer's smoke show to a player, given that it hides its own tiles?

## Context
- **The two rules:**
  - A ground field is shown to every player over the tiles that are Visible to them (`systems/mechanics/energy_and_effects.md > Ground fields`, from Q0113 for Shroud's cloud).
  - Smoke blocks sight: a tile whose sight point lies in smoke isn't Visible to anyone (`factions/syndicate/units/shadebringer.md > Cover (toggle)`).
- **Together:** the smoke is never shown where it lies. Only the parts of its discs that spill over onto neighbouring Visible tiles are drawn.
  - The walkthrough's shot of a Shadebringer laying Cover shows crescents and squares of haze, cut along tile edges, beside the trail rather than on it.
  - This holds for its owner as well as the enemy, so the owner can't see where their own smoke lies.
- **Shroud's cloud** doesn't block sight, so the rule works for it.

## Options
1. **Smoke shows over the tiles it hides, to whoever would see them but for the smoke.** A player sees the cloud from outside, just not into it: a haze marks where their sight ends. This needs a second, smoke-free sight pass to know which hidden tiles the player would see, a modest cost.
2. **Smoke shows to every player over every tile it covers, Visible or not,** like terrain. It's the simplest, but it reveals smoke laid out of everyone's sight, even far behind the enemy's lines.
3. **Smoke shows to its owner over every tile it covers, and to others by option 1 or as built.** The owner always knows where their own smoke lies.
4. **As built:** fragments at its edges.
