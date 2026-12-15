# 0656 — Colonists research: no building requirements; gated by resource types

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/structures/README.md > Tech Model > Upgrade Layout`

## What changed and why
The user: Colonists research levels have **no building requirements** (only the previous level); they are **gated by resource types**: higher research costs refined resources (Essence, Flux, and Alloys for some research), fitting the Colonists' economy-gated tech model. Exact resources and amounts per technology: numbers pass (user).

## Implementation impact
- Level n+1 is queueable once level n completes, with no other building check.
- Costs placeholder until the numbers pass (to be given with the technologies).

## Verification
- With a Fusion Core alone, a line's level 2 can be queued once level 1 completes (if affordable).
