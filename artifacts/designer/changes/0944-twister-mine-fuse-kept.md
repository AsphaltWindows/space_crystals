# 0944 — Twister mine fuse: 0.5 s kept, with the reason

- **Date**: 2026-12-24T00:20:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/twister.md > Placeholder stats` (Mines: delay)

## What changed and why
The user kept the mine fuse at **0.5 s**. It was written as 8 frames at 16 fps; at 32 fps that is 16 frames. The designer had offered 0.1875 s, which would catch fast vehicles right on top of the mine.

The user's reasons:
- "it's not the end of the world if a fast unit doesn't get hurt by it";
- mines are **more meaningful when many units try to travel across the field**: the first unit sets the mine off, and those following it are caught.

A lone vehicle driving straight through at 240–288 su/s is 72–96 su past the mine when it goes off, so it's mostly clear. Walking infantry, and anything that stops, turns or follows behind, is caught. The mine stays hidden to enemies while its fuse burns.

## Implementation impact
Make sure the fuse is 0.5 s at 32 fps (16 frames), not 8 frames.

## Verification
- An enemy column drives over a mine: the lead vehicle sets it off and is mostly clear; the vehicles behind it take the blast.
- The enemy never sees the mine or its fuse bar.
