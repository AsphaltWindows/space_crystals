# Q0346 — At 160 su/s the Demolisher coasts into a Bunker's reach before it stops

- **Date**: 2026-12-25T14:16:49Z
- **Blocking**: no. Proceeding with the rules as written; the test that checks the Range constraint against a Bunker of Rocketmen is set aside until this is answered.
- **Docs**: `factions/colonists/units/demolisher.md` (Range constraint (keep when tuning); its SpeedTurnRadiusMovement and Deceleration lines), `systems/controls/command_behaviors.md > AttackingObject` (step 3's stop; Pursuit braking and its Margin), `systems/combat.md > Range Measurement`

## Question
Ordered to attack a Bunker of Rocketmen from far off, a Demolisher at its new top speed (160 su/s) only starts braking once the Bunker is in its Range, and it coasts about 50 su further in before it stops: inside the Rocketmen's reach, where they kill it. Should an attacking vehicle stop at the edge of its Range when the target isn't moving, or is the coast accepted, or should the Range constraint change?

## Context
The Range constraint says the Demolisher out-ranges every static anti-ground defence on its level, "8 against 8 is still a win", because Range is measured from the attacker's centre to the target's edge. Worked out for a 2 × 2 Bunker (at least 64 su from its centre to its edge) and the 80 × 56 Demolisher coming head-on (40 su from its centre to its nose):

- the Demolisher reaches the Bunker from up to 512 + 64 = **576 su** centre to centre;
- the Rocketmen reach the Demolisher from up to 512 + 40 = **552 su**;
- so there is a band about **24 su** deep (about 15 su at the Demolisher's worst angle) where it hits them and they can't hit it.

The approach today, as written: Pursuit braking (the Demolisher has a turret) keeps full thrust until braking would leave the target inside Range minus the Margin (1/16 s at top speed, 10 su), then brakes; against a target that doesn't move it "stops as before (coasting in a little inside Range)". The Demolisher's Deceleration is still its per-frame placeholder, 1 su a frame per frame at 16 fps, about 256 su/s². From 160 su/s that is a 0.625 s stop over **50 su**. It starts braking at about 566 su and stops at about 516, some 36 su inside the Rocketmen's 552. At the old top speed the coast was about 12 su and it stopped inside the band.

A faster stop doesn't fix it on its own. At 384 su/s², the rate 1069 calls the treaded standard, the coast is still about 33 su. Keeping inside a 24 su band from 160 su/s needs a stop well under 0.2 s.

The same happens to any fast vehicle whose design relies on a narrow Range margin, but the Demolisher is the one the design gives a constraint for.

## Options
- **A. Stop at the edge for a target that isn't moving.** An attacking unit whose target stands still plans its stop so it comes to rest with the target just inside Range. The speed plan already brakes in time for corners and the path's end, so it can. Pursuit braking stays as written for a moving target. The Demolisher then stops about 10 su inside its Range, outside the Rocketmen's reach, and the constraint holds without micro. It changes where every vehicle stops against buildings and standing units (closer to the edge of its Range), and many tests' stopping points.
- **B. The coast is accepted.** An attack order brings a fast vehicle up to 50 su inside its Range. To fight from beyond a Bunker's reach, the player stops the Demolisher short with a Move and then attacks. The constraint holds only with that micro. No code change.
- **C. A wider Range margin.** Keep the coast, and give the Demolisher enough extra Range (or the Bunker less) that 50 su of coast still leaves it outside the Rocketmen's reach, e.g. Range 9 against the Bunker's 8. It's a numbers change, and it shifts every other matchup in the Range constraint.
