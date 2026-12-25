# 1089 — Hand of Heaven: 200 damage, reload 4 s

- **Date**: 2026-12-25T12:55:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Placeholder stats: Attack damage; ReloadDuration)

## What changed and why
**This replaces 1088's 150 damage.** The user set the Smite missile to **200 damage** over its 48 su radius (1088), and its **ReloadDuration to 4 s** (was 6 s) for a faster cycle.

Designer arithmetic, with Aim still 3 s:
- **Density**: about **27.6 per 1,000 su²**, between the Rig's 25.9 and the Rocketman's 31.1. A lone light infantry unit caught takes about 15.8; anything covering the blast takes all 200.
- **Cycle**: Aim 3 s + Firing 0.125 s + Cooldown 0.25 s + Reload 4 s = **about 7.4 s** (was 9.4 s). That is about **27 area damage per second**, or about 3.7 density per second.

## Implementation impact
- Smite Damage → **200**. Reload 6 s → **4 s**.
- Aim (3 s), Firing (2 frames at 16 fps) and Cooldown (4 frames at 16 fps) are unchanged for now. Aim is being confirmed with the user.
- The Blight patch's size is still being asked (1088). Leave it at 96 su until answered.

## Verification
- A Smite missile landing squarely on a large vehicle does 200 to it.
- A Hand of Heaven attacking a building that stays in range launches about every 7.4 s.
