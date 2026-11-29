# Q0220 — Looks: the Specter's bomb and descent, the Transport's burrowing, and an aircraft's ammo

- **Date**: 2026-11-29T09:40:00Z
- **Blocking**: no. Each is built with the plain looks described below; QA2's shots show them.
- **Docs**: `factions/syndicate/units/specter.md` (the bomb's fall, the vertical descent at the air door); `factions/syndicate/units/subterranean_transport.md` (Burrow and Surface, 48 frames each; hidden while underground); `systems/controls/hud.md`

## Question
The rules for these are built, but the docs give them no look. What should the player see for each?
1. **The Specter's bomb:** while it falls (24 frames), and where it will land.
2. **The Specter's descent and lift-off** through a Tier 3 Tunnel's air door (24 frames down).
3. **The Transport's burrowing and surfacing** (48 frames each).
4. **A burrowed Transport, to its owner.**
5. **An aircraft's ammo:** whether a Specter (one bomb) is armed or not.

## Context
What the phase QA2 saw in the game:
1. **The bomb:** a tiny dot beside the Specter, falling to its locked location, with no trail and no marker on the ground. The fall is the bomb's whole travel time, and targets can dodge it, so where it lands matters to both players.
2. **The descent:** the Specter looks the same over the door for all 24 frames, and is then gone. It can be hit during the descent.
3. **Burrowing and surfacing:** only the label changes, `STR` to `STB` and back, with no change while the 48 frames run. While it surfaces, its spot is reserved: ground units stop at its edge, and nothing can be built there.
4. **A burrowed Transport** is drawn to its owner exactly as on the surface, on top of whatever it is under, for example over an enemy Factory. Other players don't see it.
5. **Ammo:** nothing shows a Specter's ammo: not the unit, not its info panel, not its command panel. An unarmed Specter looks the same as an armed one.

## Options
For each, any of:
- **(a)** keep it as it is until the art pass;
- **(b)** a simple placeholder look now, for example:
  1. a marker on the bomb's landing spot while it falls;
  2. the Specter shrinking or fading through its descent;
  3. a progress bar while it burrows or surfaces, and its reserved spot outlined;
  4. a burrowed Transport drawn dimmed or as an outline;
  5. an ammo line in the info panel, or a pip on the unit;
- **(c)** something else, which the Designer specifies.
