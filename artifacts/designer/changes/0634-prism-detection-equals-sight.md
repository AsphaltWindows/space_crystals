# 0634 — Prism: DetectionRadius equals its SightRange

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/units/prism.md > Detector`

## What changed and why
The user: a Prism's **sight range and detection range are the same**. DetectionRadius is now defined as its SightRange (6 grid units placeholder), replacing the designer placeholder of 5 (0591). Prism-specific; not a rule for other detectors.

## Implementation impact
- Prism DetectionRadius 5 → 6, and tied to SightRange: any change to the Prism's SightRange (e.g. a coming Orbital Command research) changes detection equally.

## Verification
- A hidden enemy (e.g. a refracted Assault Bike) 5.5 grid units from a Prism is revealed and targetable; at 6.5 it is not.
