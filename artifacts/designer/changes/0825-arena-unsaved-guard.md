# 0825 — Arena: unsaved setups are protected as in the map editor

- **Date**: 2026-12-17T18:25:00Z
- **Answers**: Q0305
- **Docs**: `core/arena.md > After a fight` (Save and Load)

## What changed and why
The user chose option A. The Arena's setup is protected the way the map editor protects a map, since it is built on the editor's tools. With unsaved changes:
- **Load** and **closing the window** take a second click, and the status line explains why.
- **Main Menu** asks **Save, Discard or Cancel**.

Changing the side played or the AI's mode counts as a change.

## Implementation impact
Turn the map editor's guards on for Arena setups, as the Director proposed.

## Verification
1. Place a unit without saving, then press Main Menu. A Save / Discard / Cancel dialog appears.
2. Press Load with unsaved changes. Nothing happens until the second click.
3. Change only the AI's mode, then press Main Menu. The dialog appears.
