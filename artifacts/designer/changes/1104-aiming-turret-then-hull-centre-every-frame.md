# 1104 — Aiming for every unit: turret first, then hull; always at the centre; fire when the footprint is on the line. Demolisher 0°.

- **Date**: 2026-12-25T16:31:00Z
- **Answers**: —
- **Docs**:
  - `systems/controls/command_behaviors.md > AttackingObject > Algorithm` (step 2: new "Aiming" bullets)
  - `systems/units.md > TurretAttributes` (Aiming; TurnAngle 0)
  - `systems/mechanics/damage_ramp.md` (the 0° case of "leaves the turret's arc")
  - `factions/colonists/units/demolisher.md > TurretAttributes`

## What changed and why
The user set the **Demolisher's turret to 0°**: "the whole vehicle is a giant tube on treads; the treads have to aim it". The user preferred 0° to a 10° tolerance, provided it doesn't needlessly break contact. To guarantee that, the user set an **aiming rule for every unit**:
1. **Turret first, then hull.** A unit aims with its turret where the arc allows. When the target is beyond the arc, it turns its hull to bring it within reach. Units with no turret, or a 0° turret, always aim with the hull.
2. **Always towards the target's centre, every frame.** While attacking, the turret or hull keeps turning towards the target's centre every frame, at its own turn speed. Drift is corrected as it happens, not only at each Aim phase.
3. **It may fire whenever any part of the target's footprint is on its line of fire**, the straight line along its current aim. Hitting part of the footprint only gives permission to fire; the aim keeps homing on the centre. For a 0° turret, "within the arc" means its line straight ahead crosses the target's shape.

Two designer readings, confirmed by the user:
- **Hull aiming is for attacking only.** A unit on a plain Move keeps its hull on its path, and only its turret fires.
- **What a shot hits is unchanged.** Beams hit the target, and projectiles go to where the target was. The rule only decides when a unit may fire.

**For the Demolisher**:
- TurnAngle 60° → **0°**, and it has no turret TurnRate. Its hull's spin aims it.
- Its damage ramp resets when its line straight ahead no longer crosses the target.
- Big or close targets are easy to hold. A lone infantry unit far away (a degree or two wide) is held only by constant hull tracking. Units circling it faster than its hull turns keep its damage low.

## Implementation impact
- **Every attacking unit with a limited arc**: if the target goes beyond the turret's arc, the hull turns to bring it back. The previous behaviour (re-planning the approach) remains for when the target leaves Range or the hull can't follow.
- **Tracking**: the turret, or the hull for 0° and turretless units, steers every frame towards the target's centre.
- **Fire permission** is checked against the current line of fire crossing the target's shape, rather than the centre being in the arc. "Within the arc" for target choice (any part of the shape inside the arc, Q0273/Q0279) is unchanged.
- **Demolisher**: a 0° weapon fixed to the hull, aimed by hull tracking under its turning law. Under law F it can't turn at full speed, so tracking while driving makes it slow down. Its size, treads and spin are set later in its pass.
- **Not affected**: what a beam or projectile hits; a unit on a plain Move (its turret only).

## Verification
- **Sideways drift**: a Demolisher attacking a building keeps firing while the building is anywhere on its forward line. Nudge it sideways by a collision; it re-centres without its ramp resetting, as long as the line still crosses the building.
- **Slow crossing**: a Demolisher attacking an infantry unit walking across its front at range turns its hull to follow and keeps firing.
- **Fast crossing**: a unit circling it fast at close range slips off its line and resets the ramp.
- **Turret beyond its arc**: a turret unit (e.g. a Lancer) whose target moves beyond its arc turns its hull to keep it, rather than stopping fire.
- **Plain Move**: a turret unit on a plain Move doesn't turn its hull towards targets; its turret fires at what it can reach.
