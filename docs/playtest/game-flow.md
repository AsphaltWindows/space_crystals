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

The Arena is a test mode for fights (`core/arena.md`): you place an army for each of two sides by hand, choose each
side's research, then play one side against a combat AI that plays the other. It is meant for testing units and numbers
without playing whole games. It is reached from the main menu's **Arena** button; there is no map list, the ground is
blank and open, and the screen is the map editor's, with a second panel for each side.

### Setting up

**Arena** opens a setup screen: blank ground, two sides, a toolbar on top.

- **Ground.** Shape it with Paint, Height and Fill, as in the map editor; Undo and Redo take each step back and forward.
  The ground belongs to the setup, not to a map: the map editor has no fight mode and the Arena no map.
- **Sides.** Pick each side's faction in the right panel (both sides may be the same faction). Changing a faction clears
  what that side had placed and researched; Undo brings it back.
- **Placing.** Pick a side's unit, defensive structure or mine from its palette and click the ground (Place). A Drone
  Operator's drones aren't in the palette: they come only with their operator. A placement that breaks a rule (on
  blocked ground, too close to something) is refused, and the status line says it can't place the object there, and why.
  With Place, a ghost follows the cursor: green where the setup takes it, red where it doesn't. Select picks a placed
  object; Delete removes it; Undo brings it back.
- **Outlines and problems.** The selected object is outlined in yellow, as on a map. Every object with a problem is
  outlined in red until it is mended. The right panel lists the setup's Problems with their count: one red line each,
  the object named and the reason. A click on a line selects that object, centres the view on it and shows the line in
  the status line. With none, the list says in green that the fight can start.
- **Turning.** R and Shift+R (a quarter turn each way), F and Shift+F (mirroring), or the turn buttons: with Place, what
  is about to be placed (a unit faces east until turned, and keeps the turn for the next ones); with Select and an
  object selected, the object itself, one Undo step, refused with the reason when it gives the setup a problem. With an
  object selected F mirrors it instead of choosing Fill.
- **Moving.** With Select, press a placed object and drag: it moves with its occupants, snapped to the tiles. The drop
  is one Undo step; where it would give the setup a problem it hadn't, it is refused with the reason and the object
  returns. Deleting an object, or removing an occupant, is never refused.
- **Casters' energy.** Select a placed caster (a Cults' Disciple, for one): a box over the ground's bottom left corner
  shows its kind and side, and its energy in a field, its normal start until changed, beside the range it may take, from
  0 to its maximum. Type a value and press Enter (or click elsewhere): it starts the fight with that energy. A value
  above its maximum, or a text that isn't a whole number, is refused with the reason in the status line, and the field
  shows the energy kept.
- **Augmentations.** Select a placed Cults unit: the same box has an **Enhanced Constitution** and an **Improved
  Metabolism** button, each switching it on (lit) or off for that unit alone; the side's army total counts them. Each
  change of energy or augmentation is one Undo step; Undo also clears the selection, so the box hides. A unit with
  neither shows no box.
- **Occupants.** Select a placed Bunker or Garrison: the box also shows how many units it holds of its capacity, a row
  for each occupant (its kind, its energy or augmentation buttons where its kind has them, and **Remove**), and an Add
  row with a button for each of the side's unit kinds the structure admits (no other kind is offered). Add units until
  it is full: the next is refused with its capacity in the status line. An added unit starts at its kind's normal energy
  with no augmentation. In the fight the occupants start inside the structure and fire from it; the army total counts
  them.
- **Research.** Press a side's **Research** to show its research in place of its palette (**Units** brings the palette
  back): each level line (weapon and armour upgrades) has a button per level from 0, the side's level lit, and each
  one-off research a button of its own, lit while it is on. Level 2 gives the side levels 1 and 2 of that line, 0 none
  of them; Undo and Redo take each change back and forward. The side's line under its faction counts the research it
  has. Each side's research is its own.
- **Running totals.** Under each side's faction, two lines total what the side would cost: its army (the units and
  structures placed) and, apart, its research; they stay in view under Units and under Research alike. Each reads Space
  Crystals, then Supplies, Flux, Alloys and Recruits where something costs them: six Peacekeepers read 420 Space
  Crystals, a Colonists' Psion adds its Flux, a Warden its Alloys, a Cults' Disciple its Recruit, and a research level
  shows on the research line only. Placing, deleting, a research change, an augmentation switched, a faction change,
  Undo and Redo change them at once.
- **Tunnels.** The Syndicate's palette lists the Tunnel, the Null Chamber and the Vault. A selected Tunnel shows a
  **Tier** row (1, 2, 3; the tier it is at is lit; one Undo step each). The Null Chamber and the Vault must stand
  inside the Tunnel Area of a Tunnel of their side that is at their tier (2 and 1), and the setup says so when they
  stand outside every area, or in the area of a Tunnel below their tier, naming that Tunnel. A Tunnel also lists the units
  placed in its side's Network, with no limit: the panel offers the units the side's Tunnels let through by tier
  (infantry at tier 1, vehicles at 2, air at 3), added and removed as a structure's occupants are.
- **The fight's choices.** Choose the side you play and the AI's mode for the other side (attack-move or hold position).

### The fight

- **Start** is off until the setup has no problem; a click there while it is off says why. Start begins the fight with
  nothing moving until you give orders; the other side is played by the combat AI in the mode chosen.
- Both sides see the whole ground. Structures are placed complete and working, and a side starts with no resources.
- **F10** opens the playtest menu: **Resume**, **Restart**, **Edit**, **Quit**. A fight that stalls (the AI on Hold
  position, your units out of its reach) can be left from it.

### After a fight

Let the fight run to its end, when one side has nothing left. The banner says VICTORY, DEFEAT or DRAW, and the panel
under it shows the results: the winning side (or a draw), how long the fight took, and each side's survivors with their
HP, those inside a structure marked "(inside)". Its buttons are **Restart**, **Edit** and **Quit**.

- **Restart**, at the end and from F10: the same fight again from its start, the same side played, the AI in the same
  mode.
- **Edit**, at the end and from F10: back to the setup screen with everything as you left it: the ground, both sides'
  factions, objects and research, the side played and the AI's mode. Change something and Start again.
- **Quit** returns to the main menu; its **Arena** then opens a blank setup again.

### Saving and loading

- Name the setup in the left panel's Setup section and press **Save** (or Ctrl+S): it is saved under its name in
  `arena/`, with the ground, both sides' factions, objects (their energy and augmentations too) and research, the side
  played and the AI's mode, and appears in the list of saved setups under the name. A new setup with a name already
  taken is saved beside it, numbered.
- Click a saved setup to load it: everything comes back as it was saved, with nothing selected and a fresh Undo history.
  A setup saved or loaded once saves back to its own file, also after a fight's **Edit**.
- With unsaved changes (the ground, a side, the side played or the AI's mode), loading a setup or closing the window
  only warns: do it again to discard them. **Main Menu** then asks: **Save** saves and leaves, **Discard** leaves,
  **Cancel** (or Esc) stays. Without unsaved changes, Main Menu leaves at once.

### What to try

Each step is one of the design's checks (`core/arena.md`):

1. **Open ground, no power** (`core/arena.md > Setup`). From the main menu press **Arena**: the ground is
   open and flat and no map list shows. Make side 1 the GDO and place a Bunker with 2 Rocketmen in it (select the
   Bunker, add the Rocketmen); make side 2 the Syndicate and place a Laser Turret within their range, with a Tunnel
   of side 2 whose area encloses it. Start: the Bunker's Rocketmen and the Laser Turret both fire, though there is no
   power plant. Take the Tunnel away and the Laser Turret doesn't fire.
2. **Mines lose** (`core/arena.md > After a fight`). A side left with only mines has lost, as mines don't count. Make
   side 1 the GDO, give it only mines and side 2 a unit, and start: the fight ends at once, the mines' side the loser.
3. **High ground** (`core/arena.md > Setup`, Tools). With Height at level 3, raise a patch; place a turret on it and a
   unit of the other side below. Start: the turret is on the raised ground; a unit attacking it from below must come to
   its range minus 1. Press **Save**, leave to the main menu, open **Arena** and load it: the raised ground is back,
   with the turret.
4. **Whole-ground vision** (`core/arena.md > Vision and energy`). Place a Rocketman and an enemy unit 7 grid units away
   with nothing else near: the Rocketman fires at it, though it can't see so far on its own.
5. **Casters' energy** (`core/arena.md > Vision and energy`). Select a caster, type an energy lower than its start,
   Start: it begins the fight with that energy.
6. **Research per side** (`core/arena.md > Setup`, `core/arena.md > Running cost totals`). Raise one side's weapon level
   and turn on a one-off: its research line moves, the other side's does not, and the army line is unchanged. Compare
   the same fight with and without the research.
7. **After the fight** (`core/arena.md > After a fight`). Let a fight end: read the results; **Restart** plays it again
   from the same start; **Edit** brings back the setup as it was. Save it under a name, load it after leaving to the
   menu.
8. **A side's faction changed** (`core/arena.md > Setup`, Two sides). Place a few objects for a side and turn some of
   its research on, then pick another faction for it: its objects and research are gone. **Undo** brings them back, with
   the old faction.
9. **Unsaved changes** (`core/arena.md > After a fight`). Save a setup, then change only the AI's mode: **Main Menu**
   asks **Save**, **Discard** or **Cancel**. After a change, a click on a saved setup (Load) only warns; the second
   click loads it. Saved and unchanged, **Main Menu** leaves at once.
10. **The First Aid Tent** (`core/arena.md > Setup`, What can be placed). Make side 1 the GDO and place a First Aid Tent
    with Peacekeepers beside it, and give side 2 a unit that fires on them. In the fight, a wounded Peacekeeper within 3
    grid units of the Tent regains HP.
11. **Drones and mines** (`core/arena.md > Setup`, What can be placed; `core/arena.md > Vision and energy`). A Drone
    Operator's drone can't be placed alone. A mine can: make both sides the GDO, place a mine for side 1 and a
    Peacekeeper for side 2 near it, and play side 2. Started, side 2 doesn't see the mine, full vision or not; add a
    Missile Turret for side 2 within 6 grid units of it, and its detection shows the mine.
12. **The Tunnel Network** (`core/arena.md > Setup`, What can be placed). Make side 1 the Syndicate, place a Tunnel, set
    its tier to 2, place a Null Chamber inside the Tunnel's area (outside it, or at tier 1, the setup refuses it, with
    the reason), and put two Agents and an Assault Bike in the Tunnel's Network (the Bike is
    not offered at tier 1). In the fight, eject them from the Tunnel: both kinds come out and the Agents gain Insight.
13. **Free purchases** (`core/arena.md > Setup`, In-fight purchases are free; `core/arena.md > After a fight`). Make
    side 1 the GDO with a Field Engineer and a Twister, and side 2 a unit far off. In the fight, order the Engineer to
    build a Bunker: it costs nothing and takes its normal 20 s; its Barracks is refused, only the Bunker and the First
    Aid Tent are offered. Press Buy Mine on the Twister: the mine comes in 5 s, for nothing. Let the fight end: side
    1's results show a would-have-spent line of 125 Space Crystals (the Bunker's 100 and the mine's 25), side 2's list
    none. A Field Engineer's repair of a damaged Bunker is free too, and its cost joins that line; a purchase cancelled
    in the fight comes off the line instead of paying back.

### What isn't there yet

- The combat AI has attack-move and hold position only; smarter micro is left for later (`core/arena.md > The fight`).
- Hidden objects (underground, burrowed, cloaked, mines) stay hidden in the fight; full vision doesn't reveal them.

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
