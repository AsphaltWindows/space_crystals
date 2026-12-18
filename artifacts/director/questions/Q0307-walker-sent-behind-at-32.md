# Q0307 — At 32 frames a second, does a walker sent straight behind still turn on the spot?

- **Date**: 2026-12-18T06:25:00Z
- **Blocking**: no. Proceeding on option A: the quickest arrival, as computed. The tests that pin a turn on the spot
  stay ignored until the answer.
- **Docs**: `systems/units.md > StrideMovement > Rules` (Turning: the fastest sequence), `systems/units.md >
  StrideMovement` (the default stride's TurnRate), `core/scale.md > Units in the design docs`

## Question
At 32 frames a second, should an infantry unit sent to a point straight behind it still turn on the spot, as it did at
16? Or should it take whichever sequence arrives first at 32, which now means turning part of the way in place and then
walking the curve?

## Context
The rule takes whichever is quicker, walking the curve or turning in place, at every point of the stride, with no angle
threshold; how "quicker" is computed is ours. The rule's reading adds that a big turn, such as a destination behind the
unit, is turned in place.

At 16 frames a second a walker turns 90° a frame (TurnRate 1440° a second). A U-turn is two frames in place, then the
unit sets off, as the reading describes.

At 32 a walker turns 45° a frame and its steps are half as long. A walker sent straight behind starts turning in place,
but before the turn completes, walking the curve for the rest of it arrives sooner. So it curves: its first step comes
mid-turn, sideways to where it is going. A walker sent back mid-stride does the same.

Seen at 32: two Peacekeepers walking past each other in a corridor now pass on the other sides, since the one that
stood facing the wrong way curves instead of turning on the spot.

## Options
- **A. The quickest arrival, as computed** (proceeding on this): at 32 a U-turn is partly turned in place and partly
  walked as a curve. Implementation: none; the tests are re-derived.
- **B. A turn in place, once begun, is finished in place**: the sequence chosen when a turn starts holds until the unit
  faces its way. A walker sent behind turns on the spot, as at 16. Implementation: the choice is kept for the rest of
  the turn; the tests stand as they are.
- **C. An angle threshold**: turns larger than a given angle are always turned in place. This departs from "no angle
  threshold". Implementation: one constant.
