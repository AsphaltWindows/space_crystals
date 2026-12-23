# 0923 — Shadebringer: trail laid every frame, drain by how much is laid

- **Date**: 2026-12-23T19:50:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/shadebringer.md > Trail rules`, `> Charges and recharging`, `> Both at once`, `> Placeholder stats` (Tank); `systems/mechanics/energy_and_effects.md > Drain toggle` (parameters)

## What changed and why
The user's rule for the trail:
- **Laid every frame near the rear**, stretched over the whole distance moved that frame, so the trail has no gaps at any speed. Parked, it refreshes the same spot every frame.
- **The drain follows how much is laid.** Each frame costs **one grid unit's worth** (the refresh) **plus the distance moved that frame**, so driving uses proportionally more than standing still. The user reasoned that parked, it refreshes the same spot every frame, so a second's drain pays for 32 grid units' worth of laying.
- **Rate**: the user set **12.5 per second per toggle while parked**, and **25 with both on** (both on still costs double). That is **0.390625 per toggle per grid unit's worth**. Each frame costs 0.390625 × (1 + distance moved that frame ÷ 64 su) per toggle.
- The user had asked whether the old rate (10/s) was too cheap, and raised it.

It replaces the flat **10 per second per toggle**, moving or not.

## Implementation impact
- **Laying**: a fresh piece every frame while a toggle is on, covering the distance moved. Check the current piece spacing.
- **Drain**: per frame, by distance moved, as above. The tank is still 200 (250 with Pressurized Tanks), refilling at 10 per second in the network with a Vault.

Designer arithmetic from a full tank of 200:

| | Parked | Driving at 240 su/s |
|---|---|---|
| One toggle | 16 s | about 14.3 s, about 54 grid units of trail |
| Both on | 8 s | about 7.2 s, about 27 grid units of trail |

With Pressurized Tanks, everything is a quarter more: 20 s / 10 s parked, about 67 / 34 grid units driving.

The parked Cover example becomes about **28 s** of smoke on one spot (16 s of tank plus the last smoke's 12 s).

## Verification
- Park with Cover on from a full tank: the tank empties in 16 s.
- Drive at top speed with Cover on: it empties in about 14.3 s, leaving a continuous wall with no gaps.
- With both toggles on, both times halve.
