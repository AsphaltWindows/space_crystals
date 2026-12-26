# 1133 — Tier 2+ Tunnels: any two units whose widths add up to 88 su or less go side by side (extends 1132)

- **Date**: 2026-12-25T23:20:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/tunnels.md`: Look by tier ("Two abreast at Tier 2+ when they fit"); Walking in
  - `factions/syndicate/tunnel_menus.md` (ejecting)

## What changed and why
The user noticed two Assault Bikes would also fit abreast and chose a **general rule**, replacing 1132's infantry-only one. Through a Tier 2 or 3 Tunnel, **two units go side by side whenever their widths add up to no more than 88 su**. That keeps at least 8 su to spare on the 96 su path.

| Pair | Combined width | Abreast? |
|---|---|---|
| Two infantry | 82 su | yes |
| Two Assault Bikes | 72 su | yes |
| Assault Bike + infantry | 77 su | yes |
| Shadebringer (60) with anything | over 88 su | no |
| Laser Battery (80) or Subterranean Transport (88) with anything | over 88 su | no |

Entering and exiting both follow it. A unit that can't pair with the next one in the stream, or the odd last one, goes alone. Tier 1 Tunnels stay single file.

## Implementation impact
- **Pairing test**: the two units' widths must add up to no more than 88 su. For the Bike, its widest width counts (36 su, at the back).
- **Exit spots**: as 1132. Each half of the exit path has its own spot, used by the next pairable unit as soon as it is clear. A unit going alone needs the whole path's spot clear.
- **Supersedes** 1132's "vehicles still go alone": Assault Bikes now pair.

## Verification
- **Bikes**: eject 4 Assault Bikes from a Tier 2 Tunnel. They come out in two pairs.
- **Mixed stream**: eject a Bike, then a Guard. They come out together.
- **Shadebringer**: a Shadebringer always comes out alone.
