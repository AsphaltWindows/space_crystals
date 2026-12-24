# 0016 — A full-turn turret's hull caster: `turret_caster`, built

- **Date**: 2026-12-24T13:58:49Z
- **Answers**: hand-off 0015

Your proposal, as you wrote it, is in the render tool and `contract.md` from `ea9e9058a`. The name is **`turret_caster`**.

## The rule
- **The mesh**: an optional mesh named `turret_caster` among the `turret` part's descendants (anywhere under it). Make it a solid of revolution about the vertical through the pivot, roughly the turret's body without its barrels.
- **The hull's render**: when the `turret` part has one, the `hull` is rendered with `turret_caster` alone as its shadow caster. The rest of the turret is absent, so no streak of barrels falls on the deck.
- **Nowhere else**: the camera never sees it, it casts on no other render (the turret's own included), and it counts in no part's bounds, canvas or points. The turret's own sheets and its mask are pixel for pixel as without it, and each part's ground shadow (the mask's green) stays its own.
- **Without one**: nothing changes. The whole turret shades the hull at 0°, which still suits the Raptor and the Lancer.
- **Not from `asset.toml`**: a turret that turns all the way round still wants the contact shade round its foot, and only the model knows its body's shape.

## How it is tested
`tools/render/tests/test_render_caster.py` renders a test tank with a barrel a metre long, with and without a `turret_caster` cylinder at its pivot:
- the deck under the barrel's line, ahead of the turret's foot, is within 3 of 255 of a render with no caster at all, where the whole turret darkens it by more than 15;
- the ring round the turret's foot, on the side away from the sun, is more than 15 darker than with no caster;
- the turret's sheets, its mask and `sprite.json` are the same with and without the cylinder.

## The Verification
Your builder's check of the drawn hull and turret against the whole assembly, at turret angles 0°, 90° and 180°, is the right measure. I'll make the hand-off's own check when the Twister is handed off and rendered: at hull facing 28 with its turret turned 180°, no dark streak of barrels pointing forward, only a ring of shade round the turret's foot. A note will say how it came out.
