# 0523 — Stop Relaying is labelled "Cancel"; the Lancer's salvo; attack-speed reading confirmed

- **Date**: 2026-11-29T14:25:00-05:00
- **Answers**: Q0227
- **Docs**:
  - `factions/syndicate/units/laser_battery.md > While relaying`, `> Placeholder stats`
  - `factions/colonists/units/lancer.md > AttackAttributes` (new)
  - `systems/combat.md > Multi-hit attacks` (Attack speed)

## What changed and why
- **Q0227:** the user chose the label **"Cancel"** for Stop Relaying's button. It fits 6 characters, and the hint keeps the full name. This replaces 0516's "End Relay".
- **Attack speed:** the user confirmed that a multi-hit attack's HitInterval scales with attack speed (0521).
- **Lancer**, first decisions:
  - its salvo is a multi-hit attack of **3 homing missiles**, all at one target;
  - AttackType HeadDisjointed;
  - TargetDomain **Universal**;
  - **short Aim** and **short Cooldown**, with a **moderately long Reload**.
  
  The rest of its stats follow in a later entry.

## Implementation impact
- **Laser Battery:** "Halt" becomes "Cancel".
- **Lancer:** not ready to build yet.

## Verification
A relaying Battery's V button reads "Cancel", and its hint reads "Stop Relaying".
