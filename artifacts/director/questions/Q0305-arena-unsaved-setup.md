# Q0305 — Does the Arena protect an unsaved setup as the map editor protects a map?

- **Date**: 2026-12-17T16:45:00Z
- **Blocking**: no. Proceeding on: yes, as the map editor does. With unsaved changes, Load and closing the window
  each need a second click, and Main Menu first asks Save, Discard or Cancel. Changing the side played or the AI's
  mode counts as an unsaved change.
- **Docs**: `core/arena.md > After a fight` (Save and Load), `core/arena.md > Setup`, `core/map_editor.md`

## Question
Once setups can be saved and loaded by name, should the Arena warn before unsaved changes to a setup are lost (by
loading another setup, going back to the main menu, or closing the window)?

## Context
`core/arena.md > After a fight` adds Save and Load by name. Neither the Arena's doc nor the map editor's says what
happens to unsaved work.

The map editor, as built, protects a map. With unsaved changes:
- opening another map or closing the window takes a second click, and the status line explains why;
- Main Menu opens a dialog: Save, Discard or Cancel.

The Arena's setup screen is built on the map editor. Today it asks nothing: a setup can't be saved yet, and Main Menu
leaves at once.

## Options
- **A. As the map editor**: the guards above, also for the side played and the AI's mode. Implementation: the map
  editor's guards turned on for setups.
- **B. Ask nothing**: a setup is a quick test bench, and Load or Main Menu drops unsaved changes at once.
  Implementation: none for leaving; Load replaces the setup at once.
- **C. Keep the last setup instead of asking**: leaving keeps the setup, and the next visit to the Arena reopens it
  (also across runs of the game). Implementation: the setup is kept in a file the Arena reopens; no prompts.
