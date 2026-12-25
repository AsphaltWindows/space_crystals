# 1116 — Lancer: PointArmor 0

- **Date**: 2026-12-25T19:20:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/lancer.md` (Placeholder stats: PointArmor, FullArmor); `systems/units.md > Light vehicle relationships > Toughness`

## What changed and why
The user set the Lancer's **PointArmor to 0** (was 1), so **FullArmor 0** (was about 6.91). The 1 was a designer placeholder from 0531, carried through the light vehicle pass without a decision of its own. Like the Warden, the Lancer's protection beyond its 80 HP is its 20 regenerating Shields.

The light vehicles now: Raptor PointArmor 1; Seeker, Assault Bike and Lancer 0.

## Implementation impact
- Lancer PointArmor 1 → **0**, FullArmor about 6.91 → **0**.
- **Last Resort check** (designer arithmetic): a Seeker's Last Resort still doesn't one-shot it. The Lancer is smaller than the blast's half-circle, so it takes at most about 77 of the 250. That is about 57 after its Shields, against its 80 HP side-on.

## Verification
- A Seeker hit on a Lancer with its Shields down deals 5 × 0.75 = 3.75 face-on (was 3).
