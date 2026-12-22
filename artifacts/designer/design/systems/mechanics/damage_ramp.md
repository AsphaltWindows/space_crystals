# Mechanic: Damage Ramp (beam held on one target)

(Mechanics doc, 2026-12-06; user. Defined independently of any unit. First user: the Colonists **Demolisher**; the Lancer's beam ramps **per hit** instead (factions/colonists/units/lancer.md, user 2026-12-22).)

An attack whose damage **grows the longer it stays on a single enemy** (user, 2026-12-06).

## Rules
- **Grows with time held** (user: by time, not by hit count): each hit deals **Damage × RampMultiplier**, where the multiplier rises **smoothly** (linearly; designer placeholder shape) from **1** to a **cap** with the **time the attack has been held on that target**.
- **Time held** starts at the attack's **first hit** on that target (designer reading) and counts frames continuously while it stays on it, through every phase of its cycles (Aim, Firing, Cooldown, Reload).
- **Parameters**: **RampTime** (frames from the first hit to the cap) and **RampCap** (the maximum multiplier).
- **Resets instantly** (user, 2026-12-06) to 1 whenever the attack **leaves that target**: it switches to another target; the target is destroyed, or leaves range or vision (systems/controls/command_behaviors.md > AttackingObject); the target **leaves the turret's arc** (user, 2026-12-07; Q0233: outside the TurnAngle the beam is off it, so the attack has left it, even if the hull then turns to bring it back); or the unit is given any other order that ends the attack (Stop, Move, a new Attack **on another target**, a mode or carrier change). The next target starts again from 1. (Rejected: a ramp that drains down gradually.)
- **Not a reset** (designer reading): an **Attack order on the target the attack is already held on** (Q0236: the attack doesn't leave its target, and its sequence runs on, systems/combat.md > Aiming; so re-clicking the target by habit costs nothing); the target staying the same through an AttackMove or Patrol that keeps attacking it; the turret keeping it in arc while the vehicle moves. (Leaving the arc is a reset, above. Rejected for it: the ramp kept while the hull turns, and a paused ramp. Leaving the arc resets so that **flanking and circling** a narrow-turret ramp unit is real counterplay.)
- **Upgrades and armor**: the ramp multiplies the weapon's Damage **including** attack upgrades (designer reading); armor then applies to the result as for any hit (systems/combat.md > Damage Calculation).
- **Attack speed** (systems/combat.md > AttackSpeed) changes how many hits land, not the ramp's time.
- **Shown**: the beam is drawn as a **constant line** to the target while the attack is held, as the Syndicate Laser Battery's (factions/syndicate/units/laser_battery.md); its look may grow with the ramp (visual only; HUD pass).

## Used by (index only)
Colonists Demolisher (factions/colonists/units/demolisher.md).
