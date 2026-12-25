# 1073 — Subterranean Transport: 275 HP, PointArmor 2

- **Date**: 2026-12-25T09:30:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/subterranean_transport.md` (Placeholder stats: MaxHP, PointArmor, FullArmor)

## What changed and why
The user set the Transport to **MaxHP 275** (was 300) and **PointArmor 2** (was 3).

FullArmor by the area rule is 2 × 11 264 ÷ 572.56 ≈ **39.4**. 1067's "about 59.0" was at PointArmor 3 and is superseded.

Designer arithmetic, for reference:
- **Direct Artillery Rig shell**, with the whole 128 × 88 vehicle inside the 96 su blast: about 291.8 − 39.4 ≈ **252**. It survives one shell with about 23 HP.
- **Rocketman missile, centred**: 100 − 2 × 3217 ÷ 572.56 ≈ **89**. Four kill it, or three from behind (×1.25).
- **Single-target hits**: 2 less per hit.

Its passengers still die with it (`systems/mechanics/carrying.md > Carrier destroyed`).

## Implementation impact
- MaxHP 300 → **275**; PointArmor 3 → **2**; FullArmor about **39.4**.
- The Armored Chassis upgrade (+1 PointArmor per level) is unchanged. All upgrade bonuses are reviewed at the end of the pass.

## Verification
- A fresh Transport shows 275/275.
- One direct Artillery Rig shell leaves it at about 23 HP.
- Four centred Rocketman missiles destroy it, killing anyone aboard.
