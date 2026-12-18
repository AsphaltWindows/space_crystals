# Map editor

Read this when you touch the map editor.

## Map editor

`cargo run -- --editor [file.json]`, or the main menu's Map Editor, opens the map editor (`crates/game/src/editor.rs`
and `editor/`). It edits a map
(`MapDef`) and saves it as a map file (see Sim scenarios and tests). F1 in the editor lists the mouse and keys.

- **Starting**: with a file that exists, the editor opens it. With a file that doesn't exist yet, it starts a new map
  that Ctrl+S saves there. Without a file, it starts a new map with the creation dialog's defaults (Skirmish Default,
  64×48, 180° rotation, 2 slots), and `--editor --scenario <name>` opens a built-in scenario's map. A file that
  doesn't parse exits with code 2. A file that parses but fails validation still opens, with its problems listed, so
  that it can be fixed; `--player` is not checked against it (play-tests fall back to the first slot). The main
  menu's Map Editor opens a new map with the creation dialog's defaults, as `--editor` without a file does.
- **Entering and leaving** (`AppScreen::Editor`; *Front end > Map Editor*): `EditorPlugin` is always added, and its
  systems run only on the screens that edit ground (`AppScreen::edits_ground`, the run condition
  `front_end::editing`): the editor's, its play-tests included, and an Arena setup's (below). Entering the editor's
  (`editor::enter_editor`, in `OnEnter`) sets the editor up afresh on `EditorEntry`'s map (`--editor`'s on the first
  entry, `EditorStart`; a new default map otherwise, `EditorStart::new_map`). `editor::open_editing`, which both
  screens share, makes the document (whose revisions follow the last document's, of either kind, so that every cache
  keyed by a revision sees a change) and every other editor resource new (`editor::editor_resources`, one list of
  each one's reset and removal: the tools, selection, dialogs, problems, play-test setup and the rest), and sets
  `ClientMode::Editor`, the editor's viewport insets, the sim showing the document paused at tick 0 and the camera at
  the local player's start view; `enter_editor` then adds what a map has (the tools at the local player's slot, the
  starting status, the play-test setup and its problems, the files listing, the script) and `ConfirmClose`. The UI
  and the overlay spawn after it, with `DespawnOnExit` of the screen entered. A UI list spawned anew rebuilds
  whatever it last showed (`ui::lists::rebuild`). Leaving either screen (`editor::close_editing`, in `OnExit`)
  removes those resources, `ConfirmClose` included, sets `ClientMode::Game` and the game's insets, and puts the sim
  back to the empty one of before any game (`front_end::launch::idle_sim`). The toolbar's Main Menu
  (`EditorAction::Leave`) shows the main menu at once when the document, a map or an Arena setup, has no unsaved
  changes (`EditorDoc::is_dirty`); otherwise it opens the leave dialog (`EditorUi::leave_asked`; `ui/dialog.rs`'
  `spawn_leave_dialog`, which each screen spawns with its own question, over the creation dialog): `LeaveSave` saves
  as Save does (a map or a setup without a file gets `files::path_for_new_map`) and leaves, or on a failed save closes
  the dialog to show the error; `LeaveDiscard` leaves; `LeaveCancel` and Escape close it. While it is open only those,
  Escape and the window's close apply; no button but Cancel has a key.
- **An Arena setup's screen** (`AppScreen::ArenaSetup`, `editor/arena.rs` and `editor/arena/`; `core/arena.md > Setup`
  and `core/arena.md > The fight`): the fight's ground, the two sides and the choices for the fight.
  - *Entry*: the main menu's Arena button (`MainMenuButton::Arena`, `front_end/main_menu.rs`) sets the screen;
    `arena::enter_arena` opens the editor (`open_editing`) on a new setup (`EditorDoc::arena_setup`): the blank ground
    (`sc_sim::scenario::arena::ground`) and two sides with nothing placed. It reuses `ClientMode::Editor` (the editor's
    input, no HUD, no fog); the screen and the document's `DocKind` tell the two apart. The map's own resources stay at
    their defaults; the files' list (`EditorFiles`) shows the setups' folder (`ArenaDir`), and closing the window asks
    the editor first (`ConfirmClose`). The systems of maps only run on the map screen; the actions of maps only
    (`EditorAction::map_only`: CameraStart, Layout, objects' owners, the map's description, size and slots, a new map
    and play-tests) change nothing in a setup (`Editor::fits_doc`).
  - *The screen* (`arena/layout.rs`, `spawn_arena_ui`): a toolbar (Select, Paint, Height, Fill, Place, Save, Undo,
    Redo, Start, Main Menu); a left panel with the Setup section (the name field, the file line, the saved setups'
    list and Refresh), then the Terrain and Height sections, built by the code the map editor's panels share
    (`ui/layout.rs`' `spawn_side_panel`, `field_row`, `spawn_status_line`; `ui/lists.rs`' `FileList`, which
    `rebuild_files` fills on both screens); a right panel with, per side, its faction, its totals (below), a Units and a
    Research switch (`EditorAction::ShowSideResearch`, kept in `EditorUi::side_research`, outside the document;
    `show_side_parts` hides the part not shown, each `SidePart`) and the part shown: its palette of kinds (`SideKinds`,
    `rebuild_side_kinds`; `placing::side_kinds`: the `placeable` kinds of the side's faction) or its research
    (`SideResearch`, `rebuild_side_research`, below), each filled anew when the side's faction changes; and the Fight
    section. Over the ground's bottom left corner, the selected object's settings (`ObjectPanel`, below). The buttons
    are the editor's (`ui::button`, `UiAction`, lit by `UiState::is_lit`); the help and status line say the Arena's
    words (`ui/texts.rs`). A side's faction is an undoable document edit that clears that side's objects and research
    in the same step.
  - *`ArenaFight`* (`arena/fight.rs`): the side played and the combat AI's mode (`CombatMode`), in a resource outside
    the document (as `PlayTestSetup` is); side 1 and attack-move until chosen. A change of either is not undoable,
    and marks the setup unsaved (`EditorDoc::mark_unsaved`, which `is_dirty` counts and saving clears).
  - *The setup's file* (`arena/file.rs`, `files::ArenaSetup`; `core/arena.md > After a fight`: setups are saved and
    loaded by name): pretty JSON in `arena/<slug>.json` at the repository root (`files::default_arena_dir`,
    git-ignored as `replays/` is; the `ArenaDir` resource, which outlasts the screen and which tests point at a
    temporary folder): its version (`files::ARENA_FILE_VERSION`), the ground (`MapDef`, whose name is the setup's),
    the start (`ArenaStart`) and the fight's choices (`ArenaFight`, its mode through `CombatModeDef`). The map
    editor's actions serve it: `Save`, `Open`, `SetName` and `RefreshFiles`, which `Editor::save` and `Editor::open`
    send to `save_setup` and `open_setup` by the document's kind. A new setup saves to `files::path_for_new_map` in
    the setups' folder, numbered when its name is taken; one loaded or saved once saves back to its own file
    (`EditorDoc::path`). `files::load_arena` refuses a file it can't read, of another version or none, that doesn't
    parse, or that the screen can't show (other than two sides, or a side played it hasn't), the reason in the status
    line; a setup whose fight can't start (`Scenario::validate`) saves and loads, its first problem as a warning.
    Loading replaces the whole setup (`EditorDoc::arena_setup`) and the fight's choices: the history starts again,
    nothing is selected, the side and kind being placed reset, and Place gives way to Select. The
    setup's unsaved changes are guarded as a map's: Load and the window's close (`ConfirmClose`) are asked for twice
    (`Editor::confirmed`), and Main Menu opens the leave dialog.
  - *Placing* (`arena/placing.rs`): `EditorTools::side` is the side being placed; with Place, a click adds the selected
    kind (units and defensive structures) at the snapped point. The candidate `ArenaStart` is validated by
    `Scenario::arena(..).validate()`; any problem the new object adds to the setup refuses it (its own named first, so
    an overlap with the other side's object counts too), with a message naming the problem in the status line, otherwise
    `edit_arena` adds it as one undo step. Select picks the object under the pointer (`arena_object_at`;
    `Selection::ArenaObject { side, index }`), Delete removes it, one undo step, never refused (it ends a drag first).
    Placing, a drop and an object's settings share one check, `placing::new_problem` (the object's own problem first).
  - *The preview* (`arena/preview.rs`, `arena/placing.rs`; `core/arena.md > Setup`, the Tools bullet): with Place, a
    ghost under the cursor, green where the setup takes the object and red where it doesn't. `placed_object` builds the
    object and `placement_refusal` checks it, both shared by the click and the ghost, so the two never disagree; the
    click gives the reason in the status line, the ghost does not. `update_arena_preview` caches the result on
    `GhostKey` (`ArenaGhost`, `ArenaPreview`), and the Arena's branches of `place_ghosts` (`overlay/markers.rs`) and of
    `draw_overlay`'s Place arm (`overlay.rs`) draw it; a unit's ghost is turned by `facing_angle` (`orientation.rs`).
  - *Problems and outlines* (`core/map_editor.md > Starting Layouts`: the editor shows what is missing): `sync_problems`
    (`editor.rs`) runs on both screens; on an Arena document it lists the setup's problems (`fight_scenario(doc)`
    validated), on a map as before. `draw_overlay` outlines the selected Arena object in the selection colour and each
    object with a problem in the problem colour, as a map's markers are.
  - *The list* (`ui/lists.rs` `rebuild_problems`, on both screens; `arena/start.rs` `problem_text` and `problem_lines`;
    `arena/object.rs` `object_name`): the right panel's Problems header counts them and each is one line, the object
    named and the sim's reason; with none the list says the fight can start. `focus_problem` (`view.rs`) selects the
    line's object, centres the view on it and puts the line in the status line.
  - *Turning* (`arena/moving.rs`): with Place, the turn keys and buttons turn the structure or unit about to be placed
    (`ArenaObject::orientation` for a structure as a map's spawns have it, `facing` for a unit: east until turned, kept
    for the next placements); with Select and an object selected they turn it, one undo step, refused with the sim's
    reason. So F mirrors a selected object instead of choosing Fill.
  - *Moving* (`arena/moving.rs`, `GestureKind::MoveArenaObject`): with Select, a press on a placed object selects and
    grabs it; a drag moves it with its occupants, snapped to the tiles; the drop is one undo step, refused with the
    sim's reason when it gives the setup a problem it hadn't with the object where it was, the object then back.
  - *Research* (`arena/research.rs`; `core/arena.md > Setup`, Research per side): a side's rows (`research_rows`) are
    the technologies its faction's structures research (`StructureDef::research`), in `ObjectKind::ALL`'s order and
    each structure's: a level line (`TechDef::line`) is one row, named by `ResearchLine::name`, with a button per level
    from 0 to its last; each run of one-offs is one row, a button each named by `TechDef::name`. `SetSideLevel` gives
    the side the line's levels 1 to N and none above (`set_level`); `ToggleSideTech` turns a one-off on with what it
    requires (`TechDef::requires`, in turn) or off with what requires it (`set_on`), so that the side's `techs` always
    pass the research check of `Scenario::arena(..).validate()`. Each is one undo step (`edit_arena`), none when it
    changes nothing; research its faction has none of is refused in the status line. The buttons of each line's level
    (`research::level`: its highest level the side has) and of the one-offs on are lit. The side's player gets its
    `techs` when the fight starts (the sim's `Scenario::arena`), and the setup's file keeps them.
  - *A placed object's settings* (`arena/object.rs`; `core/arena.md > Vision and energy`, Casters' starting energy;
    `core/arena.md > Setup`, Research per side): while Select has picked an object with settings, its panel
    (`ObjectPanel`, a box of its own, in view whatever the side panels scroll to) shows its kind and side, then for a
    kind with energy an Energy field (`TextField::ArenaEnergy`) with the range it may take (from 0 to its kind's maximum
    and the room its side's research adds, `max_energy`), and for a unit that can be augmented (`is_augmentable`;
    `factions/cults/augmentation.md > Eligibility`) an Enhanced Constitution and an Improved Metabolism button
    (`Augment`), lit while on. `rebuild_object_panel` fills it anew when the selected object or its maximum changes, and
    hides it while nothing with settings is selected (after Undo, which clears the selection, too). The field shows
    `ArenaObject::energy`, or its kind's start (`energy::start`) while that is `None`; a text that isn't a whole number
    is refused by the field's commit, any other number sets it (`EditorAction::SetArenaEnergy`). A button switches its
    Augmentation (`EditorAction::ToggleArenaAugmentation`). Each is one undo step through `Editor::edit_arena_object`,
    refused with the sim's reason in the status line when it gives the setup a problem it hadn't (`Scenario::validate`:
    energy above the maximum, for one), as placing is. The fight starts each object with its energy and Augmentations,
    and the setup's file keeps them.
  - *A structure's occupants* (`arena/object.rs`; `core/arena.md > Setup`, the defensive structures): for a selected
    structure that holds units (`HoldsDef`), the same panel goes on with how many it holds of its capacity, one row per
    occupant (`ArenaObject::occupants`) and an Add row. An occupant's row has its kind, its settings as a placed
    unit's (an Energy field for a caster, the Augmentation buttons for a Cults unit) and a Remove button
    (`EditorAction::RemoveArenaOccupant { side, index, occupant }`). The Add row offers one button per unit kind of
    the side that the structure admits (`admits`, the sim's own rule: nothing else is offered), each
    `EditorAction::AddArenaOccupant { side, index, kind }`; an added occupant starts at its kind's energy with no
    Augmentation. The settings' actions (`SetArenaEnergy`, `ToggleArenaAugmentation`) and the energy field
    (`TextField::ArenaEnergy`) carry `occupant: Option<usize>`, the occupant's place in its structure, `None` for the
    object itself, as the sim's `ScenarioProblem::ArenaObject` locates one. Each add, removal and setting is one undo
    step through `Editor::edit_arena_object`, refused with the sim's reason when it gives the setup a problem it
    hadn't (a full structure: `ArenaProblem::NoRoom`, with its capacity). A removal is never refused and
    doesn't go through `edit_arena_object` (`remove_arena_occupant`, unchecked); `placing::new_problem` is the shared
    check. The fight starts the occupants inside their
    structure, and the totals count them.
  - *Totals* (`arena/layout.rs`; `core/arena.md > Setup > Running cost totals`): under each side's faction, in view
    whichever of its parts is shown, two lines (`SideTotals`), its army's and its research's, never added together:
    the sim's `ArenaSide::totals` (the objects, their occupants and each Cults unit's augmentations; the technologies,
    the Temple's levels among them). Each reads its Space Crystals, then its Supplies, Flux and Recruits, each a figure
    of its own where it isn't zero, named as the HUD names them. `update_side_totals` writes them anew whenever the
    document changes, so a placement, a deletion, a research edit, an Augmentation switched, a faction change and
    their Undo and Redo show at once.
  - *Start* (`arena/start.rs`): enabled only while the setup validates with no problem (`fight_scenario`); the
    `StartFight` action reports the problem in the status line or sets `FightRequest`, and the exclusive `start_fight`
    calls `start_game` with `KeptArena::launch`: a `Launch` whose `combat: Vec<CombatSlot>` names the AI side and mode.
    A launch with combat slots runs only those AIs (`AiPlayers::fight`, `AiPlayers::combat_slots`); the replay's info
    names the combat AI and its mode and `leave_game` skips combat seats.
  - *`KeptArena`* (`arena/start.rs`) holds the ground, the start, the fight choices, the setup's file and whether it
    had unsaved changes across the game, for Edit to come back to, so that a setup loaded, fought and edited still
    saves back to its own file; entering from the main menu still gives a blank setup. `close_editing` (`editor.rs`)
    runs on leaving the screen after `start_game` has set the fight's sim up, so it leaves that sim alone while a
    `Launch` exists.
  - *After the fight* (`arena/after.rs`; `core/arena.md > After a fight`, and `core/arena.md > The fight` for leaving
    mid-fight): a game is an Arena fight when its launch has combat slots (`Launch::is_fight`); every other game's
    menus and results stay as they were. A fight's playtest menu (`playtest_menu.rs`, `PlaytestMenu::buttons`) adds
    Edit before Quit, in F10's menu during the fight and in the end's (`PlaytestMenu::GameEnd`). The end's shows the
    results above its buttons (`MenuContent::of`; `MenuLayout::of_content` gives them a row, `MenuPart::Results` with
    a `ResultsText`, and widens the panel to their longest line), read off the sim once it is over by
    `FightResults::of` (`lines` gives the text): the winner, or a draw when no side is left; the time the fight took
    (the outcome's tick); each side's survivors with their HP. The survivors are what the sim's own rule for the
    fight's end counts (`sc_sim::economy::defeat::counts`), the units it holds off the map included (`Sim::held`,
    such as those inside a structure), marked as inside. Restart is the playtest menu's (`playtest_menu::restart`):
    the same `Launch` again, so the same scenario, side played and combat slots, the combat AI in the same mode. Edit
    (`edit_fight`) leaves the fight as Quit leaves a game (`front_end::launch::leave_to`) for `AppScreen::ArenaSetup`,
    with the `EditKept` mark set: `enter_arena` then opens the `KeptArena` setup as it was left (its ground, its
    sides, the fight's choices, its file and its unsaved changes) instead of a blank one.
  - Tests: `crates/game/tests/arena/` (`after.rs`: a fight's end, its results, Restart, Edit, F10's menu; `files.rs`:
    a setup saved and loaded by name, numbered when its name is taken, saved back to its file after a fight, Load and
    Main Menu over unsaved changes, a bad file refused, a setup with a problem loaded with a warning). Each test app
    saves and lists its setups in a temporary folder of its own (`ArenaDir`), never in the repository's `arena/`.
- **Files**: maps live in `maps/` at the repository root (`editor::files::default_maps_dir`), and new maps are saved
  as `maps/<name>.json`. Saves are atomic: `files::save` writes a hidden temporary file next to the target (named
  after the process too, so that two processes writing one file never write into each other's), flushes it and
  renames it over the target. Replays are written the same way (`files::write_atomically`). `maps/dev_skirmish.json` is the built-in `dev_skirmish` saved by the editor. `maps/playtest.json`
  is the map to playtest on (`docs/playtest/README.md > Starting a pairing`): `dev_skirmish`'s terrain,
  each base beside the Cults' reference crystal line. A test checks that every map in `maps/` is playable, that the
  editor saves it unchanged, byte for byte, and that `dev_skirmish.json` still matches the built-in.
- **Actions**: every change is an `EditorAction` (`editor/actions.rs`), queued in the `EditorActions` resource and
  applied in `EditorSystems::Apply`. The input layer's actions, the UI's buttons, the text fields and the window's
  close button only queue actions. The edits are plain functions (`editor/terrain.rs`, `editor/objects.rs`,
  `editor/presets.rs`, `editor/document.rs`) and sim-side helpers (`Map::resize`, `Map::connected_region`,
  `MapDef::resize`, `add_slots`, `remove_slots`, `regenerate`).
- **Input** (`editor/input.rs`): the editor reads only the shared input layer (see Client architecture > Input), in
  the editor's input context. Its keys are `InputAction::Editor(EditorInput)` entries of `Bindings`, rebindable like
  the game's, and `editor_keys` turns the pressed ones into `EditorAction`s (`editor_action`). `editor_pointer` turns
  the `Pointer` into the pointer's actions: its ground point into `Hover`; the `UseTool` press (left button,
  `Pointer::press`) into `Press`, a `Drag` every frame to `MapPress::drag_ground` (over UI nodes on the view too, not
  off it) and `Release`; `Eyedropper` clicks (right button, `MapClick`) into `Pick`; and the `Zoom` wheel
  (`ActionState::scrolled`) into `Zoom` at the cursor. Over the UI nothing starts, by the layer's over-UI test (the
  F1 help is a full-window UI node). While a text field has the keyboard no binding fires. The middle-mouse grab,
  the arrow keys, G and Esc are the shared actions.
- **Document**: `EditorDoc` holds the document, its file and the undo history. A document (`DocKind`) is a map or an
  Arena setup, whose sides (`ArenaStart`) are kept beside its ground, never in `MapDef::spawns`. The history keeps one
  snapshot of both per completed action (a whole stroke, drag or field edit, or `EditorDoc::edit_arena`), so that one
  history covers the ground's strokes and the sides' objects. Its dirty flag is worked out once per change, not per
  frame. When the document changes, the editor replaces the sim with `Sim::preview` of the map with its default
  setup, or of the fight (`Scenario::arena`: each side's objects with its player, as the fight starts). That is a sim
  at tick 0 that shows every spawn that fits on the map, even when the map is invalid, so the game's map and object
  rendering show the document.
- **New maps** (`editor/creation.rs`): New opens the creation dialog (`NewMapDialog`, a modal panel), which edits a
  `MapSettings`: type, size, slot count, symmetry, name and description, with the placeholder limits shown and
  enforced (see Sim scenarios and tests). It offers only the slot counts and symmetries the other settings allow, and
  Create stays disabled until `MapSettings::check` passes. While it is open, other edits are refused; Cancel or Esc
  closes it. The map type and the symmetry are fixed once the map exists, and shown as such in the properties panel;
  a 90°-rotated map can only be resized to another square.
- **Map types** (`core/map_editor.md > Map Types`): on a Skirmish Default map, objects outside the Starting Layouts
  are neutral, so the editor offers no owner and refuses owned ones (`PlaceProblem::OwnedOnSkirmishMap`). Custom maps
  have no restrictions. A new Skirmish Default map lists its empty GDO, Syndicate and Colonists layouts as problems
  (`LayoutMissing`), so it can't be play-tested until they are placed with the Layout tool (see Starting Layouts
  below).
- **Starting Layouts** (`editor/layouts.rs` and `layouts/`; `core/map_editor.md > Starting Layouts`): the Layout tool
  (T) edits the layout of `EditorTools::faction` at `EditorTools::slot`, an editable slot (the generated ones follow it,
  turned to match). A click places `EditorTools::layout_kind` turned as `EditorTools::orientation` says, or grabs an
  object of the layout to drag it; Delete removes the selected one (`Selection::LayoutObject`); each is one undo step.
  The palette's Starting layouts section (`ui/starting.rs`) picks the slot, the faction and the kind, says what the
  layout lacks or that it is complete, and flags outdated layouts (`layouts::outdated_text`); choosing the tool scrolls
  the palette to it.
  - **What it offers** (`layouts::palette`): on a Skirmish Default map the faction's Starting Conditions with how many
    the layout may still take (a placed kind moves the tool on to the next one missing); on a Custom map every kind a
    player may own. Every faction has Starting Conditions, so every faction has a palette.
    Structures snap to tiles and units, such as the Colonists' Drones, go at the point clicked (`objects::snap_spawn`;
    `tests/editor/colonists.rs`). The Syndicate's palette is its Tunnel, Hideout and Agent; a Tunnel
    whose Tier 1 Tunnel Area reaches off the map or onto undrillable ground, or a Hideout outside that area, shows a
    red ghost and is refused with the rule's text (`rule_text`; `tests/editor/syndicate.rs`). The Cults' is their
    Recruitment Hall, Storage and six Recruits, and an incomplete Cults layout lists the Recruits it
    lacks and keeps the map from play-testing (`tests/editor/cults.rs`).
  - **Checks** (`layouts/check.rs::check_object`): the editor's own rules first (the Starting Conditions' kinds and
    counts on a Skirmish Default map, the editable part, no overlap with the object's own image), then the sim's:
    `MapDef::validate` of the map with the object in place, keeping only that object's problems. The sim is the
    oracle; the editor has no placement rule of its own, so no sight checks or warnings. The ghost
    (`LayoutPreview`, recomputed only when the document, the tools, the cursor or the gesture changed) shows the
    verdict, red on the refused tiles, and the status line says why.
  - **Overlay** (`overlay/layouts.rs`): while the tool is on, the other factions' layouts at the slot are drawn
    dimmed, the edited one outlined in the slot's colour, its Deployment Center's build area outlined, and the ghost
    with its images; the preview's sim plays the edited faction in every slot (`layouts::preview_scenario`), so it
    shows that faction's layouts. Layout objects with a problem are outlined in red with every tool.
  - **Problems** (`layouts/problems.rs::problem_lines`): the Problems list holds everything that keeps a play-test
    from starting (`PlayTestSetup::problems`: `Scenario::validate` of the map with the play-test setup, listed again
    whenever the document or the setup changes, `sync_problems`), so two slots' layouts in each other's way
    (`LayoutOverlap`) show as soon as the map has no problems of its own, not only when F5 is refused.
    It gives each layout that lacks objects one line that names them all and the tool (`"S1 GDO layout: add Deployment`
    `Center, Extraction Facility, Extraction Plate x2 (Layout tool, T); S2 follows"`), folding the generated slots'
    identical lines into their editable slot's. A click on a line chooses the slot, the faction and the first missing
    kind, or selects the broken object. A refused play-test (F5) shows the first line.
  - **Outdated layouts** are derived: a non-empty layout that isn't its faction's current Starting Conditions
    is flagged, so one still being placed is too (`"Outdated or unfinished"`); on a Custom map the line only says that
    the layout differs. Nothing is fixed automatically.
- **Symmetry**: the editor edits only the editable part (`MapDef::region`); the locked part is dimmed
  (`overlay/tints.rs`), and the generated slots' markers are drawn faded. Every edit of the locked part is
  refused with a status message that names it: strokes and fills there, placing, moving or selecting what lies there,
  and the generated slots' markers and values. After every action (`Editor::regenerate`), `MapDef::regenerate`
  rebuilds the locked part when the document changed; a selected object keeps its selection through it. Slots are
  added and removed in whole sets. An object that would overlap its own image is refused
  (`PlaceProblem::OverlapsOwnImage`, the placeholder rule). A file whose locked part differs is listed as
  `NotSymmetric` until its first edit regenerates it. The placement previews show a ghost at each image.
- **Custom tile presets** (`editor/presets.rs`, `core/map_editor.md > Custom Tile Presets`): Add custom preset makes
  "Custom n" with Plane's properties and look and chooses it; the chosen preset's name, properties and look are edited
  in the palette, each one undo step. The default presets are fixed (shown in one line), and a preset some tile still
  uses can't be removed (the status line says how many tiles). `MAX_CUSTOM_PRESETS` and `MAX_PRESET_NAME_CHARS` are
  placeholders.
- **Modes**: `ClientMode` is `Game`, `Editor` or `PlayTest`, and only the HUD, the editor and the input layer (which
  takes the game's bindings in a play-test, the editor's in the editor) look at it. F5 starts a play-test of the
  document with the play-test setup (`PlayTestSetup`, the Play-test panel): each slot's faction, which slot you play,
  the seed, and debug commands on. It is not part of the map. `Sim::try_new` must accept the map; the game runs at
  the game's zoom, and its top bar says `"Play-test (F5)"` (`hud::TopBarNote::PlayTest`). Only F5 returns
  (Esc is the game's Cancel), to the editor with the document, its history and the view unchanged. A play-test has no
  playtest menu (F10; *Client architecture > Playtest menu*), and starts with the map explored as a game does, unless
  `--unexplored` (`cli::into_config` sets the scenario's game options, which the play-test setup keeps), and with the
  infantry's start jitter, unless `--no-jitter`.
- **Unsaved changes**: New, Open, Quit and the window's close button (`WindowCloseRequested`, through
  `editor/input.rs::close_requests`; `platform::ConfirmClose` keeps the platform from exiting by itself) ask once with
  a status warning and go ahead when asked again, also during a play-test.
- **Positions**: every position in an `EditorAction` is a ground point (su), the one drawn under the cursor
  (`coords::ground_under`). `CenterOn` centers the view on where its point is drawn, and `Zoom { at }` keeps that
  drawn point where it is on screen.
- **Terrain tools** (`editor/terrain.rs`): Paint and Fill set presets and keep the heights; a Traversible preset is
  refused, with a status warning, on tiles more than 1 level steep (`terrain::refuses`). The Height tool works on
  corners: brush N covers N × N tiles and changes their (N + 1)² corners. Set gives them a level; Raise and Lower move
  each one level, once per stroke however often the brush passes. `Map::set_corner_heights` then cascades the slopes,
  so a height edit never leaves a too-steep tile. It may slope the ground under a resource: that is allowed and
  listed as a problem. The overlay previews each dab: the tiles, the corners it sets (white) and the ones the cascade
  moves (amber), from where they are drawn now to where they will be, and in red the tiles a paint would refuse.
- **Objects**: Place refuses spots off the map, overlapping another footprint or its own image, in the locked part,
  or, for resources and structures, on a sloped tile (the ghost turns red). A plate may go onto a patch that no plate
  covers, the one overlap the sim allows (`ObjectKind::may_overlap`). Structures are placed turned as R, Shift+R, F
  and Shift+F (or the Turn buttons) turned them while the Place or the Layout tool holds one (`editor/orientation.rs`:
  a quarter turn either way, a flip left and right or top and bottom, as seen; `EditorTools::orientation`), their
  footprints and ghosts turned with them; the same keys as the game's placement ghost. New objects get
  `SpawnSettings::defaults`; selecting one shows its values as text fields (the interval in seconds), which commit
  `SetSpawnSettings`, one undo step each.
- **View**: G toggles the grid, K the slope tint (flat green, sloped amber, too steep red, in the terrain's z band).
  The middle-mouse grab pans as in the game. The status line shows the tile under the cursor with its preset, the
  interpolated height there, its level, whether the tile is flat, sloped or too steep, and whether it is locked.
- **Selection** is a spawn index, a slot's marker or a layout object (slot, faction, index). An undo, a redo or a
  resize may shift the indexes, so they clear the selection; so does switching documents.
- **UI work follows changes** (review finding): each list (`ui/lists.rs`) is rebuilt only when what it shows
  changed, keyed so that a field being typed into survives marker moves and preset edits; the buttons are restyled
  when the editor's state changed or the pointer moved over them; the texts and fields refresh only when their values
  changed. Text fields commit in `EditorSystems::Input`, before the frame's actions, so a click elsewhere (Save, a
  tool, another field) applies the typed text first; Enter commits, Esc gives up the text.
- **Tests** (`crates/game/tests/editor/`: `session`, `edits`, `map_edits`, `creation`, `symmetry`, `review`, `input`,
  `units`, `layouts`, `colonists`)
  build a headless app with `AppConfig::editor`, push `EditorAction`s into `EditorActions`, call `app.update()`, and
  assert on `EditorDoc`, the sim, the view and the UI state. Positions are ground points, such as
  `TilePos::center()`. Tests of the input itself (`input`: keys, pointer, wheel, over the UI, typing) go through the
  layer's `InjectedInput` (`tap`, the virtual mouse, cursor and wheel). Never inject Bevy's raw input, except a text
  field's own keys (Enter, Esc) and the window's close button (`WindowCloseRequested`).
- **QA**: `--editor-script` applies its actions in the first frame, before any screenshot. The editor's sim stays at
  tick 0, so take screenshots at tick 0 unless the script play-tests (`"PlayTest"`).

```sh
echo '["FitMap", {"SetTool": "Paint"}, {"Press": [100.0, 80.0]}, "Release"]' > /path/to/edits.json
cargo run -- --editor maps/dev_skirmish.json --editor-script /path/to/edits.json --screenshot 0:/path/to/editor.png
```

- **UI**: bevy_ui with Bevy's `bevy_ui_widgets` feature (headless `Button`, `TextInput`, `ScrollArea` and
  `Scrollbar`) and `ui_picking`. Both side panels scroll with the wheel and with a scrollbar along their inner edge
  (`ui/layout.rs::spawn_side_panel`); the right one lists the problems before the play-test's slots, which run long
  on maps with many slots. Its font has ASCII glyphs only, so UI texts stay ASCII (`"Rotate 90", not "90°"`). The
  player slot colours, the overlay, locked-part, slope tint, dimmed-layout and build-area colours, the scrollbar's,
  UI sizes, `NEW_MAP_SIZE`, `MAX_DESCRIPTION_CHARS` and the sim's creation limits are placeholders.
