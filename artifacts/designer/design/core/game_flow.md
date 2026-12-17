# Game Flow and Menus

(user, 2026-12-12) How the player gets from launching the game to playing, editing maps and watching replays. **Everything returns to the main menu** (user): leaving a game, the map editor or a replay always lands on the main menu; only **Exit** closes the game.

## Main Menu
Shown when the game opens. Options (user):
- **Custom Game**: opens the Custom Game menu (below).
- **Arena**: opens the Arena setup, a test mode for fights (user, 2026-12-17; core/arena.md).
- **Map Editor**: opens the map editor (core/map_editor.md).
- **Load Replay**: opens the replay list (Replays, below).
- **Exit**: closes the game (designer reading: at once, no confirmation).

## Custom Game
(user, 2026-12-12) Sets up a game against the computer, then starts it.

### Players
**Two players for now** (user): **only 1v1 against the computer**; more players, human-vs-human and other setups come later (user, 2026-12-12).
- **Player 1**: the **human** player.
- **Player 2**: a **computer player** (core/game_rules.md > Computer players).

**Player names** (user, 2026-12-12; Q0249): shown as **Player 1** and **Player 2 (computer "rush")**, the computer's profile in quotes, on the Custom Game screen and in the replay list.

Each player has a **faction dropdown**: **GDO, Colonists, Syndicate, Cults** or **Random** (user). Random picks one of the four at random when the game starts.

Player 2 also has a **profile dropdown** listing the computer player's profiles (user; e.g. standard, rush, passive). The profiles are still the Director's playtest placeholders (core/game_rules.md > Computer players).

### Map
A **map list** to pick the map (user). It lists every map with **2 or more start positions** (user); on a map with more, the game uses two of them.
- **Maps that can't be played** (e.g. a Skirmish Default map whose Starting Layouts are incomplete: core/map_editor.md > Skirmish Default restriction) are **listed greyed out with the reason** and can't be picked (designer reading).
- The map's name and description (its metadata: core/map_editor.md > Map Creation) are shown for the selected map (designer reading).

### Start positions
**Random** (user): each player is given a different one of the map's start positions at random when the game starts, so neither player knows in advance where the other starts.

### Starting and leaving
- **Start** begins the game with these settings (designer reading).
- **Back** returns to the main menu (designer reading).

## In a game
The in-game menu is still the temporary **Playtest menu** (core/game_rules.md > Playtest menu): **Restart**, **Quit** (which now **returns to the main menu**), and Resume.

## Replays

### Saving
(user, 2026-12-12) **Every game is saved as a replay, always**: when the game ends (Victory, Defeat or Draw: core/game_rules.md > End of Game), and also when it is **left before the end** (Quit, Restart; the replay then ends where the game was left). **Leaving counts as a defeat** for the player who left (user, 2026-12-12; Q0249; core/game_rules.md > End of Game), so the replay's result is Defeat for them and Victory for the other player.
- **Saved automatically**, named by the **date and time** of the game (user): e.g. `2026-12-12 14-30-05`.

### Load Replay
The replay list shows the saved replays, newest first (designer reading). For each, it shows its date and time, the map, the two players with their names (Player names, above) and factions, and the result (designer reading; a game left early shows the leaver's Defeat: Q0249). Picking one opens it in the replay viewer; **Back** returns to the main menu.

### Replay viewer
(user, 2026-12-12) Rewatch a saved game.
- **Vision** (user): a replay **starts in full vision** (user, 2026-12-12); switch between **Player 1's view**, **Player 2's view** (exactly what that player saw, fog of war included: core/vision.md) and a **full-vision view** (the whole map, everything visible).
- **Speed** (user): **½×, 1×, 2×, 4×**, and **pause**.
- **Progress bar** (user): shows how far into the game the replay is. **Clicking on it jumps to that moment**, backward (rewind) or forward (fast-forward).
- **Hide the progress bar** (user): a toggle hides and shows it, to watch without it.
- The camera moves freely, as in a game (core/camera.md). Objects can be selected to see their info, but **nothing can be commanded** (designer reading).
- At the **end of the replay** it stops on the last moment with the result; the player can still jump back with the progress bar (designer reading).
- **Leaving** the viewer returns to the main menu.

**Later** (user, 2026-12-12): hotkeys for the viewer's controls; replay management (deleting, renaming).

## Map Editor
Opens the map editor with everything designed so far (core/map_editor.md; core/map.md). **It opens on a new default map** (user, 2026-12-12; Q0248), with **New** (the map creation settings: core/map_editor.md > Map Creation) and **Open** (the saved maps) a click away. **Leaving the editor returns to the main menu**; if the map has unsaved changes, the player is asked whether to save first (designer reading).
