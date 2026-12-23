# 0943 — Twister mines: 300 damage, 15 crystals, 48 su trigger

- **Date**: 2026-12-24T00:10:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/twister.md > Placeholder stats` (Mines)

## What changed and why
The user set three mine values:
- **Activation radius 48 su** (was 32). An enemy's centre within 48 su starts the fuse.
- **Damage 300 total** over the 64 su blast, **+50%** (was 200).
- **Buy Mine: 15 Space Crystals** (was 25). Purchase time stays 5 s.

Designer arithmetic for a unit **centred** on the blast, after FullArmor:

| Unit | Damage |
|---|---|
| Light infantry | about 13 |
| Heavy infantry | about 31 |
| Assault Bike | about 50 |
| Lancer (as a bystander, since hover units don't set mines off) | about 85, shields first |
| Raptor | about 108 of 125 |
| Seeker | about 123 of 100, a kill |
| Shadebringer and Twister | about 135 |

These figures hold only if the unit is still over the mine when it goes off. The **fuse (0.5 s) is still under discussion**, because a vehicle moving at 240–288 su/s travels 120–144 su during it.

## Implementation impact
New mine trigger radius, damage and price.

## Verification
- An enemy whose centre passes within 48 su of a mine sets it off.
- A stationary Seeker parked on a mine is destroyed by it.
- Buy Mine costs 15 crystals.
