# Q0352 — A corner-first Drone going round a Drone that isn't gathering loses its speed on every contact

- **Date**: 2026-12-26T07:22:09-05:00
- **Blocking**: no. Proceeding on the rules as written: a Drone meets a non-gathering Drone on contact, takes the contact step, and is pushed clear with its speed lost when its turn is cut. The three tests below stay set aside meanwhile.
- **Docs**: `factions/colonists/units/drone.md > Silhouette`, `> Gathering Drones pass through each other`; `systems/units.md > UnitCollision > Collision Response (Un-sticking)` (A blocked turn pushes the vehicle clear; The push kills the vehicle's speed), `> Ground Collision`

## Question
Since the Drone flies corner first (its 36 × 36 square turned 45°), a Drone going round another Drone that isn't gathering loses most of its pace there. Is that acceptable, or should one of the rules change for it?

## Context
Gathering Drones pass through each other, so mining at saturation is unaffected: the Colonists' gathering soak tests still pass. The slowdown happens only when a Drone meets one that isn't gathering:
- a gathering Drone going round an idle Drone parked in its strip (an enemy's, which never yields; an own idle Drone yields and is fine);
- a Drone on a Move order passing a Drone that is mining.

Units don't plan round each other: they meet on contact and step aside along the face they met. With the diamond, the face is at 45° to the gatherer's way. The Drone thrusts mostly forwards (345.6 forward against 115.2 sideways), so edge to edge against a diamond it can't turn. Its turn is cut, the push clears it, and the push kills its speed. It then creeps at about 0.5 su a tick for about 23 ticks before the step swings it some 60 su wide. With the old axis-aligned square, the step was a clean sideways slide.

Measured, in loads a minute delivered by one gathering Drone round an enemy Drone parked in its strip (12 with nothing in the way):
- parked half across its way: **9** (11 with the old square);
- parked at offsets of 0, ±1, ±4, ±8 and 16 su: **3 to 6**, where the old square managed 9 or more at every offset;
- a Drone on a Move order sent through where a Drone is mining either shoves the miner or doesn't get past. With the old square it went round without touching.

We tried four fixes in the contact handling. The best (stepping to the side across its move, and ending a step that gets no nearer) gives the numbers above. Getting back to the old numbers would need the Drone to avoid the contact in the first place. That means planning round standing units, which the design leaves out: units are the collision's to meet.

## Options
- **(a) Accept it.** It only matters when a Drone meets a Drone that isn't gathering, and an enemy Drone parked in your mining strip is a legitimate nuisance. Nothing changes; the three tests are rewritten to the measured numbers.
- **(b) Drones keep their speed when pushed off another unit.** A hover vehicle can thrust sideways, so the speed loss could apply only against terrain and structures, or not apply to hover vehicles against units at all. This is a small change to the push rule for hover vehicles.
- **(c) A Drone steers round a standing unit it sees ahead before touching it.** This is new local avoidance, deterministic. It is a moderate change and touches every unit's movement unless it is limited to hover vehicles or to Drones.
- **(d) Drones pass through every own Drone, not only gathering ones** (an own idle or moving Drone too). This doesn't help with an enemy's parked Drone.
