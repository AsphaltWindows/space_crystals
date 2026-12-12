# 0582 — Preserve always clears the Psion's orders

- **Date**: 2026-12-12T16:50:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/psion.md > Preserve`; `systems/mechanics/stasis.md > Rules` (Orders)

## What changed and why
Following 0581 (a queued Preserve drops the orders behind it), the user decided that **Preserve pressed without Shift also clears the Psion's orders**. Preserve always leaves the Psion idle when its stasis ends, queued or not.

## Implementation impact
- An immediate Preserve clears the Psion's current orders and queue (instead of resuming them after stasis, per the general stasis rule).
- The general stasis rule is unchanged for a Stasis Shield cast on a unit (including a Psion): its orders resume.
- **Designer reading**: orders given to the Psion during its Preserve stasis are held and carried out after, as in any stasis.

## Verification
- Order a Psion to walk across the map, press D mid-walk: after 3 s of stasis it stands idle.
- Give it a Move during the stasis: it carries that out when the stasis ends.
- Stasis Shield an own walking Psion: it resumes walking afterwards.
