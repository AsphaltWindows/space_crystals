# 0570 — Replays start in full vision; other front-end items deferred

- **Date**: 2026-12-12T13:30:00Z
- **Answers**: —
- **Docs**: `core/game_flow.md` > Custom Game > Players, Replays > Replay viewer

## What changed and why
The user settled the open points of 0569:
- **A replay starts in full vision** (0569 had this as a placeholder; it is now the rule).
- **Deferred to later**: hotkeys for the replay viewer, replay management (deleting, renaming), and every setup other than **1v1 against the computer** (more players, human vs human).

## Implementation impact
- Opening a replay shows the full-vision view first. Nothing else changes from 0569.
- Don't build viewer hotkeys, replay deletion or renaming, or non-1v1 setups yet.

## Verification
- Open any replay: the whole map is visible from the first frame. Switching to Player 1's or Player 2's view still works.
