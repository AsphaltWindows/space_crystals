# Q0240 — Does a Shield Battery's energy keep regenerating while its Regeneration Field is on?

- **Date**: 2026-12-07T20:45:00-05:00
- **Blocking**: no — proceeding on option 1 (M7's M6b); the rule sits in one place, so either answer is a one-line change
- **Docs**: `factions/colonists/units/shield_battery.md > Regeneration Field` and its placeholder stats' Energy and Regeneration Field lines; `systems/mechanics/energy_and_effects.md > Energy pool` (regeneration: a flat rate per second) and `> Drain toggle`; change 0538's Verification

## Question
The Battery's energy regenerates 0.75 per second, and its Regeneration Field drains 2 per second while on. While the field is on, does the energy go on regenerating?

## Context
The energy pool's regeneration is a flat rate and the drain toggle's drain is per toggle on; neither doc says whether one pauses the other. The question hasn't come up before: the Shadebringer's tank refills only inside the Tunnel Network, where its toggles are off. 0538's Verification says "energy drains 2/s", which holds only if regeneration pauses. In the current build, a Disciple's energy likewise goes on regenerating while it channels Shroud.

## Options
1. **It goes on regenerating** (as being built): the energy falls by 1.25 a second, and a full Battery (200) keeps the field on for 160 s.
2. **Regeneration pauses while the field is on**: the energy falls by 2 a second, as the Verification reads, so the field lasts 100 s from full.
