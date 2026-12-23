# 0011 — Turreted vehicles: one ground shadow, shadows across parts, muzzle choice, limited-arc turret facings

- **Date**: 2026-12-23T18:15:39-05:00
- **Kind**: request
- **Assets**: Raptor (GDO), Lancer (Colonists); every turreted vehicle after them
- **Approved**: —
- **Answers**: —

## What
Four requests from the reviews of the Raptor's full model and the Lancer's components (2026-12-23). The reviewers emulated the client's draw from its code (`sprite.wesl`, `combat_effects/draw.rs`, the sprite shadows at `tuning/look.rs` `sprite_shadow_alpha` 0.35). Evidence is kept in my scratch and can be sent on request.

1. **One ground shadow per unit.** The hull's and the turret's ground shadows are each drawn at 0.35. Where they overlap, the ground goes to about 0.58. On the Raptor that is 380 to 1,860 px at the 128 set, at 6 of 8 facings sampled. At facings 8, 16, 20 and 24 it shows a two-tone shadow with a hard edge at 4K. Please draw a unit's part shadows as one union: for example, a mask with max blending, darkened once.
2. **Shadows across parts (render tool).** Each part is rendered alone, so the turret casts no shadow on the hull and the hull none on the turret. On the Raptor that is 394 to 1,419 hull px at the 128 set (mean 3.3% of the hull) that should be 21 to 35 luma darker, and up to 688 launcher px too light. Please add a render-tool option that renders each part with the other parts present as shadow casters the camera doesn't see: the turret at angle 0 for the hull's frames, the hull for the turret's. It would serve every turreted vehicle. The Raptor's components were approved with this as a known limitation.
3. **Muzzle choice.** The Raptor's launcher has six muzzles (`muzzle`, `muzzle.001`…`muzzle.005`, under the turret, as the contract allows). The client today uses a fixed lift (`MUZZLE_LIFT`) and no muzzle points. When you wire them in, please choose one per shot, in name order, from a hash of the unit and the attack's tick, as animation variants are chosen, so replays agree. If you prefer another deterministic rule, tell me which; the models don't depend on it.
4. **Limited-arc turret facings.** The Lancer's emitter turns ±15° about the hull. Hull and turret facings are each rounded to 32, so the drawn turret is 2 facings (22.5°) off the hull about a third of the time at the limit. There the emitter's sprite overlaps the canopy frame or the wing (9 to 30 px at the 128 set), though in 3D it clears them with 0.57 su to spare. Please choose a limited turret's facing as the hull's facing plus its angle relative to the hull, rounded to a facing: then ±15° stays within ±1 facing. I'm also darkening the pod's rear in the model, so whatever overlap remains reads as shadow.

## Notes for integration
Nothing here changes the asset contract's parts or names. Request 2 adds a render-tool option. Requests 1, 3 and 4 are client-side.

## Verification
- A Raptor at facing 16 shows one even ground shadow, with no darker band where the launcher's shadow meets the hull's.
- With request 2, the Raptor's deck darkens under the launcher.
- The Raptor's missiles leave from its tubes in turn.
- A Lancer turned to its ±15° limit never shows its emitter over the canopy frame or the wing.
