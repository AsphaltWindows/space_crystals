# 0631 — Null Chamber one-off: Urgency (Insight speeds up infantry)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/structures/null_chamber.md > Insight` (movement speed effect), `Research > Urgency`, `Panel`, Placeholder stats
  - Indexes: `README.md`, `factions/syndicate/structures/README.md`

## What changed and why
The user: a second Null Chamber one-off, **Urgency**: with it, **Insight also gives infantry a movement speed buff**.

## Implementation impact
- New Insight effect, Tech gate Urgency: buffed infantry (Agent, Guard, Grenadier) get ×1.2 MaxSpeed (placeholder) for the buff's duration; vehicles and aircraft don't.
- Multiplies with other speed effects like any buff (e.g. a Sonic Grenade slow: ×1.2 × 0.6).
- Running buffs gain it on completion (designer reading). Requirement: none beyond the Null Chamber (designer reading, to confirm).
- Null Chamber panel: Q Premonition, W Urgency, X Cancel Upgrade. Cost 150 SC + 2 Supplies, 960 frames (placeholder).

## Verification
- After Urgency, a Guard leaving the network with Insight moves 20% faster than an unbuffed Guard for 20 s; an Assault Bike leaving at the same time is not faster.
