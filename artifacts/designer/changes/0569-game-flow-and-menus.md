# 0569 — Game flow and menus: main menu, Custom Game, replays

- **Date**: 2026-12-12T13:00:00Z
- **Answers**: —
- **Docs**: `core/game_flow.md` (new: whole file); `core/game_rules.md` > Computer players, Playtest menu (Quit, Restart), End of Game; `core/map_editor.md` (intro); `README.md`

## What changed and why
The user designed the game's front end: a **main menu** with **Custom Game, Map Editor, Load Replay, Exit**, and the rule that **everything returns to the main menu** (only Exit closes the game).
- **Custom Game:**
  - Two players for now: Player 1 human, Player 2 computer.
  - Each player has a **faction dropdown** (the four factions + **Random**); Player 2 also has a **computer profile dropdown**.
  - A **map list** of every map with **2 or more start positions**.
  - **Random start positions**.
- **Replays:**
  - **Always saved**, including games left before the end, named by date and time.
  - **Load Replay** lists them.
  - **The viewer** has three vision modes (Player 1's view, Player 2's view, full vision), speeds ½×/1×/2×/4× and pause, a **clickable progress bar** to rewind or fast-forward, and a toggle to hide the bar.

## Implementation impact
- **New:** the main menu at launch, the Custom Game screen, the replay list and the replay viewer.
- **Map editor:** entered from the main menu; leaving it returns there.
- **Playtest menu:** **Quit now returns to the main menu** instead of closing the game (replaces game_rules.md's "Quit: closes the game"). Restart and Resume are unchanged.
- **Computer players:** can now be chosen from the menu, not only the command line. Profiles are still the Director's placeholders.
- **Designer readings (flagged in the doc):**
  - Exit has no confirmation.
  - Unplayable maps are listed greyed out with the reason.
  - The selected map's name and description are shown.
  - The replay list is newest first and shows date, map, players + factions and result.
  - In the replay viewer you can select objects but not command them; at the end it stops on the last moment.
  - The editor asks to save unsaved changes before leaving.
  - Restart keeps the rolled Random factions and start positions.
- **TBD:** the default vision mode in the viewer (placeholder: full vision); viewer hotkeys; deleting or renaming replays.

## Verification
- **Launch the game:** the main menu shows Custom Game, Map Editor, Load Replay, Exit. Exit closes the game.
- **Custom Game:**
  - Set factions (try Random) and Player 2's profile, pick a map, and press Start.
  - Repeated starts on the same map put the players at varying start positions.
  - Maps with only 1 start position are not listed.
  - Back returns to the main menu.
- **In a game:** F10 → Quit returns to the main menu. A replay named with that date and time now appears in Load Replay. Finishing a game also saves one.
- **Open a replay:**
  - It plays the game back.
  - Switching to Player 1 / Player 2 / full vision changes the fog accordingly.
  - The speeds work.
  - Clicking the progress bar jumps back and forward.
  - The toggle hides and shows the bar.
  - Units can't be commanded.
  - Leaving returns to the main menu.
- **Map Editor:** it opens from the main menu, and leaving it returns there.
