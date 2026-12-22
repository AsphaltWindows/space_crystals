# A0006 — A second sprite set at 128 px per tile for 1440p and 4K screens

- **Date**: 2026-12-22T15:00:00Z
- **Blocking**: nothing now; the render step's approval sheets and the models' level of detail follow the answer. The render tool's side is in hand-off 0006 to the Director.
- **Docs**: `core/art_direction.md > Native Pixel Scale` (64 px per tile; "On screen": ×1.07 at 1920, ×1.43 at 2560, ×2.14 at 3840; "Memory"); `core/camera.md > Zoom` (28 grid units across, fixed)

## Question
Should the game have a second sprite set, rendered at **128 px per tile** from the same models, drawn on 1440p and 4K screens, with today's **64 px per tile** set kept as the base for 1080p?

The user asked for this proposal (2026-12-22: "Yes send them the proposal"), after "So I've asked around and apparently it's not uncommon for people to play RTS game in 1440p and even 4k", and decided that models are built to hold up at 4K ("Maybe we should be designing models for 4k to start").

## Context
- With the fixed 28 tiles across, a tile covers 69 screen px at 1920 wide, 91 at 2560 and 137 at 3840. Today's 64 px sprites are stretched ×1.43 and ×2.14 on the larger two, so they look soft.
- The sprites are renders of 3D models, so a second set needs no new art: the same models rendered at twice the resolution. The models already carry the detail; a 4K sprite (about 2.2 px per base su for the Colonists) is still coarser than the close-ups every model is checked at.
- The Art Director tested it on the approved Legionnaire and the Guard's laser (2026-12-22, scratch sheets shown to the user). It showed four things:
  - At 4K the 128 set, drawn ×1.07, shows the helmet, hands, sabre and the laser's fins and cells that today's set blurs.
  - At 1440p the 128 set shrunk ×0.71 and a dedicated 96 set look the same, so two sets cover the three screen sizes.
  - Nothing changes at 1080p.
  - Each player loads only the set for their screen.
- Readability stays judged at 64 px: the design's sizes are tuned to it, and it is where small things are hardest to read. The art pipeline now approves every unit's renders and animations at three sizes (1080p, 1440p, 4K).
- Both the user's reference games did the same: an original and a high-resolution graphics set.
- Memory and download size grow about 4× for the 128 set; whether that fits, and how the set is chosen, are the Director's (hand-off 0006).

## Options
- a. **Two sets** (the Art Director's recommendation): 64 px per tile, the base (1080p and below), and 128 px per tile (1440p and above), chosen by the window's size.
- b. 64 px only, as today: soft on 1440p and 4K.
- c. 128 px only: sharp everywhere, but every player pays 4× the memory and 1080p shrinks it to half.
- d. Three sets (64, 96, 128): the test found 96 no better at 1440p than 128 shrunk.
