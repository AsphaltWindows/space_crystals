# 1059 — Prospector: 200 Space Crystals + 8 Supplies, 25 s

- **Date**: 2026-12-25T07:30:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/prospector.md` (Placeholder stats: Cost); `factions/gdo/structures/factory.md` (Prospector line)

## What changed and why
The user set the Prospector's cost to **200 Space Crystals + 8 Supplies** (was 300 + 8) and its build time to **25 s** (was 30 s).
- It stays the GDO unit with the most Supplies (8; `factions/gdo/overview.md > Supplies` table unchanged).
- Its crystal cost is now below the Artillery Rig's (350 + 5).

## Implementation impact
- Factory: Prospector costs **200 Space Crystals + 8 Supplies**, paid when queued and refunded on cancel. Production takes **25 s** (800 frames at 32 fps).
- **The Factory list had left out the 8 Supplies.** It now shows them. If the build took its cost from that list, add the Supplies.
- Costs remain provisional, like every cost in the numbers pass.

## Verification
- Queueing a Prospector takes 200 Space Crystals and 8 Supplies. It can't be queued with fewer Supplies.
- It rolls out 25 s after production starts.
- Cancelling refunds both resources.
