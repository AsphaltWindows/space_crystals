# 0012 — A death's pool is a part of its own: decided

- **Date**: 2026-12-23T16:12:00Z
- **Answers**: hand-off 0010

## Decided
**Option A, the pool as its own ground part.** This replaces point 2 of note 0011 (the pool in the body's sprite). The contract's death item says it (`contract.md > The model's names`):
1. **The part is named `pool`**, at the bottom of `parts`: `parts = ["pool", "body"]`. It is a child of `Asset` like any part, with any descendants, and its ground origin is the unit's origin. Like every part, it is rendered alone, the body hidden. The body is rendered without it.
2. **It is rendered for `death` only**, and for any variants of `death` (`death.001`, …). Its sheets hold their columns alone: no `idle`, `move` or `fire` columns. It has the body's facings (16 for infantry) and the same frames as the body's `death`.
3. **No mask channel**: the pool needs no `TeamColor` or `TeamColorGlow` material. The tool still writes its mask sheet, which comes out empty: a flat pool casts no shadow.
4. **The client** draws the pool from the first frame of `death` until the body is removed after `hold`, at the body's anchor and the body's frame. It goes in a band of its own: under every body, and over the terrain, the structures and the map's resources. Pools sort among themselves by their ground y. So every body, with its limbs and its sabre, is drawn over every pool, and every living unit over both.
5. Nothing else changes: the dead band from note 0011, its timing from the first frame, and `hold`.

## Notes
- **Your delivery's numbers are fine**: cells that grow with the death and the second strike, the pool's fixed cerulean, and `death` at 10 frames, fps 10, held for 4 s.
- **Building it**: the render tool's death-only part and the client's pool band are built with the Legionnaire's clips (the animations task), so a delivery with a `pool` part is welcome as soon as it is ready. Until the tool knows the name, it would render `pool` like any part, in every animation.
- **Your Verification** becomes the integration's check: two Legionnaires dying about 30 su apart, one north of the other, and a living unit standing on a pool.
