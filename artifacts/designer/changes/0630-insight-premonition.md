# 0630 — Null Chamber: the buff is named Insight; Premonition unlocks its damage reduction

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/structures/null_chamber.md > Insight (the Null Chamber exit buff)` (renamed section, tech gate), new `Research > Premonition`, `Panel`, Placeholder stats
  - `systems/combat.md` (DamageModifierOrder mention), `systems/mechanics/energy_and_effects.md`, `factions/syndicate/units/prism.md` (name)
  - Indexes: `README.md`, `factions/syndicate/structures/README.md`

## What changed and why
The user:
- The Null Chamber exit buff is named **Insight**.
- New one-off **Premonition** at the Null Chamber **unlocks Insight's damage-taken reduction**. Without it, Insight gives only detection and the sight bonus.

## Implementation impact
- **Changes existing behaviour**: the 20% pre-armour damage reduction is no longer part of the buff by default; it is **Tech gate: Premonition**. Detection and +2 sight are unchanged.
- Buffs already running gain the reduction when Premonition completes (designer reading; Shared Rules 1).
- Null Chamber gains a research panel: Q Premonition, X Cancel Upgrade; queue 5.
- Placeholder: 150 SC + 2 Supplies, 960 frames. Requirement: none beyond the Null Chamber (designer reading, to confirm).

## Verification
- Without Premonition: a Guard leaving the network with a Null Chamber owned detects hidden units and sees farther, but takes full damage.
- After Premonition: the same Guard takes 20% less damage (before armour) for the buff's duration; a Guard already buffed when it completes gains the reduction at once.
