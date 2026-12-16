# 0767 — Mirage costs 25 energy; Empowerment sustains Shrouds

- **Date**: 2026-12-16T23:00:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/disciple.md > Gameplay uses` (Empowerment line), `> Mirage numbers`

## What changed and why
- **Mirage now costs 25 energy** (user; was 50, a designer placeholder). A freshly trained Disciple, which starts with 50 energy, can now cast Mirage and still channel some Shroud.
- **Empowerment is how Shrouds are meant to be sustained** (user). The Shroud's energy numbers stay as they are for now: a full Disciple channels about 44 s, or about 55 s with Fervor. Designer arithmetic: each Empowerment cast adds about 4.4 s of Shroud per Disciple in its circle.

## Implementation impact
- Mirage's energy cost changes from 50 to 25.
- Nothing else changes. All other energy values remain placeholders.

## Verification
A freshly trained Disciple (50 energy) can cast Mirage, then start Shroud with the 25 energy left (Shroud needs at least 10 to start).
