# 0931 — Shadebringer: smoke lasts 15 s

- **Date**: 2026-12-23T22:00:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/shadebringer.md > Placeholder stats` (Cover), `> Trail rules` (parked example)

## What changed and why
The user set each piece of **smoke** to last **15 s**, up from 12. Sludge stays at 10 s.

## Implementation impact
- Smoke pieces last 15 s.
- The parked example in 0923 becomes about **31 s** of smoke on one spot from a full tank: 16 s of tank plus the last smoke's 15 s.

## Verification
- Lay a short smoke trail: each piece clears 15 s after it was laid.
