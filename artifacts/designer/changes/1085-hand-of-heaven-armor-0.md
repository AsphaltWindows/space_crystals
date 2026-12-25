# 1085 — Hand of Heaven: PointArmor 0

- **Date**: 2026-12-25T12:10:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Placeholder stats: PointArmor)

## What changed and why
The user set the Hand of Heaven's **PointArmor to 0** (was 2). That fits its look, which has little armour plating (1080). Its FullArmor is 0 too; 1084's "about 35.8" was at PointArmor 2 and is superseded.

## Implementation impact
- PointArmor 2 → **0**; FullArmor → **0**.
- Every hit does its full damage, subject to directional armour (front ×0.75, rear ×1.25) and the 0.5 minimum.
- The Welded Armor upgrade (+1 PointArmor per level) is unchanged. It is part of the end-of-pass upgrade review.
- MaxHP (200) is still the placeholder.

## Verification
- A single-target hit on a Hand of Heaven from the side does its full listed damage.
