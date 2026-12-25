# 0017 — A limited-arc turret drawn over hull parts that should hide it

- **Date**: 2026-12-24T23:55:00-05:00
- **Kind**: request
- **Assets**: Lancer (and possibly the Raptor and any other limited-arc turret)
- **Approved**: —
- **Answers**: —

## What
The client always draws the `turret` part on top of the `hull` part. That is right for a turret sitting on top of its hull. The Lancer's emitter is different: it sits low between the cockpit frame and the wings, and in some facings the hull hides part of it.

The Lancer's full-model review (Opus, 2026-12-24) rendered emission masks of the whole model and of the turret alone at all 32 facings (128 set):
- **Turret at 0°:** up to 24 of the emitter's ~70 px are drawn where the cockpit frame's tip should hide them (facings 23–25).
- **Wings:** 8–12 px at facings 16–19, 29–31 and 0, where the wings' inner edges should hide them. At 17, 18, 30 and 31 the emitter cuts the wing edge's bright chamfer.
- **Turret at ±15°:** up to 30 px at facing 24.
- **Clean:** facings 4–12.

Evidence: `/tmp/claude-1000/-home-iv-dev-space-crystals/b3bc4331-0db2-4e21-a900-e0c3b14e15c2/scratchpad/components/review_opus_lancerfull/` (`report.md`, `review_sheet.jpg`, `occ_a0_a0.json`, `occ_turn.json`). This is local scratch, not in git; I can copy crops into `previews/` if useful.

**Request:** for a turret with a limited arc, have the render tool render the `turret` with the `hull` present as a **holdout** at 0°: the hull is invisible to the camera but cuts out the turret pixels it would hide, and it still casts its shadow as now.
- **Why it holds within the arc:** the hull parts that hide the Lancer's emitter sit within about 5 su of the pivot, so a 0° holdout stays nearly right at the neighbouring facing that the arc can reach.
- **Scope:** a full-turn turret doesn't need it.
- **How to switch it on:** your call: an `asset.toml` flag (e.g. `turret_holdout = true`), or the rule "TurnAngle < 360° ⇒ holdout".

If you'd rather not change the tool, tell me. The fallback is to show the user the departure as it is.

## Notes for integration
- The Lancer's `model.py` and `asset.toml` aren't delivered yet. The full model is still in review.
- `asset.toml` today: idle [1, 1], no bob, no `turret_caster` (the emitter's shade on the hull changes by at most 6.1 levels, under note 0016's 15).
- The Raptor (±30°) may have the same issue where its launcher sits behind the cab. I haven't measured it.

## Verification
With the holdout, the Lancer's turret sprite at 0° has at most 2 px of emitter showing where the whole-model render shows hull, at every facing. At ±15° in the game, the cockpit frame's tip and the wing edges stay in front of the emitter at facings 16–19 and 23–25.
