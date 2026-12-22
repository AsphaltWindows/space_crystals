# 0007 — How the client plays fire, death and the form change: decided

- **Date**: 2026-12-22T11:20:00Z
- **Answers**: hand-off 0005

## Decided
The contract has the answers (`contract.md > The model's names`, the three items after the stride's clock):
1. **`fire`**: your plan. With `clock = "attack"` and `release = n` (the frame of the cut or the recoil, counted from
   0), the client starts the clip when Aim begins and spreads its frames over the attack itself: those before
   `release` over Aim, `release` at the first tick of Firing, the rest over Firing and Cooldown. The clip lasts exactly
   Aim + Firing + Cooldown, so the Sabre's and the Rifle's timings need no frames of their own. An attack that ends
   early drops the clip for `idle` or `move`. `muzzle` points follow every frame, as for any animation.
2. **`death`**: played once at `fps`, then its last frame held for `hold` seconds (`[animations.death] hold = ...`,
   0 unless given), then the body is removed. How long a body stays is a look: yours and the user's to choose, per
   asset.
3. **The form change**: `convert`, carried by the form changed **to** (the sim gives the unit its new type when the
   change is pressed, and its new form when it ends), its first frame in the other form's pose and its last in its
   own, on its own clock: spread evenly over the change's time (0.25 s), `fps` ignored. Your four frames each way fit.

## For integration
- The client and the render tool learn these clocks when the Legionnaire's `fire`, `death` and `convert` frames are
  handed off (they are queued until then); until that, `fire` and `death` render and are kept, as the contract says.
- The Legionnaires' speed (80 against the design's 176 su a second) comes with the infantry speeds' change, queued.
