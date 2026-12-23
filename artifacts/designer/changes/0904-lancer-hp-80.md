# 0904 — Lancer MaxHP back to 80

- **Date**: 2026-12-23T02:50:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/lancer.md` (placeholder stats: MaxHP); `systems/units.md > Light vehicle relationships > Toughness`

## What changed and why
The user lowered the Lancer's MaxHP from 85 back to **80**. With **20 Shields**, that's 100 in all. This came after checking that a Seeker's Last Resort (250 over 64 su, 0903) doesn't one-shot it.

Worst case, touched on the side: about 82 damage, 20 to the shields, about 55 to HP after armour. That leaves about **25 HP** (designer arithmetic, before directional armour).

## Implementation impact
Lancer MaxHP 85 → 80. This supersedes 0864/0865's 85.

## Verification
A fresh Lancer shows 80 HP and 20 Shields.
