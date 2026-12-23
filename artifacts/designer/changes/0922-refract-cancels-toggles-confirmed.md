# 0922 — Refract cancels toggles: confirmed

- **Date**: 2026-12-23T19:30:00Z
- **Answers**: —
- **Docs**: `systems/mechanics/refract.md > A toggle already on`, `factions/syndicate/units/shadebringer.md > Refract (ability)`

## What changed and why
The user confirmed what was a designer reading: **casting Refract switches off the unit's active toggles** ("Refract should cancel the toggles"), and switching a toggle on ends Refract. So a Shadebringer can't lay smoke while invisible. It lays its smoke first, then refracts.

## Implementation impact
None if it was built as the reading said. Otherwise, casting Refract must switch Sludge and Cover off, and switching either on must end Refract.

## Verification
- Switch on Sludge and Cover, then cast Refract: both toggles turn off, and the trail stops at once.
- While refracted, switch Cover on: the Shadebringer becomes visible.
