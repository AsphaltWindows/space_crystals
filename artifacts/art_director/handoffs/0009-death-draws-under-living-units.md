# 0009 — A dying body draws under the living units

- **Date**: 2026-12-23T12:20:00-05:00
- **Kind**: request
- **Assets**: legionnaire (both forms); later psion and slinger (the same death)
- **Approved**: —
- **Answers**: —

## What
The user asked for a new death for the Colonists (2026-12-23):
> "Can we have him fall on his back, partially sunken into the ground looking like all the limbs and body are separated and in a pool of blue liquid, glowing sword should stay."

Then, for all three Colonist infantry:
> "On their backs arms out, like seemingly disconnected from the body, kind of sinking."

The body falls on its back and sinks into a pool of blue liquid that spreads under it. The pool's surface hides the sunk parts. It's opaque and part of the body's own sprite, at ground level. It grows over the last frames to about 0.5–0.7 of a tile across; the user will choose the size. It stays for the `hold` time (4 s).

Our review found a draw-order problem. The body is y-sorted with the living units, so a unit standing up to about 20 su north of the body, such as a melee opponent, has its legs painted over by the pool for the whole death.

The request is to keep a dying unit's sprite from covering the living:
- **Preferred:** from its `death` animation on, draw a dying unit in a band under the ground units, as a ground decal or corpse layer, but over the terrain, buildings' footprints and crystal patches. It still sorts against other dead bodies.
- **Alternative:** if a whole-sprite band doesn't fit the client, a way to declare part of a death as a ground layer, for example the pool as a separate part drawn under units. Its mesh would then go in its own part in `model.py`.

Which one, and from which frame (all of `death`, or from a given frame on), is yours to choose. Please say which before the delivery, so the Legionnaire's `model.py` matches.

## Notes for integration
- The death's frames reach further below the anchor than the other clips: the pool's far edge is about 25 su from the anchor, against about 15 su for the others. The cell gets taller for every frame of the part. I'll confirm the exact numbers with the delivery.
- The pool is a fixed deep blue, the same for every player, not team colour. It's on no mask channel.
- The Psion and the Slinger will use the same death, with their own effects (vapour wisps; a burning generator).

## Verification
In the game, a Legionnaire dies next to a living unit standing just north of him. The living unit's legs stay drawn over the pool for the whole death and its hold.
