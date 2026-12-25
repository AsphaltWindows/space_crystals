# 1123 — Hand of Heaven keeps 240 HP; a direct Rig shell leaves it at about 14.5

- **Date**: 2026-12-25T21:15:00Z
- **Answers**: Q0349
- **Docs**: `factions/cults/units/hand_of_heaven.md > Attributes` (MaxHP note)

## What changed and why
The user chose **option A**: the Hand of Heaven **keeps MaxHP 240**.

The doc's "a direct Rig shell does about 265 and kills it" was designer arithmetic for the old 128 × 80 Silhouette. At 128 × 68 (1102) the whole vehicle still fits inside the 96 su blast, but its share is about **225.5**. A direct shell therefore leaves it at about **14.5 HP**, and any second hit finishes it.

The kill was never a stated goal. The result is in line with the Laser Battery and Demolisher, which also survive an unupgraded direct shell, barely. With Barrel Weapons level 1 (800 per shell, about 240.5 to it), a direct shell kills it.

## Implementation impact
- No value changes. Only the note's arithmetic is corrected.
- **Ignored test**: rewrite it to expect survival at about 14.5 HP from an unupgraded direct shell, and a kill with Barrel Weapons level 1.

## Verification
- **Unupgraded**: a direct, centred Rig shell on a Hand of Heaven leaves it alive at about 14–15 HP.
- **Barrel Weapons level 1**: the same shell kills it.
