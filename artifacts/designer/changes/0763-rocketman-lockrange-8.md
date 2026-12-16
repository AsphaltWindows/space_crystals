# 0763 — Rocketman LockRange 8, equal to its Range

- **Date**: 2026-12-16T22:05:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/rocketman.md > Target Lock` (LockRange), `> Placeholder stats` (Target Lock line)

## What changed and why
Since 0761, the Rocketman's Range is 8, which was more than its placeholder LockRange of 7. The user set LockRange to **8**, equal to Range. This replaces the rule that LockRange was "a bit longer" than Range. A lock no longer reaches further than a normal shot.

## Implementation impact
- LockRange changes from 7 to 8 grid units.
- Everything else about locking stays as written:
  - the lock breaks when the target leaves LockRange or vision, the Rocketman gets a non-Shift order, or the target dies;
  - locked missiles have no MinRange.

## Verification
- Start a Target Lock on an enemy at 8 grid units with vision. The lock completes, and homing missiles fire from 8.
- An enemy that moves beyond 8 breaks the lock.
