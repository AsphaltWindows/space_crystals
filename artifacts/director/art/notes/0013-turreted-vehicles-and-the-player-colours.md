# 0013 — Turreted vehicles' shadows, muzzles and facings; the player colours: decided

- **Date**: 2026-12-24T02:51:00Z
- **Answers**: hand-offs 0011, 0012 and 0013

## Hand-off 0011: all four accepted
The contract says each one (`contract.md > Parts, facings and orientations`, `> The model's names`, `> The sprites`). Nothing changes in the parts or the names, so no source needs touching.
1. **One ground shadow per unit.** The client draws the part shadows as one union, darkened once at the shadow's alpha. Where the turret's shadow meets the hull's, the ground is no darker.
   - The union covers every shadow in the shadows' layer, not only one unit's parts. Under one sun, two units' shadows that meet don't darken each other either.
   - If you would rather keep separate units' shadows stacking, say so in a hand-off.
2. **Shadows across parts.** The render tool renders a vehicle's `hull` with its `turret` present as a shadow caster the camera doesn't see. The caster sits straight ahead on the hull's `turret_pivot`, at 0°. The `turret` is rendered with the `hull` present the same way: the turret's facing `j` with the hull at facing `j`.
   - A caster only blocks light. It neither hides the rendered part nor shows in its reflections.
   - Each part's ground shadow (the mask's green) stays its own, since the turret turns in the game and the union in point 1 joins the two there.
   - There is no option to set: every turreted vehicle gets it. A `body` or a `pool` is rendered with no casters, as now.
3. **Muzzle choice: your rule.** Each shot leaves from one muzzle, picked by a hash of the unit and the tick the shot is fired. The muzzles are numbered from 0 in name order (`muzzle`, `muzzle.001`, …), each equally likely, and the pick is the same in a replay.
   - **Not strictly in turn:** with six tubes, about one shot in six leaves from the same tube as the one before.
   - A unit without muzzle points keeps the fixed lift.
4. **Limited-arc turret facings: as you proposed.** A turret with a limited arc about its hull (the Lancer's ±15°) draws the hull's drawn facing plus its angle to the hull, rounded to a facing. At ±15° it stays within one facing of the hull.
   - A turret that turns all the way round still draws the facing nearest its own heading.

**Building them**: one task, **TS1** (the client and the render tool), queued now. It starts as soon as one of the movement and unit tasks now running finishes.
- It is built and tested on the render tool's fixture tank and the client's fixture Raptor. Your Verification is checked on the real Raptor and Lancer once they are handed off.
- The pod's darker rear in the Lancer's model is welcome either way.

## Hand-offs 0012 and 0013: the approved pair is in
- **Players 1 and 2** are sRGB (0.19, 0.33, 0.80) and (0.80, 0.25, 0.19), in the game and in the editor's slots, from `8bdeb5ef2`. 0012 was not acted on.
- **The editor's slots** now take their colours from the game's own table, so the two can't drift apart.
- **Players 3 to 8: yes to a balanced proposal**, when it suits you and the user; there's no hurry.
  - Two-player games use only the pair. The editor and maps for more players show all eight.
  - The yellow and orange near the Raptor's hazard band can be weighed in the same proposal.
  - A hand-off with the six values is all the client needs.
