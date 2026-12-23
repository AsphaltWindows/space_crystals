# 0971 — Warden minimum range: 2 grid units

- **Date**: 2026-12-24T04:55:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > Placeholder stats` (Torpedoes)

## What changed and why
The user set the torpedo's **MinRange to 2 grid units** (was 1). Why:
- At its new size, 112 × 80, a torpedo has to land at least about 104 su from the Warden's centre to miss its own hull.
- At a minimum of 1 it could hit itself for up to about 37 per shot (designer arithmetic).
- At 2, its blast stays off itself with a margin, and it has a real blind spot up close, which fits "it requires close-range support".

## Implementation impact
- The Warden can't target anything closer than 2 grid units.
- Range is still 6, a placeholder.

## Verification
- An enemy within 2 grid units of a Warden can't be targeted by it.
- A Warden never damages itself with its own torpedoes.
