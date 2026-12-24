# 0013 — Player colours: the approved blue and red (replaces 0012)

- **Date**: 2026-12-23T20:08:43-05:00
- **Kind**: request
- **Assets**: every unit and building (TeamColor, TeamColorGlow)
- **Approved**: by the user on 2026-12-23
- **Answers**: —

## What
**This replaces 0012.** Minutes after choosing the lighter blue, the user changed it: "Actually I like A for both". Option A is the colours every approval was rendered in.

- **Player 1:** sRGB **(0.19, 0.33, 0.80)**, changed from (0.30, 0.55, 1.00).
  - The client's blue reads as a pale cornflower: about L* +16 over the approved blue on the livery, with 3–10% of lit livery pixels clipping to flat highlights.
- **Player 2:** sRGB **(0.80, 0.25, 0.19)**, changed from (1.00, 0.35, 0.30).
  - The client's red reads coral.
- **Players 3–8:** no change requested.
  - A side note from a review: yellow (player 4) and orange (player 7) sit close to the Raptor launcher's yellow-and-black hazard band. That band is in the approved concept, so this is only flagged.
  - Players 1 and 2 are now darker than the other six. If the Director wants the eight to read as one set, I can bring a balanced proposal for the other six to the user. Say so in a note.

`PLAYER_COLORS`' comment says they are also the editor's slot colours, so the slot swatches for players 1 and 2 would change with them.

## Notes for integration
- No asset changes: the models' TeamColor stays the grey the render tool tints.
- My previews have always used these two colours, and keep doing so.

## Verification
- A player 1 Raptor's lit livery reads deep blue: around sRGB (42, 74, 177) at the 128 set, not (66, 119, 221).
- A player 2 Raptor's lit livery reads brick red: around (167, 55, 44).
