# 1080 — Hand of Heaven: look, firing pose, and a fixed 4 s parabolic flight

- **Date**: 2026-12-25T11:20:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/units/hand_of_heaven.md`: new Look paragraph (vehicle, style, firing pose); AttackAttributes ("Flight: a parabola with a fixed flight time"; phase profile); Placeholder stats (FlightTime replaces ProjectileSpeed)
  - `systems/combat.md > ProjectileSpeed` (new exception)

## What changed and why
The user gave the Hand of Heaven's look and changed how its missile flies. This starts its treaded-vehicle numbers pass.

**Look** (for the Art Director):
- A **longer treaded vehicle**, laid out kind of like the Laser Battery, in the Cults' **rugged, scavenged** style, carrying a **ballistic missile launcher**. The user's reference: "a more rugged version of the mobile launchers Russia has these days".
- **One rigid vehicle.** The user first said a semi-truck on treads, then changed it.
- **Not a lot of armour plating.** The Bastion's brazed sheets are the Bastion's own.

**Firing pose:**
- The missile travels lying down and is **raised during the Aiming phase**, which stays **quite long**, then launches.
- As a designer reading (look only), the empty launcher lowers again as it drives off and reloads.
- Raised, the missile counts as a raised barrel for Drawn Size, so it is exempt from the 8 su overhang (1077).

**Flight:**
- The missile flies a **parabolic arc** and lands **4 s after launch, whatever the distance** ("let's start at 4 seconds").
- This is a second exception to "travel time depends on distance" (`combat.md`), after the Specter's bomb. A close shot gives the target as long to dodge as one at full range.
- The user assumed nothing else is that slow, among units with settled stats. By designer check, every settled projectile lands in **under 1 s** even at full range; the Grenadier's throw and the Raptor's and Warden's missiles take about 0.6 s. Among the still-provisional per-frame placeholders the slowest is about 2 s (the Hornet's, at its full 7 grid units), and the Specter's bomb falls 1.5 s.

## Implementation impact
- **ProjectileSpeed (128 su/s) is replaced by FlightTime 4 s.** The missile's horizontal speed is distance ÷ 4 s, from about 64 su/s at MinRange (4) to about 224 su/s at Range 14. Landing is still at the spot locked at the end of Aiming (DoublyDisjointed, no homing).
- **The arc is a parabola.** Its height is the Art Director's and Director's. With a fixed time and constant gravity the peak height is the same at every distance, if that helps.
- Unchanged: it can't be shot down, it hits ground only, it can be fired at the ground, the Blight payload uses the same flight, and the reveal happens when it lands.
- **Turret arc**: it is still the 20° placeholder; the user wants almost no rotation, with aiming done by turning the vehicle, and the exact arc is being set.
- **For the Art Director**: the raise animation must fit the Aim time (3 s placeholder, to be reviewed), and the missile in flight is a parabolic arc lasting 4 s.

## Verification
- Fire at a target at MinRange and another at full Range. Both missiles land 4 s after launch.
- The missile visibly arcs up and comes down.
- During Aiming the launcher raises the missile, and after launch it lowers.
