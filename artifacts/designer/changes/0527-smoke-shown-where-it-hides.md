# 0527 — Smoke is shown over the tiles it hides, to whoever would see them but for the smoke

- **Date**: 2026-11-29T15:25:00-05:00
- **Answers**: Q0228
- **Docs**:
  - `systems/mechanics/energy_and_effects.md > Ground fields` (Who sees it)
  - `factions/syndicate/units/shadebringer.md > Cover (toggle)`

## What changed and why
The user chose option 1. A field that blocks sight hides its own tiles, so the "shown over Visible tiles" rule never drew it. Smoke is now shown over the tiles each player **would see but for the smoke**: inside one of their objects' sight, with nothing but smoke in the way.
- **Every player sees a haze** where their sight ends, the owner included.
- **Out of sight:** smoke beyond a player's sight stays hidden.

## Implementation impact
- **New: a smoke-free sight pass.** Mark each smoke-covered tile that would be Visible to the player without the smoke. It is needed only for tiles under smoke, and only while smoke exists.
- **Draw:** the smoke is drawn over those tiles.
- **Replaces** the edge fragments as built.

## Verification
1. Lay Cover in front of an enemy group. Both players see a haze wall along the trail where their units' sight meets it.
2. Smoke laid where no enemy has sight isn't shown to the enemy.
