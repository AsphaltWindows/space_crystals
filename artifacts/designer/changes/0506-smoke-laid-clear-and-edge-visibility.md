# 0506 — Smoke is laid clear behind the Shadebringer; a unit at the smoke's edge is seen by its tiles

- **Date**: 2026-11-29T11:10:00-05:00
- **Answers**: Q0212
- **Docs**: `factions/syndicate/units/shadebringer.md > Cover (toggle)`

## What changed and why
The user chose (1c) and (2a).
1. **Laid clear behind it, as the sludge is.** The smoke is laid far enough back that a **driving** Shadebringer's centre is never inside the piece it is laying, so Cover doesn't blind it.
   - **Placeholder** (designer): each piece is centred **one smoke radius behind its rear edge**, 28 + 32 = 60 su behind its centre.
   - **Parked:** it lays where it stands, by the Trail rules, so it is blind then.
   - **Its own smoke:** driving back into its own smoke blinds it too.
2. **A unit at the smoke's edge is seen by its tiles, as built.** A unit whose centre is in smoke but which also stands over a Visible tile outside the smoke **is seen**. Its own sight still follows the centre rule, so it sees nothing.

## Implementation impact
- **Point 1:** move the laying point from 28 su to 60 su behind the centre. The SCa reading that it is "blind while laying" no longer holds while it drives.
- **Point 2:** no change.

## Verification
1. Drive a Shadebringer with Cover on. It keeps its own vision ahead of it.
2. Park it. Its vision goes.
3. Put a unit with its centre just inside the smoke's edge. The enemy sees it if a tile under it outside the smoke is Visible.
