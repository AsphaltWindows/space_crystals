# 0725 — Infantry toughness: Cults infantry settled at 45 HP / 0 armour; HP and armour orderings

- **Date**: 2026-12-16T05:25:07Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Toughness`; `factions/cults/units/recruit.md`, `militant.md`, `gunner.md` (MaxHP, armour settled); `factions/gdo/units/rocketman.md` (MaxHP, armour); `factions/syndicate/units/agent.md`, `grenadier.md` (armour); `factions/gdo/units/peacekeeper.md`, `factions/syndicate/units/guard.md` (armour note)

## What changed and why
The user set toughness. This is per unit, not per cost, since costs aren't comparable across factions.
- **Recruit, Militant, Gunner**: the softest. **MaxHP 45, PointArmor 0, FullArmor 0, all settled.**
- **Rocketman**: **MaxHP 50–55, 60 at most**, and **armour 0**. 55 is the designer's pick within that range. This replaces 45 HP with 1 / 1 armour.
- **Peacekeeper and Guard**: armour 1.
- **Agent and Grenadier**: very similar to each other. **Armour 0** (was 1 / 1), and **more HP than the Peacekeeper**.
- **Guard**: **more HP than the Agent and Grenadier**.
- **Colonists**: still open. Shields add an ambiguous amount of toughness.

## Implementation impact
- **Values changed**:
  - Rocketman: MaxHP 45 → 55, armour 1 / 1 → 0 / 0.
  - Agent and Grenadier: armour 1 / 1 → 0 / 0.
- **Already fit**: Peacekeeper 50 / armour 1, Agent 75, Grenadier 70, Guard 80 / armour 1. The numbers pass should bring the Agent and Grenadier closer together.
- **Settled values** (never to be retuned without the user): Recruit, Militant and Gunner at 45 HP and 0 / 0 armour.

## Verification
- A Rocketman has 55 HP and takes full damage from every hit.
- Agents and Grenadiers take full damage too.
- A Militant's hits on a Peacekeeper or Guard lose 1 each to armour.
