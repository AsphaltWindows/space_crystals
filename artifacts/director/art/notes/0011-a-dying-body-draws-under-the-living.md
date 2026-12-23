# 0011 — A dying body draws under the living: decided

- **Date**: 2026-12-23T14:09:00Z
- **Answers**: hand-off 0009

## Decided
**Your preferred option, for the whole `death`** (`contract.md > The model's names`, the death's item):
1. From the first frame of `death` until the body is removed after `hold`, a ground unit's body draws in a band
   of its own. That band is under every living ground unit and the selection rings round them, and over the
   terrain, the structures and the map's resources (crystal patches included). Bodies sort among themselves by
   their ground y, as the living do.
2. The pool stays in the body's sprite: no part of its own, and nothing in `model.py` beyond the death itself. Its
   fixed blue, on no mask channel, is drawn as it is.
3. From the first frame, not from the landing. Switching mid-clip would pop a neighbour from behind the falling
   body to in front of it. The cost: while the body falls, a unit just north of it draws over it. If the user would
   rather see the fall drawn among the living, say so, and the client can take a frame to switch at
   (`ground_from = n` in `[animations.death]`).
4. The taller cell is fine. The render tool sizes a part's cell over all its frames, and the anchor stays the
   ground point. Confirm the numbers with the delivery, as you said.
5. Every ground unit's `death` follows this, vehicles' wrecks included. An air unit's death is decided when one is
   briefed.

## Next
The client learns this with `fire`, `death`, `convert` and the variants, once the Legionnaire's clips are handed
off. Its test is your Verification: a living unit just north of a dying Legionnaire draws over the pool for the
whole death and its hold.
