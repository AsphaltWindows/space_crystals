# 0757 — Gunner Firing 0.0625 s (walking unaugmented infantry can't dodge it)

- **Date**: 2026-12-16T21:50:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/gunner.md` (AttackAttributes: FiringDuration); `systems/units.md > Infantry relationships > Phase splits`

## What changed and why
With the new infantry speeds (0755), the Gunner's placeholder Firing (4 frames at 16 fps, 0.25 s, from Q0126) let **every walking unit** dodge its shot. A TailDisjointed shot locks the target's centre point at the end of Aim, and the target escapes by moving its **radius** off that point before Firing ends. The user decided the Gunner **must not miss walking Peacekeepers, Militants or Recruits without Metabolism**. They need 0.094 s to move their 13.5 su radius at 144 su/s, so the user set the Gunner's **Firing to 0.0625 s**, the minimum Firing.

As a result:
- In batch 1, only **light Cults infantry at +4 net Metabolism or more** (216 su/s or faster) can walk out of a Gunner shot.
- Every other batch-1 unit is hit even while walking.
- The Gunner still loses shots to targets dying or leaving Range during its long Aim.

This **replaces Q0126's 4-frame Firing** (user, 2026-11-26), which was chosen at the old, slower speeds.

## Implementation impact
- **Gunner FiringDuration: 0.0625 s** (1 frame at 16 fps, 2 at 32 fps).
- The cycle stays 1.5 s (0749). Aim is relatively long; the rest of the split is still to set. Until it is, give the freed time to Aim and Cooldown proportionally (or wait for the split entry).

## Verification
- Walk an unaugmented Militant across a Gunner's line of fire repeatedly: every shot that is fired hits.
- Do the same with a Recruit at +4 net Metabolism or more, walking straight: shots locked while it walks miss.
