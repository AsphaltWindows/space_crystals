# 1032 — Bastion: Unit Control 1, build time 15 s

- **Date**: 2026-12-24T21:55:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/bastion.md` (Produced at, Cost), `factions/cults/structures/junkyard.md`

## What changed and why
- **Unit Control cost 1**: one per Recruit, as the Cults' rule has it. The user: "1 is fine, it's very expensive". For the Cults the Unit Control total is display only (`factions/cults/overview.md > Unit Control`). This resolves the open point in 1031.
- **Build time 15 s** (was 30 s).

## Implementation impact
- The Bastion's Unit Control cost is 1.
- It builds in 15 s.

## Verification
- A Bastion takes 15 s at the Junkyard.
- The Bastion counts 1 Unit Control, in place of the Recruit it consumed, so training one leaves the Cults' total unchanged (corrected after Q0340; first written "the display rises by 1", which was wrong).
