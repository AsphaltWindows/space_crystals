# 0993 — A blast centred on a unit counts as side-on; Artillery Rig 600 HP, PointArmor 2

- **Date**: 2026-12-24T08:45:00Z
- **Answers**: —
- **Docs**: `systems/combat.md > DirectionalArmor` (new rule), `factions/gdo/units/artillery_rig.md > Placeholder stats`

## What changed and why
- **Gap closed in directional armour**: for AoE, the direction is from the blast's centre to the target. When the blast lands **exactly on the unit's centre**, there is no direction, so it now counts as **side-on (× 1.0)** (user, option A). The designer had also offered the attacker's direction.
- **Artillery Rig: MaxHP 600** (was 180), **PointArmor 2** (was 3), so FullArmor is about 77 by the area rule (×38.6).

  Designer arithmetic for a Rig shell (750 over 96 su) on another Rig, after armour:
  - centred: about 471, side-on;
  - side edge: about 294;
  - back edge: about 251;
  - front edge: about 151.

  So a centred hit no longer kills it outright. Two hits do.

## Implementation impact
- AoE damage against a unit whose centre is exactly the blast's centre uses the side multiplier.
- New HP and armour for the Rig.

## Verification
- A shell landing exactly on a stationary Rig's centre does about 471 to it.
- A Rig shows 600 HP.
