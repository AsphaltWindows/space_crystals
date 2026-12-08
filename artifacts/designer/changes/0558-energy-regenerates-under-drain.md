# 0558 — Energy keeps regenerating while a drain toggle is on

- **Date**: 2026-12-07T21:20:00-05:00
- **Answers**: Q0240
- **Docs**: `systems/mechanics/energy_and_effects.md > Drain toggle`; `factions/colonists/units/shield_battery.md` (placeholder stats, Regeneration Field line)

## What changed and why
User (Q0240 option 1): an energy pool **goes on regenerating** while a drain toggle on it is on; the net change is regeneration minus drain. For the Shield Battery: 0.75 − 2 = **−1.25 energy per second**, so a full Battery (200) keeps its Regeneration Field on for **160 s**.

## Implementation impact
Matches the build. Corrects 0538's Verification ("energy drains 2/s"): the energy falls 1.25 per second while the field is on.

## Verification
- A Shield Battery at 200 energy switches its field on: after 10 s it has 187.5; the field switches itself off after about 160 s.
