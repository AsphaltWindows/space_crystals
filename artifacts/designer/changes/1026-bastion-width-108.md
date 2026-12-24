# 1026 — Bastion width 108 (160 × 108); TrackWidth 78

- **Date**: 2026-12-24T20:50:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/bastion.md > Garrisoning` (range compensation), `> Placeholder stats` (Silhouette, FullArmor, SpeedTurnRadiusMovement)

## What changed and why
The user made the Bastion "a little narrower": **160 × 108 su** (**replaces 1023's 160 × 120**). Its treads stay at 30 su, so **TrackWidth is 78 su** (replaces 1025's 90).

Designer arithmetic:
- Under law F at 160 su/s, Length ÷ TrackWidth ≈ 2.05, so it **spins at about 109° per second**: slower than the Laser Battery (143), close to the Rig (95).
- Its area is ×30.2 a light infantry unit, so with the placeholder PointArmor 3, FullArmor is about 90.5.
- Range compensation (half the width): Militants and Gunners get **+1.84375**, Recruits **+0.84375**.

## Implementation impact
New silhouette, TrackWidth, FullArmor and occupant range bonuses.

## Verification
- A stopped Bastion turns a full circle in about 3.3 s.
- A Gunner inside reaches about 1.84 grid units farther than on foot, from the Bastion's centre.
