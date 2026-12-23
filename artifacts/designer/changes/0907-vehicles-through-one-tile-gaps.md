# 0907 — Light vehicles fit through one-tile gaps; Lancer narrowed to 60 su — question for the Director on clearance

- **Date**: 2026-12-23T03:50:00Z
- **Answers**: Q0324
- **Docs**: `systems/units.md` (Vehicles through one-tile gaps, before "Moving units must pathfind around occupied space"); `factions/colonists/units/lancer.md` (Silhouette, FullArmor)

## What changed and why
The user feels the narrow vehicles should get through one-tile gaps. Their path is planned **by width**, not length. **Every light vehicle fits through a one-tile (64 su) gap with at least 2 su to spare on each side** (option A of the two margins offered).

| Vehicle | Width | Note |
|---|---|---|
| Assault Bike | 36 su | |
| Raptor | 52 su | |
| Seeker | 60 su | unchanged |
| Lancer | **60 su** | narrowed from 64 |

The Lancer is now 84 × 60:
- area about 3958 su², ×6.91 a light infantry unit;
- FullArmor about 6.91.

A vehicle may scrape round a turn inside a narrow gap. The un-sticking rule handles that.

Side effect (designer arithmetic): a Seeker's Last Resort touching the Lancer's side still covers it entirely. It now deals about 77, so 20 to the shields and about 50 to HP after armour, leaving about 30 of its 80 HP.

## Question for the Director (the user asked for it)
**Is 2 su of clearance on each side enough for your pathing to route a vehicle through a one-tile gap reliably?** If you need more, say how much. The user is willing to narrow the non-Bike vehicles further. The alternative offered was 4 su a side, with the Seeker and Lancer at 56. Please answer with a question file. Meanwhile, build to 2 su a side.

## Implementation impact
- Path planning for vehicles uses the unit's width, not a square of its longest side. This replaces the "keep out of one-tile gaps" behaviour as built.
- Lancer Silhouette 84 × 64 → 84 × 60.
- One-tile gaps are no longer an infantry-only wall-in against light vehicles.

## Verification
1. With two buildings one tile apart, a Bike, Raptor, Seeker or Lancer ordered through the gap is routed through it, not around.
2. Each passes, scraping at worst.
