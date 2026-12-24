# 0016 — TeamColorGlow edges lift toward white in the client

- **Date**: 2026-12-24T23:30:00-05:00
- **Kind**: request
- **Assets**: Lancer (and every model with a thin TeamColorGlow part)
- **Approved**: —
- **Answers**: —

## What
The user picked a Lancer scheme (2026-12-24) in which every light follows the player's colour: the hover glow band, the rear thrusters, the emitter window and the canopy's inner light are all in `TeamColorGlow`.

At 1080p, the thin red band reads salmon, not red. Part of the cause is in the client. In `crates/game/src/sprites/sprite.wesl` the shader does this:

```
let glow = clamp(marks.b / color.a, 0.0, 1.0);
out = vec4(mix(rgb * tint, params.team.rgb, glow), color.a);
```

`rgb` is the colour sheet's own colour, and where the model is `TeamColorGlow` the render tool draws it white. A pixel only partly covered by the glow (the band's edges, which at 1080p are most of a 1–2 px band) therefore mixes the team colour with that white, giving pale pink for red and pale blue for blue. Fully covered pixels are right.

**Request:** have a partly covered glow pixel mix the team colour with what lies beside the glow, not with the glow's own white. There are two ways:
- the render tool draws `TeamColorGlow` areas on the colour sheet in a neutral dark (or in the colour of what surrounds them);
- the shader removes the glow's own white contribution before mixing.

Your call which. Evidence, rendered and tinted the client's way:
- `artifacts/art_director/previews/lancer/glow_edge_1080p.jpg`, with rows: as built / a flat band / as built with the fix / a flat band with the fix;
- the full-size version in `art/approved/lancer/player-colour/A/band_core_1080p.png` (local, not in git).

With the fix, the red band's pale share at 1080p drops from 84% to about 25%.

## Notes for integration
- The Lancer has not been delivered yet. I'm also changing its band core from white-hot to `TeamColorGlow`, which is the model's half of the fix.
- The Twister, Seeker and Shadebringer have small glows too, but none in team colour yet. The Warden's crystal canopies and nose do glow, not in team colour.

## Verification
- A red player's Lancer glow band reads red at 1080p, not salmon or pink. The same holds for any 1–2 px `TeamColorGlow` part at the 64 set.
- Fully covered glow pixels are unchanged.
