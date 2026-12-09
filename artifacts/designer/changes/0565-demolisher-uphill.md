# 0565 — Demolisher firing uphill: Range stays 8 (even match)

- **Date**: 2026-12-09T10:00:00-05:00
- **Answers**: Q0244
- **Docs**: `factions/colonists/units/demolisher.md > Range constraint` (Firing uphill)

## What changed and why
User (Q0244 option 2, "for now"): keep Range 8. From low ground against a Plasma or Missile Turret on high ground it is 7 against 7, an even match; it out-ranges every static defense on level ground and from above. The player takes the high ground or accepts the trade. To revisit in the numbers pass (alternatives: Range 9; an uphill exemption for the beam).

## Implementation impact
None: matches the build. 0547's Verification line "the turret can't reach it, even when the turret sits on high ground" holds only when the Demolisher is also on high ground.

## Verification
- Both on low ground, or both on high ground: the Demolisher hits a Plasma Turret from 7–8 GU and the turret can't reply.
- Demolisher on low ground, Plasma Turret on high ground: both fire from 7 GU; neither reaches at 8.
