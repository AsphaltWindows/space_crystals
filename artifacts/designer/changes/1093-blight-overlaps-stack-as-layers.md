# 1093 — Blight: overlapping patches stack as layers (confirmed)

- **Date**: 2026-12-25T13:55:00Z
- **Answers**: —
- **Docs**: `systems/mechanics/blight.md > The patch` (overlap bullet)

## What changed and why
The user asked what happens when several Blight payloads hit the same area, and confirmed the designer's earlier reading:
- **Each patch is its own layer**, with its own lifetime.
- Where layers overlap, an object picks up from **every** layer under it, each giving its own remaining lifetime per tile's worth. Its path is cleaned of all of them.
- Everything adds to the object's single blight timer, which runs at the same damage per second.

So two payloads on the same spot give **double the poison per area at the same rate**. The poisoned object's timer lasts twice as long, and the patches still expire on their own lifetimes, not faster.

For example (designer arithmetic, current values), two Blight missiles landing squarely on a large building give about 170 s of Blight: about 508 HP at 3 HP/s.

## Implementation impact
- No behaviour change if the build already follows the doc's reading. This makes it a rule.
- Patches are per-layer. Pick-up sums over all layers under the object's shape. Cleaning removes every layer under it. Each layer keeps its own expiry.

## Verification
- Land two Blight missiles on the same spot over a building. Its blight timer gets about twice what one missile gives, and it still loses 3 HP per second.
- Both patches vanish 12 s after they landed.
- A unit walking through the overlap later picks up both layers, and its track is clean of both.
