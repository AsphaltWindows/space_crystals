# 0640 — Gun Tuning level requirements: Junkyard, then Grease Pit

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/structures/gunworks.md > Research > Level requirements`

## What changed and why
The user: Gun Tuning **level 2 requires a Junkyard**, **level 3 a Grease Pit** (each besides the previous level). Replaces the TBD from 0637.

## Implementation impact
- Gun Tuning 2 greyed "Requires a Junkyard", Gun Tuning 3 "Requires a Grease Pit", until one is finished. Checked when queued only.

## Verification
- With a Gunworks but no Junkyard, after level 1 completes, level 2 is greyed with the reason; build a Junkyard and it can be queued. Level 3 likewise needs a finished Grease Pit.
