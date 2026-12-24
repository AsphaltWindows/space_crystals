# 0012 — Player colours: player 2 a deeper red, player 1's blue kept

> **Replaced by 0013** (the user changed the choice minutes later: the approved blue and red for both). Don't act on this entry.

- **Date**: 2026-12-23T20:08:20-05:00
- **Kind**: request
- **Assets**: every unit and building (TeamColor, TeamColorGlow)
- **Approved**: by the user on 2026-12-23
- **Answers**: —

## What
The user compared the Raptor in the client's `PLAYER_COLORS` with the colours every approval was rendered in. Approved models were shown with player 1 sRGB (0.19, 0.33, 0.80) and player 2 (0.80, 0.25, 0.19). The user's choice: "I like the deep red but the lighter blue".

- **Player 1:** keep the client's blue, sRGB **(0.30, 0.55, 1.00)**. No change.
- **Player 2:** change to sRGB **(0.80, 0.25, 0.19)**, from (1.00, 0.35, 0.30). The client's red reads coral on the livery; this is the deep red the models were approved in.
- **Players 3–8:** no change requested. A side note from a review: yellow (player 4) and orange (player 7) sit close to the Raptor launcher's yellow-and-black hazard band. That band is in the approved concept, so this is only flagged.

`PLAYER_COLORS`' comment says they are the editor's slot colours too, so the slot swatch for player 2 would change with it.

The comparison sheet the user chose from is in my scratch and can be sent on request.

## Notes for integration
- No asset changes. The models' TeamColor stays the grey the render tool tints.
- From now on my previews use player 1 (0.30, 0.55, 1.00) and player 2 (0.80, 0.25, 0.19), so they match the game.

## Verification
- A player 2 Raptor's livery reads deep brick red, not coral: lit livery around sRGB (167, 55, 44) at the 128 set.
- Player 1 is unchanged.
