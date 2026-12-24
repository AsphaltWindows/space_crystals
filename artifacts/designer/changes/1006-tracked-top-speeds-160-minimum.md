# 1006 — Tracked top speeds: 160 minimum; Transport and Hand of Heaven 192

- **Date**: 2026-12-24T16:45:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Treaded vehicle relationships` (Top speeds, revised; Turning formula: under review); the MaxSpeed lines in `artillery_rig.md`, `bastion.md`, `demolisher.md`, `prospector.md`, `subterranean_transport.md` (and "kept" notes in `laser_battery.md`, `shield_battery.md`, `hand_of_heaven.md`)

## What changed and why
Tracked vehicles brake for corners and turn slowly, so they average well below their top speed and would fall behind units with the same number. The user revised the top speeds (**replaces 0981**):

| Vehicle | Was (0981) | Now |
|---|---|---|
| Artillery Rig, Bastion | 128 | **160** |
| Demolisher, Prospector | 144 | **160** |
| Laser Battery, Shield Battery | 160 | **160** |
| Subterranean Transport (above ground) | 176 | **192** |
| Hand of Heaven | 192 | **192** |

**Effective speeds are to be told apart by a turning formula**, from each vehicle's size and treads, which is still under review. The 0980 ordering is kept as the intended order of **effective** speed (designer reading).

**Artillery Rig**:
- MaxSpeed and ReverseMaxSpeed are **160**.
- The 1.5 s to top speed and 0.5 s stop are kept: Acceleration about **106.7 su/s²**, Deceleration **320 su/s²** (designer reading).
- Under today's turning law it spins at about 204° per second.

## Implementation impact
- New MaxSpeeds. The Rig gets the new acceleration, deceleration and reverse.
- **The turning law may change soon**: a formula from length and track width is being brainstormed. Hold off tuning spin rates.
- The other tracked vehicles' remaining movement values are still the old per-frame ones.

## Verification
- On a straight, every tracked vehicle except the Transport and Hand of Heaven tops out at 160 su/s; those two reach 192.
