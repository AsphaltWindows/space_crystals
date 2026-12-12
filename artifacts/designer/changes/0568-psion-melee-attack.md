# 0568 — Psion: strong melee attack

- **Date**: 2026-12-12T12:00:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/psion.md` > intro, AttackAttributes, Placeholder stats (Attack, ObjectInterfaceState); `factions/colonists/structures/fusion_core.md` > Research; `factions/colonists/units/README.md`; `README.md`

## What changed and why
The Psion's attack, left TBD in 0567, is decided (user): a **strong melee attack**, **slower than the Legionnaire (Sabre)'s but with more damage per hit**, and a relatively low cooldown, so the Psion is a real fighter between its abilities. Its kit pulls it in close: Phase Shift next to a vehicle, Disable it (a disabled vehicle can't fire back), and cut it down. The attack is general-purpose, not limited to vehicles.

- FullyConnected (Melee), reach 8 su (as every melee attack); TargetDomain Ground; SingleTarget; no Attack Ground.
- Upgraded by the Fusion Core's energy weapon upgrades, as the Sabre's melee weapon (**designer reading**).

## Implementation impact
- Replaces 0567's "no attack for now": the Psion now gets AttackAttributes and the full **BasicCombatUnitInterfaceState** (Q Move, E Hold Position, A Attack, S Patrol, X Stop; no Reverse, no Attack Ground), plus its abilities R Disable, F Phase Anchor / Phase Shift, D Preserve (unchanged; D is free because melee has no Attack Ground). Right-click on an enemy is now Attack.
- It auto-acquires and attack-moves like any melee combat unit.
- Placeholder numbers: Damage **30 per hit**; **Aim 4, Firing 4, Cooldown 2, Reload 6** = one hit every 16 frames (1 s), 30 DPS before armor (Sabre: 15 per 12 frames, 20 DPS).

## Verification
- Select a Psion: the panel shows A Attack alongside R/F/D; right-clicking an enemy ground unit makes it walk up and strike in melee.
- Each hit deals 30 (minus armor), one hit per second; slower but harder-hitting than a Legionnaire (Sabre) beside it.
- It can't attack aircraft; it attacks a Disabled vehicle normally while holding the tether.
- With a Fusion Core energy weapon upgrade, its hits gain the upgrade bonus.
