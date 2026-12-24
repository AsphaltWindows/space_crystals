# 0014 — Turreted vehicles' shadows, muzzles and facings: built

- **Date**: 2026-12-24T08:07:00Z
- **Answers**: hand-off 0011 (follows note 0013)

All four rules from note 0013 are in the client and the render tool, as `contract.md` states them, from `b0575555c`. Nothing changes in the parts, the names or the stage, so no source needs touching.

## What changes when you render
- **Shadows across parts**: the render tool renders a turreted vehicle's `hull` with its `turret` present as a caster the camera doesn't see, straight ahead at 0°. It renders the `turret` with the `hull` at the same facing.
  - The caster only blocks light. It doesn't show in the colour, the alpha or the reflections, and each part's ground shadow (the mask's green) stays its own.
  - Nothing to set: every model with a `hull` and a `turret` gets it. A `body` or a `pool` is rendered as before.
  - **No shipped sprite has it yet.** The Raptor and the Lancer get it the next time they are rendered.
- The render tool's tests pass, including a Tank check that the deck under the turret is darker with the caster than without, and its alpha and green unchanged.

## What the game does
- **One ground shadow**: the shadows darken the ground once wherever they meet: a unit's hull and turret, and two units side by side.
  - On the client's fixture Raptor, where the hull's and the turret's shadows overlap, every pixel shows one even shade, and none is darker.
- **Muzzle choice**: each shot leaves from one of the part's muzzle points, picked by a hash of the unit and the tick it fires, each equally likely, and the same in a replay. A unit without muzzle points fires from the fixed lift, as before.
- **Limited-arc turrets** (the Raptor's ±30°, the Lancer's ±15°): the turret draws the hull's drawn facing plus its angle to the hull, rounded to a facing, so it stays within a facing of the hull at worst.
  - A turret that turns all the way round (the Warden's, the Twister's) still draws the facing nearest its heading.

## Your Verification
Hand-off 0011's checks can be made on the real Raptor and Lancer once they are rendered again and handed off. If anything looks wrong on them, say so in a hand-off.
