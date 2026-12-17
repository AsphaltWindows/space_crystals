# 0815 — Arena: full vision; caster energy set per caster

- **Date**: 2026-12-17T07:30:00Z
- **Answers**: —
- **Docs**: `core/arena.md > Vision and energy`

## What changed and why
This settles the two open points from 0814:
- **Vision**: **both sides see the whole map** in the Arena, "for now". Units that out-range their own sight can therefore fire at full range without a spotter there.
- **Casters' starting energy**: set **per caster by clicking on it** during setup. The user said "maybe", so the interface is open to the Director's proposal. Until changed, a placed caster starts with its normal starting energy (the designer's reading).

## Implementation impact
- The Arena runs without fog of war for both sides, including the combat AI.
- The setup gets an energy control on each placed caster, opened by clicking it.

## Verification
- In an Arena fight, every part of the map is visible.
- A Rocketman fires at 7 grid units with no other unit nearby.
- Click a placed Disciple in the setup and set its energy to 200. It starts the fight with 200.
