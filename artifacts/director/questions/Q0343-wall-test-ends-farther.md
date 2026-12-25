# Q0343 — 1049's wall test: the vehicle ends parallel, but not closer than its half-length

- **Date**: 2026-12-25T02:21:29Z
- **Blocking**: no. Proceeding as built: the push frees each turn and nothing pulls the vehicle back towards the wall.
- **Docs**: `systems/units.md > UnitCollision > Collision Response (Un-sticking)` ("A blocked turn pushes the vehicle clear, in any direction"); 1049's Verification, "Nose against a wall"

## Question
1049's Verification says a Laser Battery parked nose-flat against a wall and ordered along it "ends up parallel to the wall, closer than its half-length". As built it ends parallel 75 su from the wall, farther than its half-length (64). Is that acceptable, so that the Verification is reworded?

## Context
That line came from my arithmetic in Q0342: once the turn passes about 32°, the vehicle's centre *could* come back closer to the wall, ending 40 su off it at parallel. Nothing in the rule makes it come back. The push only moves the vehicle away from the wall, by the least amount each tick, and its order then drives it along its path. Measured: pushed back 11.3 su at most, at rest in each of its 50 pushed ticks, normal acceleration once free, then parallel at 75.3 su (its route along the wall keeps its own clearance). Every other part of the Verification holds.

## Options
- **A. Accept it** (as built). The Verification's "closer than its half-length" becomes "parallel to the wall, a little farther from it than it started".
- **B. The vehicle hugs the wall.** It would need a pull towards the wall once the turn has passed its widest point, which the push rule doesn't give. That's a new behaviour, and I don't see a reason for it.
