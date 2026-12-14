# 0649 — Empowerment research requires a Shrine

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/structures/temple.md > Research (one-offs) > Empowerment`, panel

## What changed and why
The user: the Temple's **Empowerment** research **requires a Shrine**. Replaces 0648's "nothing beyond the Temple (designer reading)".

## Implementation impact
- Temple R: Empowerment greyed "Requires a Shrine" until a Shrine is finished; checked when queued only.

## Verification
- With a Temple and no Shrine, R is greyed with the reason; once Recruits finish a Shrine, it can be queued.
