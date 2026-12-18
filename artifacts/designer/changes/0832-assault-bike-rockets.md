# 0832 — The Assault Bike fires unguided rockets at ground and air

- **Date**: 2026-12-18T09:00:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/assault_bike.md` (intro, the weapon paragraph, AttackAttributes, Refract, placeholder stats)

## What changed and why
The user replaced the Assault Bike's mortar with **unguided rockets** (DoublyDisjointed: they fly to where the target was at the end of Aim and can be dodged). They now hit **both ground and air** (TargetDomain Universal; was Ground).

The reasons:
- The mortar made the Bike too like the Grenadier: the fastest of its kind, ground-only area damage, shots that miss.
- The Syndicate has little early anti-air.
- **Homing was ruled out.** On the fastest unit, homing would let it chase down anything and run from anything.

**Still open:** area or single-target damage, and the rockets' own numbers (damage, projectile speed, timings, range, MinRange).

## Implementation impact
- The Bike can now attack air units. Its shot is a rocket instead of a lobbed shell, still dodgeable.
- Until the rockets get their own numbers, use the mortar's (Damage 120 over 48 su, Range 6, MinRange 1.5, timings as listed).
- Refract still ends when the Bike fires.

## Verification
1. An Assault Bike attacks an enemy aircraft. Its rockets fly at it and hit if the aircraft hasn't moved, but miss one that has flown on.
2. Against ground, a unit that walks away from the aim point dodges the rocket.
