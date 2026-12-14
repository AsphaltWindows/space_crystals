# 0606 — Carrier: repair and charging may serve the same Talon

- **Date**: 2026-12-13T15:50:00Z
- **Answers**: Q0256
- **Docs**: `factions/colonists/units/carrier.md > Service aboard`

## What changed and why
(user, option a) Repair and charging pick their Talon independently, each by its own rule; both may work on the same Talon at once (e.g. a lone damaged Talon is repaired and charged together). "On different Talons" was the usual case, not a rule; the wording is corrected.

## Implementation impact
- Matches the Director's assumption (two independent picks); no change if built as (a).

## Verification
- One damaged Talon enters an empty Carrier: its HP rises and its charge progresses at the same time; it can leave Charged before being fully repaired.
