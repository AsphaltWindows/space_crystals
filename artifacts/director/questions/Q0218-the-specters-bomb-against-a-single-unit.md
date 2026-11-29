# Q0218 — The Specter's bomb against a single unit

- **Date**: 2026-11-29T07:10:00Z
- **Blocking**: no. Built as the docs have it; the golden `syndicate_specter` works around it.
- **Docs**: `systems/combat.md > AoEDamage` (the damage share); `factions/syndicate/units/specter.md > Placeholder stats` and `> Attack orders and ammo`, its "After it bombs" and its example

## Question
With the placeholder stats, the Specter's one bomb takes only about 10 HP off a lone infantry unit. Is that intended, or should the bomb (or its stats) be able to kill a unit it is sent to Attack?

## Context
- **The AoE share rule:** a unit's damage share = Attack Damage × (unit overlap area / AoE area). A unit takes the full damage only if its footprint covers the whole circle.
- **Measured in the sim** (phase SAc), with the Specter's 400 damage over its 80 su circle:
  - a full-HP Peacekeeper took about 10.5;
  - a Militant took about 11.5.
  The Specter then flew home with the target alive, as the doc's rule for a surviving target has it.
- **The Specter doc's example** is Attack a target, then shift-queue a Move: "If the bomb kills the target, it flies the Move". With these numbers that branch is reached only against a target already nearly dead. The golden reaches it by having a Guard shoot the target down to 4 HP first.
- A large building takes a much bigger share, since its footprint covers more of the circle. The bomb as it stands reads as a weapon against buildings and clumps of units, not against a single unit.

## Options
1. **Intended:** the Specter is for buildings and clumps, and killing a lone unit takes a damaged one. Nothing changes.
2. **Stats at playtest:** the rule stays, and the bomb's damage or radius is tuned later. A smaller radius gives a lone unit a bigger share (a 40 su circle gives four times the share).
3. **A different rule for this bomb:** for example, its target takes the full damage and the others in the circle take their shares.
