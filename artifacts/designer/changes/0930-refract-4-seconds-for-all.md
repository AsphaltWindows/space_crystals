# 0930 — Refract: 4 s, the same for every unit; sludge strength kept

- **Date**: 2026-12-23T21:50:00Z
- **Answers**: —
- **Docs**: `systems/mechanics/refract.md > Rules` (new values point); `factions/syndicate/units/assault_bike.md`, `shadebringer.md`, `phantom.md`, `specter.md` (Refract values); `shadebringer.md > Placeholder stats` (Sludge X/Y/Z kept)

## What changed and why
- **Refract is the same for every unit** (user): the Assault Bike, Shadebringer, Phantom and Specter all share it.
  - **Duration 4 s** (user: 5 s was "a bit much"; was 5 s).
  - **Cooldown 30 s** (unchanged placeholder).
  - The values now live in `refract.md > Rules`.
- **Sludge strength kept** (user: "sludge strength is good"): it slows by 40%, plus 2 s after leaving, and each patch lasts 10 s.
- **Specter fix**: the Specter's line still said Refract's hotkey was **D**. Q0271 set **R** on every Refract unit, so the line is corrected to R.

## Implementation impact
- Refract lasts 4 s on all four units, down from 5.
- The Specter's Refract key is R, if it wasn't already.

## Verification
- Cast Refract on any of the four units: it turns invisible and becomes visible again 4 s later, if it hasn't fired or used an ability first.
- The cooldown is 30 s from the cast.
