# 0750 — Agent cycle 0.875 s

- **Date**: 2026-12-16T19:50:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Attack feel` (Anchor); `factions/syndicate/units/agent.md` (timing notes)

## What changed and why
The user set the Agent's pistol cycle to **0.875 s**. At 5 per shot, that is about **5.7 DPS**, or 4.6 against armour 1. That is below the Militant's 6.4, in keeping with a worker's self-defence weapon.

## Implementation impact
- **Agent cycle: 0.875 s** (14 frames at 16 fps). The current placeholder phases add up to 1.25 s and must change. Most of the cycle stays Reload (very microable).

## Verification
- An Agent on an unarmoured dummy deals 5 every 0.875 s.
