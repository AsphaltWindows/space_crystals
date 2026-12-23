# 0981 — Treaded vehicles: top speeds

- **Date**: 2026-12-24T06:05:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Treaded vehicle relationships`, `> SpeedTurnRadiusMovement` (spin rate units note); MaxSpeed in `artillery_rig.md`, `bastion.md`, `demolisher.md`, `prospector.md`, `laser_battery.md`, `shield_battery.md`, `subterranean_transport.md`, `hand_of_heaven.md`

## What changed and why
The user set the treaded vehicles' top speeds in the 0980 order, in steps of 16 su/s. The slowest tier is at the slowest infantry's pace, so no unit is slower than infantry.

| Unit | Top speed | Old (16 fps, converted) |
|---|---|---|
| Artillery Rig | **128 su/s** | 64 |
| Bastion | **128** | 56 |
| Demolisher | **144** | 56 |
| Prospector | **144** | 64 |
| Laser Battery | **160** | 72 |
| Shield Battery | **160** | 64 |
| Subterranean Transport (above ground) | **176** | 72 |
| Hand of Heaven | **192** | 80 |

## Implementation impact
- New MaxSpeed for all eight.
- **Their other movement values are still the old per-frame ones at 16 fps**: Acceleration, Deceleration, TrackWidth and ReverseMaxSpeed. These come next.
- **Note on turning**: by the turning law, a tracked vehicle's spin rate is 2 × MaxSpeed ÷ TrackWidth. Doubling a vehicle's top speed with the same TrackWidth doubles how fast it spins on the spot. For example, the Hand of Heaven at 192 su/s on a 30 su track would spin at about 730° per second. The designer is raising the spin rates and track widths with the user next. Until then, keep the old spin behaviour if possible.

## Verification
- Each vehicle levels off at its new top speed on open ground.
