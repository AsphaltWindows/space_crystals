# 0774 — Psion melee: 25 damage, 1 s cycle

- **Date**: 2026-12-17T00:05:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/psion.md > Placeholder stats` (Attack)

## What changed and why
The user found 30 damage per hit "a bit excessive" and lowered it to **25**. The **1 s cycle** stays, so the Psion does 25 DPS before armor, about 1.8 times the Legionnaire (Sabre)'s. The user also asked for **more of the cycle in Reload than in Cooldown**, compared with the Sabre (whose cycle is half Cooldown). The exact split hasn't been set yet.

## Implementation impact
- Damage per hit changes from 30 to 25. The cycle stays at 1 s.
- Keep the old phase placeholders until the split arrives (Aim 4, Firing 4, Cooldown 2, Reload 6 frames at 16 fps).

## Verification
- A Psion hits once per second for 25.
- It kills a Peacekeeper (75 HP, armour 1, so 24 per hit) in 4 hits.
