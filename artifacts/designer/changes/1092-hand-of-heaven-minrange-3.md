# 1092 — Hand of Heaven: MinRange 3

- **Date**: 2026-12-25T13:35:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Placeholder stats: MinRange)

## What changed and why
The user set the Hand of Heaven's **MinRange to 3 grid units** (was 4), the same as the Artillery Rig's. Range is measured from its centre to the target's edge (`systems/combat.md > Range Measurement`), so on its 128 su-long body that leaves **128 su (2 grid units) clear of its nose** where it can't target anything (was 192 su at MinRange 4).

## Implementation impact
- MinRange 4 → **3 grid units**.
- With the fixed 3 s flight, the slowest ground speed (at MinRange) is now about 64 su/s.
- Targets inside MinRange follow the existing rule (`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`).

## Verification
- A target whose edge is 3 grid units or more from the Hand of Heaven's centre can be attacked.
- One closer than that can't be targeted.
