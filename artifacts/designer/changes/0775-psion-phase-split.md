# 0775 — Psion melee phase split

- **Date**: 2026-12-17T00:10:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/psion.md > Placeholder stats` (Attack); `systems/units.md > Infantry relationships > Phase splits` (table row)

## What changed and why
The user accepted the designer's proposed split for the Psion's 1 s melee cycle:

| Phase | Duration | In 1/32 s |
|---|---|---|
| Aim | 0.156 s | 5/32 |
| Firing | 0.125 s | 4/32 |
| Cooldown | 0.3125 s | 10/32 |
| Reload | 0.406 s | 13/32 |

Aim and Firing match the Legionnaire (Sabre). Unlike the Sabre, whose cycle is half Cooldown, more of the Psion's cycle is Reload than Cooldown. So after each swing the Psion is free to move or blink sooner.

## Implementation impact
This replaces 0774's interim placeholders (4 / 4 / 2 / 6 frames at 16 fps).

## Verification
After a swing lands, the Psion can take a Move order after 0.3125 s, not after the rest of the cycle. Its next swing comes 1 s after the previous one.
