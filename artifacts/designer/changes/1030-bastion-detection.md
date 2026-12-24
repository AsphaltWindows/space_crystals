# 1030 — Bastion: detection radius 6 (equal to its sight)

- **Date**: 2026-12-24T21:30:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/bastion.md > Detector`, `> Placeholder stats` (SightRange)

## What changed and why
The user set the Bastion's **DetectionRadius to 6 grid units**, equal to its **SightRange of 6**, which is kept (was 5).

## Implementation impact
New detection radius.

## Verification
- A hidden enemy unit 5.5 grid units from a Bastion becomes visible and targetable to the Bastion's owner.
