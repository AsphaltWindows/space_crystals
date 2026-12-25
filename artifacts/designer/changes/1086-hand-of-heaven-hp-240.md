# 1086 — Hand of Heaven: 240 HP

- **Date**: 2026-12-25T12:20:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Placeholder stats: MaxHP)

## What changed and why
The user set the Hand of Heaven's **MaxHP to 240** (was 200). With PointArmor 0 (1085) it compares as follows, by designer arithmetic:
- It is a little less tough than the Laser Battery, which is the same size with 250 HP and PointArmor 1.
- A direct Artillery Rig shell (whole vehicle inside the blast) does about **265** and kills it.
- A centred Rocketman missile does the full **100**, so three kill it, or two from behind (×1.25).

## Implementation impact
- MaxHP 200 → **240**.

## Verification
- A fresh Hand of Heaven shows 240/240.
- One direct Artillery Rig shell destroys it.
- Three centred Rocketman missiles destroy it.
