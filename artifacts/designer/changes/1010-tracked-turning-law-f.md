# 1010 — Tracked turning: law F (spin from length and track width)

- **Date**: 2026-12-24T17:55:00Z
- **Answers**: —
- **Docs**: `systems/units.md > SpeedTurnRadiusMovement` (TrackWidth, new SpinFactor (k), The turning law: Spin rate, Tightest radius, Example, Placeholder TrackWidth), `> Treaded vehicle relationships`, `factions/gdo/units/artillery_rig.md > Placeholder stats`

## What changed and why
The old law (SpinRate = 2 × MaxSpeed ÷ TrackWidth) ignored the treads' sideways scraping, so small vehicles spun a full turn or more per second. The user adopted **law F**:

**SpinRate = k × 2 × MaxSpeed ÷ Length × (1 − (Length ÷ TrackWidth) ÷ Limit)** rad/s
- **k** (SpinFactor) is **3** by default, and can be set per vehicle for its treads. **Limit** is **3**.
- The turn rate at speed v is still SpinRate × (1 − |v| ÷ MaxSpeed). **No turning at full speed** (user: kept). The tightest radius is |v| ÷ that rate.
- **Purpose**: tracked top speeds are now mostly equal (1006). Their **effective speeds come from how fast they turn**, set by shape: longer, or long for their track width, means slower.
- **TrackWidth** = Silhouette width − one tread's width (treads flush with the sides). Each vehicle's tread width is to be set in its doc. Under F, wider treads mean a smaller TrackWidth and a **slower** spin (the old note said faster).
- **Not included**: a cap at the treads' own speed (2 × MaxSpeed ÷ TrackWidth). Still open.

Designer arithmetic, at 160 su/s with ¾-width TrackWidths:
- Artillery Rig (184 × 120, TrackWidth 90): about **95° per second** (was 163, then 204 under the old law);
- Laser Battery (128 × 80, TrackWidth 60): about 124° per second.

## Implementation impact
- **Replaces the SpinRate formula.** maxTurnRate's shape, the corner-speed choice and the speed plan (0997) all build on SpinRate, so they follow automatically. The tightest-radius formula changes.
- Add the per-vehicle SpinFactor (default 3).
- Pre-computed manoeuvre values must be regenerated.

## Verification
- A stopped Artillery Rig turns a full circle in about 3.8 s.
- At half speed it turns at about 48° per second.
- At full speed it holds a straight line.
