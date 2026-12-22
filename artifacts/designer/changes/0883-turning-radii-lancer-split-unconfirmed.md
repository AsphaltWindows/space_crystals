# 0883 — Light vehicle turning radii 160 / 112 / 72; the Lancer's thrust split isn't chosen yet (corrects 0882)

- **Date**: 2026-12-22T22:10:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/assault_bike.md`, `factions/gdo/units/raptor.md`, `factions/cults/units/seeker.md` (MinimumTurnRadius); `factions/colonists/units/lancer.md` (HoverVehicle note); `systems/units.md > Light vehicle relationships > Speed > Movement numbers`

## What changed and why
**Turning radii** (user, 2026-12-22, "for now"):

| Vehicle | MinimumTurnRadius | Grid units | Was |
|---|---|---|---|
| Assault Bike | **160 su** | 2.5 | 128 |
| Raptor | **112 su** | 1.75 | 80 |
| Seeker | **72 su** | 1.125 | 64 |

**Correction to 0882.** The user's "let's go with that for now" was about these radii, not the Lancer's thrust split. The Lancer's **320 su/s reached in 2 s** stands (user). The **4 : 1 split** (forward 384, omnidirectional 96 su/s², drag 1.5 per second) is now only a **designer placeholder**. The user has further questions about the Lancer.

## Implementation impact
- New MinimumTurnRadius values.
- Wider circles mean wider swings at corners. This is relevant to Q0320, still open.
- The Lancer values from 0882 can stay in as placeholders, but may change.

## Verification
At top speed, a Bike making a full circle traces one about 5 grid units across, a Raptor 3.5 and a Seeker about 2.25.
