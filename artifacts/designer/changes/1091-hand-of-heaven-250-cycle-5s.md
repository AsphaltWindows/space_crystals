# 1091 — Hand of Heaven: 250 damage, 2 s aim, 5 s cycle

- **Date**: 2026-12-25T13:20:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Placeholder stats: Attack damage; phases)

## What changed and why
**This replaces 1089.** The user's "4 second reload" meant a 4 s total cycle, not the reload. 1089 recorded it as the reload, and the user then judged 4 s total too short. After comparing the longest aims in the game (Gunner 0.5625 s, Artillery Rig 0.5 s), the user set:
- **Damage 250** over the 48 su radius (was 200 in 1089);
- **AimDuration 2 s** (was 3 s). It is still by far the longest aim, and the missile is raised during it;
- **Whole cycle 5 s** (was about 9.4 s before 1089).

The split of the rest is a designer reading:
- **Firing 0.125 s** (4/32) and **Cooldown 0.25 s** (8/32): the old 2 and 4 frames at 16 fps, kept short so it can drive off at once;
- **Reload 2.625 s** (84/32): the remainder.

Designer arithmetic:
- density about **34.5 per 1,000 su²**, the most concentrated repeated blast (Rocketman 31.1);
- a lone light infantry unit caught takes about 19.8;
- about **50 area damage per second**, or about 6.9 density per second, the same as the Grenadier's but from Range 11.

## Implementation impact
- Smite Damage → **250**.
- Phases: Aim **2 s**, Firing **0.125 s**, Cooldown **0.25 s**, Reload **2.625 s**: one missile every **5 s**.
- **1089's "Reload 4 s" is void.**
- The flight (a fixed 3 s) is not part of the cycle: the launcher reloads while the missile flies.
- **For the Art Director**: the raise animation must fit the 2 s Aim.
- The Blight patch's size is still being asked. Leave it at 96 su until answered.

## Verification
- A Hand of Heaven attacking a building in range launches every 5 s.
- Each missile lands 3 s after launch.
- The missile is visibly raised over 2 s before each launch.
- A Smite missile landing squarely on a large vehicle does 250 to it.
