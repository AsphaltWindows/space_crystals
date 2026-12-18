# 0828 — Units seen by their edge are drawn in full

- **Date**: 2026-12-17T19:00:00Z
- **Answers**: —
- **Docs**: `core/vision.md > Visible > Objects seen by their edge`

## What changed and why
The user confirmed the designer reading from 0820. An enemy unit that counts as seen because its edge is in sight is **drawn live and whole**, even over tiles that aren't Visible.

The reasons:
- What your units shoot is on screen and can be clicked.
- It never looks like a cloaked unit, since being shot by something unseen means stealth.

The accepted cost: at the fog's edge, a unit pokes out over fogged tiles.

Structures stay as in 0820, drawn by tiles.

## Implementation impact
No change from 0820's implementation note. The reading is now confirmed.

## Verification
A Rocketman fires at an enemy Peacekeeper at its full 7 grid units, where the Peacekeeper's tile is not lit. The Peacekeeper is drawn in full, and the missile's hit shows on it.
