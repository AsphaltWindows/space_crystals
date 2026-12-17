# Playtesting the game flow and the menus

The design is `core/game_flow.md`. A launch with no flag opens the **main menu**; every screen below is reached from
it with the mouse. This guide says what to try on each and what should happen. (`--game`, `--scenario`, `--map` and
the other flags that start a game, `--editor` and `--replay` still skip it: [the README](README.md).)

```sh
cargo run
```

## The main menu

Five buttons: **Custom Game**, **Arena**, **Map Editor**, **Load Replay**, **Exit**. Try:

- Hover and click each; a button you click does what its name says and nothing else.
- **Exit** closes the game at once, with no question.
- Nothing of a game shows behind the menu (no map, no HUD), and no key does anything in a game.

## Custom Game

A 1v1 against the computer: Player 1 is you, Player 2 "the computer" with a profile.

- **Dropdowns**: each player has a faction dropdown (one entry per faction, and Random); Player 2 also a
  profile dropdown. Open one, pick a row; a click elsewhere closes it without a change. Both names read **Player 1**
  and **Player 2 (computer "profile")**, the profile in quotes, and follow the profile you pick.
- **The map list** shows every map with two or more start positions. A map that can't be played is listed greyed out
  with its reason, and a click on it picks nothing. Pick one: its name and description show at the right.
- **Start** is greyed until a map is picked. Click it: the game starts at once on that map, you as Player 1 with the
  faction you chose (Random picks one of the four now), the computer as Player 2. Start on a map with more than two
  start positions a few times: the positions change from game to game.
- **Back** returns to the main menu.

In the game, **F10** opens the playtest menu: **Resume**, **Restart**, **Quit**. **Quit returns to the main menu**
(not out of the program). Look for: no leftover of the game on the menu (selection, HUD, the playtest menu), and a
new Custom Game starting clean.

## Every game is saved as a replay

A game that ends (Victory, Defeat or Draw) or is left (**Quit** or **Restart** in the playtest menu) is saved in
`replays/`, named by its date and time. Quit on purpose with buildings standing: leaving is a **defeat**, so the
replay's result is Defeat for you and Victory for the computer, and your buildings and units stand **neutral** in the
replay's last moment (a Syndicate leaver's units inside the network are gone). Play two or three short games, ending
one by winning, one by Quit and one by Restart, before the next section.

## Load Replay

The list shows the saved replays, newest first. Each row shows the date and time, the map, both players with their
names and factions, and the result. Try:

- A game you quit shows **Defeat** for you; the row of a game you won shows Victory.
- With no replay saved, the list says so, and **Back** still works.
- A file that isn't a replay, or a replay that can't be played, is not a row that crashes anything: you see the
  reason in the line under the list.
- Click a row: the **replay viewer** opens it. **Back** returns to the main menu.

## The replay viewer

A replay starts in **full vision**, playing at 1x. Try:

- **Vision**: switch between **Player 1**, **Player 2** and full vision. A player's view shows exactly what that
  player saw (fog included); the top bar says which, and says **`Fog off (F3)`** when the fog is off.
- **Speed**: pause, 1/2x, 1x, 2x, 4x; the current one is marked. A speed button resumes a paused replay.
- **The progress bar** (above the HUD bar) shows how far in the game the replay is, with the time. **Click it** to jump
  forward and then back: the game's state at the new moment must be what you saw at that moment the first time (units
  where they were, a destroyed building standing again after a jump back before its destruction).
- **The toggle** hides and shows the progress bar.
- The camera moves as in a game, and a unit can be selected to see its info, but **no order** does anything.
- **At the end** the replay stops on the last moment and shows the result (the end banner); jump back with the bar
  and watch it again.
- **Leave** returns to the main menu. Open a second replay after it: nothing of the first (fog, selection, pace)
  stays.

## The Arena from the menu

**Arena** opens a setup screen: blank ground, two sides, a toolbar on top. Try:

- Shape the ground with Paint, Height and Fill, as in the map editor; Undo and Redo take each step back and forward.
- Pick each side's faction in the right panel. Changing it clears what that side had placed and researched.
- Pick a side's unit or defensive structure from its palette and click the ground (Place) to put it there. A placement
  that breaks a rule (on blocked ground, too close to something) is refused, and the status line says it can't place the
  object there, and why.
- With Place, a ghost of the object follows the cursor: green where the setup takes it, red where it doesn't (the
  click then gives the reason).
- The selected object is outlined in yellow, as on a map. Every object with a problem is outlined in red until it is
  mended.
- The right panel lists the setup's Problems with their count: one red line each, the object named and the reason. A
  click on a line selects that object, centres the view on it and shows the line in the status line. With none, the
  list says in green that the fight can start.
- Select picks a placed object; Delete removes it; Undo brings it back.
- Turn with R and Shift+R (a quarter turn each way), F and Shift+F (mirroring), or the turn buttons: with Place, what
  is about to be placed (a unit faces east until turned, and keeps the turn for the next ones); with Select and an
  object selected, the object itself, one Undo step, refused with the reason when it gives the setup a problem. With
  an object selected F mirrors it instead of choosing Fill.
- With Select, press a placed object and drag: it moves with its occupants, snapped to the tiles. The drop is one Undo
  step; where it would give the setup a problem it hadn't, it is refused with the reason and the object returns.
  Deleting an object, or removing an occupant, is never refused.
- Select a placed caster (a Cults' Disciple, for one): a box over the ground's bottom left corner shows its kind and
  side, and its energy in a field, its normal start until changed, beside the range it may take, from 0 to its maximum.
  Type a value and press Enter (or click elsewhere): it starts the fight with that energy. A value above its maximum, or
  a text that isn't a whole number, is refused with the reason in the status line, and the field shows the energy kept.
- Select a placed Cults unit: the same box has an **Enhanced Constitution** and an **Improved Metabolism** button, each
  switching it on (lit) or off for that unit alone; the side's army total counts them. Each change of energy or
  augmentation is one Undo step; Undo also clears the selection, so the box hides. A unit with neither shows no box.
- Select a placed Bunker or Garrison: the box also shows how many units it holds of its capacity, a row for each
  occupant (its kind, its energy or augmentation buttons where its kind has them, and **Remove**), and an Add row
  with a button for each of the side's unit kinds the structure admits (no other kind is offered). Add units until it
  is full: the next is refused with its capacity in the status line. An added unit starts at its kind's normal energy
  with no augmentation; change them in its row as for a placed unit. Each add, removal and change is one Undo step.
  In the fight the occupants start inside the structure and fire from it; the side's army total counts them.
- Press a side's **Research** to show its research in place of its palette (**Units** brings the palette back): each
  level line (weapon and armour upgrades) has a button per level from 0, the side's level lit, and each one-off research
  a button of its own, lit while it is on. Level 2 gives the side levels 1 and 2 of that line, 0 none of them; Undo and
  Redo take each change back and forward. The side's line under its faction counts the research it has.
- Under each side's faction, two lines total what the side would cost: its army (the units and structures placed) and,
  apart, its research; they stay in view under Units and under Research alike. Each reads Space Crystals, then
  Supplies, Flux and Recruits where something costs them: six Peacekeepers read 420 Space Crystals, a Colonists'
  Psion adds its Flux, a Cults' Disciple its Recruit, and a research level shows on the research line only. Placing,
  deleting, a research change, an augmentation switched, a faction change, Undo and Redo change them at once.
- Choose the side you play and the AI's mode for the other side.
- **Start** is off until the setup has no problem; a click there while it is off says why. Start begins the fight with
  nothing moving until then; the other side is played by the combat AI in the mode chosen.
- Name the setup in the left panel's Setup section and press **Save** (or Ctrl+S): it is saved under its name in
  `arena/`, with the ground, both sides' factions, objects (their energy and augmentations too) and research, the side
  played and the AI's mode, and appears in the list of saved setups under the name. A new setup with a name already
  taken is saved beside it, numbered.
- Click a saved setup to load it: everything comes back as it was saved, with nothing selected and a fresh Undo
  history. A setup saved or loaded once saves back to its own file, also after a fight's **Edit**.
- With unsaved changes (the ground, a side, the side played or the AI's mode), loading a setup or closing the window
  only warns: do it again to discard them. **Main Menu** then asks: **Save** saves and leaves, **Discard** leaves,
  **Cancel** (or Esc) stays. Without unsaved changes, Main Menu leaves at once.

In the fight, **F10** opens the playtest menu: **Resume**, **Restart**, **Edit**, **Quit**. Try:

- Let the fight run to its end. The banner says VICTORY, DEFEAT or DRAW, and the panel under it shows the results: the
  winning side (or a draw), how long the fight took, and each side's survivors with their HP, those inside a structure
  marked "(inside)". Its buttons are **Restart**, **Edit** and **Quit**.
- **Restart**, at the end and from F10: the same fight again from its start, the same side played, the AI in the same
  mode.
- **Edit**, at the end and from F10: back to the setup screen with everything as you left it: the ground, both sides'
  factions, objects and research, the side played and the AI's mode. Change something and Start again.
- A fight that stalls (the AI on Hold position, your units out of its reach) can be left from F10: Restart, Edit or
  Quit.
- **Quit** returns to the main menu; its **Arena** then opens a blank setup again.

## The Map Editor from the menu

**Map Editor** opens the editor on a new default map, with **New** and **Open** a click away. Try:

- A change to the map, then **Main Menu**: the editor asks first whether to **Save**, **Discard** or **Cancel**. Cancel
  stays, with the change; Save saves and leaves; Discard leaves without saving.
- With no change, **Main Menu** leaves at once.
- **New** with unsaved changes asks first as well; the leaving dialog stays on top of the new-map dialog.
- A map you save is in the Custom Game list on the next visit (if it has two start positions).

## Reporting

Say the screen, what you clicked, what you expected and what happened; for a replay, its file name from `replays/`.
The screens' scripted pictures (what the Director looks at) are in `qa/menus/README.md`.
