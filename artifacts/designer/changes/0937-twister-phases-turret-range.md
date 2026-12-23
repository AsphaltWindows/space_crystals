# 0937 — Twister: gun phases, turret turn rate, range

- **Date**: 2026-12-23T23:15:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/twister.md > Placeholder stats` (Turret TurnRate, Gun), `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
- **Phases** of the 0.625 s cycle: **Aim 0.125 s, Firing 0.0625 s, Cooldown 0.21875 s, Reload 0.21875 s**. The designer proposed the Aim and Firing, and the user accepted them. The user made Cooldown and Reload **equal**; the designer had proposed 0.125 and 0.3125. This replaces the unconfirmed split in 0936.
- **Turret TurnRate 360° per second**, a full turn in 1 s, faster than the Seeker's 240 so it can track fast aircraft. The designer proposed it and the user accepted it. It was 12° per frame at 16 fps, which is 192° per second.
- **Range 6** grid units, kept by the user. Reinforced Barrels still takes it to 8.

## Implementation impact
- New phase durations and turret turn rate.
- The damage per second is unchanged at 19.2.

## Verification
- From a cold start against a target already in its arc, the first shot leaves 0.125 s after the order and hits at about 0.19 s. Shots then follow every 0.625 s.
- The turret turns a full circle in 1 s.
