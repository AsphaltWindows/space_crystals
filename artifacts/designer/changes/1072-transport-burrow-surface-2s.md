# 1072 — Subterranean Transport: Burrow and Surface take 2 s each

- **Date**: 2026-12-25T09:20:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/subterranean_transport.md`: Placeholder stats (Burrow and Surface); `> Entering the Tunnel Network loaded` (the surfacing time)

## What changed and why
The user set **Burrow and Surface to 2 s each**, down from 3 s (48 frames at 16 fps). This shortens the window in which the Transport is visible and targetable while digging in or coming up.

Since it moves one of its lengths (128 su) forward during each (1064), it now creeps at **64 su/s** while burrowing or surfacing (designer arithmetic).

## Implementation impact
- **Burrow**: 2 s (64 frames at 32 fps). **Surface**: 2 s.
- The automatic surfacing before entering a Tunnel also takes 2 s.
- The forward move is one length, straight ahead, spread evenly over the 2 s (1064): 64 su/s.
- Unchanged: these are Deploy-archetype orders; it is visible and targetable throughout; the end spot is checked and reserved (1065).
- **For the Art Director**: the burrow and surface animations should fit 2 s.

## Verification
- Burrow a Transport. It moves one body length forward and disappears after 2 s.
- Surface it. It rises over 2 s while moving one body length forward.
