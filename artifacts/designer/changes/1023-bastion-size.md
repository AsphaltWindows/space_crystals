# 1023 — Bastion size: 160 × 120

- **Date**: 2026-12-24T20:30:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/bastion.md > Garrisoning` (Weapons inside, Range compensation), `> Placeholder stats` (Silhouette, FullArmor)

## What changed and why
The user set the Bastion's Silhouette to **160 × 120 su** (was 72 × 56). The designer reads it as a rectangle. It needs two-tile gaps. Its area is ×33.5 a light infantry unit, so with the placeholder PointArmor 3, FullArmor is about 100.6.

Recalculated by the existing rule that the range compensation is half the width (designer arithmetic):
- occupant Militants and Gunners get **+1.9375 grid units** of range (was +1.4375);
- Recruits get **+0.9375** (was +0.4375).

**Turning under law F**, designer arithmetic, at 160 su/s: with treads a quarter of its width (30 su, TrackWidth 90), it would spin at about 140° per second. That's quicker than the Rig (95), though the ordering ties them as the slowest. Tread width is to be set next.

## Implementation impact
- New silhouette and FullArmor.
- New occupant range bonuses.

## Verification
- A Gunner inside a Bastion reaches about 1.94 grid units farther than on foot, measured from the Bastion's centre.
- The Bastion can't pass a one-tile gap.
