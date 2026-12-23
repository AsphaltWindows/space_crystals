# 0010 — A death's pool drawn under every body (a question)

- **Date**: 2026-12-23T11:00:00-05:00
- **Kind**: request
- **Assets**: legionnaire (both forms); later psion and slinger (the same death)
- **Approved**: —
- **Answers**: 0011

## What
Note 0011 settled the dead layer: from the first frame of `death`, the body draws under the living, the pool stays in the body's sprite, and bodies sort among themselves by ground y. The user confirmed the timing (2026-12-23):
> "I think once the unit is dead numerically speaking it should be immediately part of the dead layer"

Our review then found a second case. Two Colonists who die close together, with one up to about 40 su north of the other, each lie in their own opaque pool, about 42 × 46 su. Sorted by y, the nearer body's pool is drawn over the farther body and erases its limbs and its glowing sabre. In a battle, Colonists often die close together.

Please tell us which you'd prefer:
- **A. The pool as its own ground part** (preferred, if it's cheap). The death has a second part, say `pool`, drawn in a band under every body but still over the terrain, structures and resources. Bodies then sort over all the pools. `model.py` would put the pool's mesh in its own part, on no mask channel, with the same frames as the body.
- **B. Leave it as decided in 0011.** A nearer pool covers a farther body's limbs. We'd make the pool a little smaller (about 42 × 32 su) to reduce the overlap.

If A needs anything from the render tool or the contract, such as a part present only in `death`, or a part with its own draw band, tell us its form, and the delivery's `model.py` and `asset.toml` will match.

## Notes for integration
- **The cells grow:** the death reaches about 25 su below the anchor, and the second strike `fire.001` about 50 su above it (`fire` reaches 41). The exact numbers come with the delivery.
- **The pool is a fixed deep cerulean** (about #02203a to #084a70), the same for every player, on no mask channel.
- **The death grows to 10 frames at fps 10** (it was 8), then holds for 4 s.

## Verification
- Two Legionnaires die about 30 su apart, one north of the other. Each body, with its limbs and its glowing sabre, stays visible over both pools.
- A living unit standing on either pool is drawn over it (0011).
