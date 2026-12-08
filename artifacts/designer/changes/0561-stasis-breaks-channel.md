# 0561 — Stasis breaks a channel

- **Date**: 2026-12-07T22:35:00-05:00
- **Answers**: Q0241
- **Docs**: `factions/colonists/units/shield_battery.md > Stasis Shield` (Stasis breaks a channel); `systems/mechanics/energy_and_effects.md > Cast archetypes > Channel` (What ends it); `factions/cults/units/disciple.md > Shroud` (What ends the channel)

## What changed and why
User (Q0241 option 3): being put in **stasis ends a channel**, as a cancel does; **nothing resumes** afterwards. An exception to "frozen in time". For a Disciple's Shroud: the channel ends at the cast; the cloud lingers 1.5 s where it was, then vanishes and releases its buffer, as at any channel's end. The Cults player must press R again after the stasis.

## Implementation impact
Replaces the Director's working assumption (option 1, paused and resumed). At the Stasis cast, run the channel's cancel path once; no resume when stasis ends. Drain toggles are unchanged (paused, then resume: Q0234).

## Verification
- A Disciple channels Shroud; Stasis Shield it: the cloud stays 1.5 s then vanishes, releasing its damage; no new cloud for the 8 s.
- When stasis ends the Disciple is idle (not channelling) with its energy as it was at the cast; R starts Shroud again.
