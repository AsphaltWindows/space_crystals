# 0955 — Suppress: of running effects, only channels are stopped

- **Date**: 2026-12-24T02:15:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/prayer_mobile.md > Abilities` (Suppress), `systems/mechanics/energy_and_effects.md > Timed effects` (Debuffs)

## What changed and why
This settles the point left open in 0954. When Suppress lands, **only channels are stopped** (user):
- a **channel**, such as a Disciple's Shroud, **ends**;
- everything else already running **carries on**: toggles (a Shadebringer's Sludge and Cover), a Rocketman's Target Lock (kept, as before), Refract, and timed effects already applied.

New casts are still blocked for the 4 s, as in 0954.

## Implementation impact
Suppress ends any channel in progress on the units it hits, and leaves toggles, locks, Refract and existing timed effects alone.

## Verification
- Suppress a Disciple channelling Shroud: the Shroud stops at once, and it can't restart it for 4 s.
- Suppress a Shadebringer with Cover on: the smoke keeps coming.
