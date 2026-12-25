# 1088 — Hand of Heaven: 150 damage over a 48 su radius

- **Date**: 2026-12-25T12:45:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Placeholder stats: Attack damage and AoERadius)

## What changed and why
The user looked at every area attack's radius, damage, damage per second, density and range. They set the Hand of Heaven's Smite missile to **150 damage over AoERadius 48 su** (was 600 over 96 su), and asked for a **faster cycle**, which is being set next.

By designer arithmetic, the density is unchanged at about **20.7 per 1,000 su²**:
- a lone light infantry unit caught takes about 11.9;
- anything covering the blast takes all 150.

The radius now matches the Grenadier, Assault Bike mortar and Warden torpedo. It is no longer the 3-grid-unit blast that took a whole 3 × 3 building's worth of 600.

## Implementation impact
- Smite: Damage 600 → **150**; AoERadius 96 → **48 su**.
- **Cycle**: still the old one (Aim 3 s, about 9.4 s in all). The user wants it faster; the value follows in the next entry.
- **Blight Payload**: its patch is written as "over the missile's circle" with the old 96 su radius. Whether it shrinks to 48 su with the blast or keeps its own size is being asked now. Until then, leave the Blight patch at 96 su.
- **For the Art Director**: the Smite explosion is now a 96 su-wide blast (was 192).

## Verification
- A Smite missile landing squarely on a vehicle at least 96 su across in every direction does 150 to it.
- A light infantry unit fully inside the blast takes about 11.9.
