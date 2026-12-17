# M21 — the Arena

The plan for `core/arena.md` (change entries 0814 and 0815). The Director adopted it on 2026-12-17 from two read-only surveys of the code, one of the sim's side and one of the client's. The open design points went to the Designer as Q0299, answered by 0817: the Arena has no map (an open arena instead), and every other reading was confirmed.

## Decisions (technical, the Director's)

### A fight is an ordinary game
- It is built from a `Scenario` with an Arena part: `Scenario { map, setup, arena: Option<ArenaStart> }`.
- The part has a serde default and is left out when `None`, so old replays and goldens stand.
- Replays, Restart (`playtest_menu::restart`), the recorder and the computer players work unchanged.

### The Arena part
- Per side it holds the side's objects:
  - the kind;
  - a unit's point and facing;
  - a structure's tile and orientation;
  - a structure's occupants;
  - a caster's energy;
  - a Cults unit's augmentations.
- It also holds the side's research: the techs completed, with each line's lower levels included.
- **The ground** is the setup's own terrain (0817, 0818; `core/arena.md > Setup`): a `MapDef` that starts as a flat, open map of 64 by 64 tiles with no objects and two slots, made by the sim, and that the player shapes with the map editor's terrain tools. `Scenario::arena(ground, start)` makes the whole scenario: the ground as given, the two sides' factions, the Arena part, and (from S2) the rules. A saved setup holds its ground.

### The rules are `SimConfig` flags
- The precedent is `start_explored`, hashed only while on. Each flag works on its own:
  - **`full_vision`**: every tile is visible to every player. Hidden objects stay hidden (Q0299 7).
  - **`power_free`**: structures work with no power, and a Syndicate expansion works with no parent Tunnel (Q0299 2).
  - **`defeat_when_nothing_left`**: a side with no units and no structures left loses, counting those on the map and those held (Q0299 6). This replaces the rule "the last structure lost".
- An Arena scenario sets all three.
- Army size limits need no rule, since they act only on production.

### Placement is checked by the sim
- The Arena part's validation reports each object's problems:
  - blocked ground, overlaps and footprints;
  - occupants that the structure doesn't admit, or more than it has room for;
  - energy above the maximum, or for a kind without a pool;
  - augmentation on a unit that can't be augmented;
  - techs from another faction.
- The setup screen asks the sim, as the map editor's Layout tool does (`crates/game/src/editor/layouts/check.rs:184-244`).

### Prices
- A public lookup gives a kind's price in Space Crystals, Supplies, Flux and Recruits. It generalises `hp_restoration/repair.rs:82-89`'s `recipe_of` with sites and expansions.
- Research prices come from `TechDef::cost`/`supplies`. Augmentation orders come from `augment_recipe` (Q0299 4).
- The Arena part's totals give the army and the research apart.

### The combat AI
- It is `sc_ai::CombatAi { player, mode }`, with no economy and no faction hook.
- It has `think(&Sim) -> Vec<PlayerCommand>` through View and Turn.
- The client's `AiPlayers` holds it beside `Ai`.
- **Hold**: one Hold order to every own unit on the map at the start. Units held in a structure fire by themselves.
- **Attack-move**: each unit's target is the enemy object nearest the AI army's centroid that the unit can hit (the gate's own test), ties broken by `ObjectId`, or the nearest of all when it can hit none; a unit keeps its target while the target lives. A unit is sent when its target changes and, at rest, when its target is more than 1 grid unit from where it was sent. (Revised after M21-AI: one target for the whole army sent ground units at an aircraft above them, and re-ordered a unit at rest beside a target it couldn't reach every tick.)

### The client
- **The setup screen is built on the map editor** (0818: the user chose to reuse the editor's terrain and placement tools on the Arena's own ground). The editor's terrain tools and placement run on an Arena document: its terrain a `MapDef`, its objects the Arena part's, never `MapDef::spawns`. The Arena keeps its own screen, panels and files, and the map editor gets no Arena mode the player can see. Whether the editor's systems need a generalising refactor before C1 (a document that is a map or an Arena setup) is decided when C1 is briefed.
  - **What the code offers** (2026-12-17): the terrain tools are plain functions on a `MapDef` (`G/editor/terrain.rs`: `dab_tiles`, `dab_corners`, `paint`, `fill_tiles`, `raise_or_set`), driven by the gestures (`G/editor/gesture.rs`) through `EditorDoc` (`G/editor/doc.rs:22-39`: a `MapDef` with undo, redo, the open edit and the saved copy; nothing Skirmish-bound in it but the locked part, empty without symmetry). Every editor system runs in the `EditorSystems` sets, gated on `in_state(AppScreen::Editor)` (`G/editor.rs:168-206`); 13 editor files name `EditorDoc`.
  - **The leaning**: the editor gains a document kind (a map, or an Arena setup), and the Arena's setup screen is the editor's systems on an Arena document: the same terrain tools, brushes, keys and undo, with the Arena's panels and placement target (the Arena part's objects) in place of the map's spawns, Skirmish checks and play test. The alternative, the Arena's own systems calling the editor's gesture code, would drift from the editor's tools. A first phase (C0) makes the kind with no change the player sees, if C1's brief finds the gestures need it.
- **Decided after the editor survey (2026-12-17): C0 is needed.** The gestures and undo reach the ground only through `EditorDoc`, and placement must share that history: `EditorDoc` holds a private `Content { map, arena: Option<ArenaStart> }` with a `DocKind`; the setup screen reuses `ClientMode::Editor`; the editor's sets run under an `editing` condition (Editor or ArenaSetup) with the map-only systems split off and map-only actions guarded; `Sim::preview` learns the Arena part. The brief (`m6-briefs/m21-c0-arena-document.md`) carries the survey's map for C0.
- A world screen, `AppScreen::ArenaSetup`, shows a paused preview sim of the setup, using the editor's `sync_preview` pattern.
- The setup lives in a resource that leaving a game keeps, so Edit returns to it unchanged.
- The fight is a `Launch` on `AppScreen::InGame`. Its scenario is the setup's; its player is the side the player plays; its AI is the combat AI in the chosen mode.
- Setups are saved as pretty JSON with a version and the map embedded, in `arena/<slug>.json` at the repository root. That folder is git-ignored, as `replays/` is.

## Phases
One build slot. Each phase has a single goal, in this order (S3 is needed only by C3).

1. **S1** (Opus, sim): the Arena part and the start it gives. Its pieces:
   - the types and the `Scenario` field;
   - the ground, and `Scenario::arena`;
   - the start objects (no Starting Layouts);
   - the techs set before any object is inserted;
   - after insertion: facing, energy, augmentation and occupants;
   - the validation problems.

   Its tests: each piece; a scenario saved and loaded; an Arena game's replay playing back; a Disciple placed at 200 energy starting at 200.
2. **S2** (Opus, sim): the three rules.
   - Full vision, re-applied where vision is rebuilt.
   - Free power, and Syndicate expansions without a Tunnel.
   - The end rule.
   - Its tests:
     - a Rocketman takes an enemy at its lock range, beyond its sight, with no other unit near (with M19-C's ranges, its normal Range reaches 7 too);
     - a lone Missile Turret and a lone Laser Turret fire;
     - each end case.
3. **AI** (Opus, `crates/ai` and the client's `ai_players.rs`): `CombatAi` and its two modes, with `AiPlayers` holding it.
   - Its tests:
     - attack-move closes in and wins against a weaker placed army;
     - hold keeps the units where they are, firing;
     - the same sim gives the same commands;
     - it never commands the other side.
4. **C1** (Opus, client): the first slice the user can play.
   - the main menu's Arena entry (second, `core/game_flow.md > Main Menu`), with the QA scripts' positions;
   - `AppScreen::ArenaSetup` on the open ground (no map picker): each side's faction, the side the player plays, the AI's mode;
   - the placement controller: place from a palette of the side's units and defensive structures (Q0299 1), select, drag, turn and delete, the sim as checker, with ghosts and refusal reasons;
   - Start, which launches the fight.
5. **C2** (Opus, client): after the fight.
   - The results: the winner, each side's survivors with HP, and the time.
   - Restart, and Edit back to the setup with everything kept, also from the game menu during a fight (Q0299 8).
   - Save and Load by name.
6. **S3** (Sonnet, sim): the prices. The price lookup and the Arena part's totals. Its tests: 6 Peacekeepers total 420; 4 Guards total 500, with Laser Weapons level 2 listed apart; a Psion's Flux; a Disciple's Recruit.
7. **C3** (Opus, client): the rest of the setup.
   - The research panel: each level line at 0 to 3 and each one-off on or off, per side, from the faction's structures' research lists.
   - The cost totals: the army in Space Crystals, Supplies, Flux and Recruits, and the research apart.
   - A caster's energy (Q0299 9), a structure's occupants, and a Cults unit's augmentations.
8. **D** (Sonnet): the architecture doc, the playtest guide's Arena section, a QA scene, and the controls doc regenerated.

## The surveys' maps (2026-12-17; line numbers drift)
Path prefixes: `S/` is `crates/sim/src/`, `A/` is `crates/ai/src/`, `G/` is `crates/game/src/`.

### For S1
- **The start**:
  - `Sim::try_new` (`S/sim.rs:153-166`) takes `Scenario::start_objects` (`S/scenario/validate/start.rs:45-142`).
  - These are the map's `Spawn`s (`S/scenario/mapdef.rs:200-211`), then each player's Starting Layout (`start.rs:92-122`; a layout's Cults units get their Hall's lineage, 152-161).
  - Then come `insert_object`/`new_object` (`S/sim.rs:420-485`) and `settle_start` (`S/sim/navigation.rs:34-49`).
  - Each player needs a slot of its own (`start.rs:52-58`).
  - `Scenario`, `GameSetup` and `SimConfig` derive serde with `deny_unknown_fields` (`S/scenario.rs:61-66`; `S/scenario/setup.rs:18-26`).
  - A replay is the scenario and the inputs (`S/replay.rs:41-62, 217-219`).
- **What blocks the map's own spawns**:
  - `OwnedOnSkirmishMap` (`S/scenario/validate.rs:198-200`);
  - symmetry, against each spawn's images (57-61);
  - complete Starting Layouts on Skirmish maps.

  The Arena's objects are a list of their own, so none of these apply to them.
- **Structures and units**:
  - Structures come out complete and in operation (`S/sim/capabilities.rs:133-147`).
  - Units are checked by `paths::misplaced` (`S/paths/misplaced.rs:21-70`).
  - A unit is created facing east (`S/object.rs:316-324`). Setting `facing` and `prev_facing` is enough (a turret's aim is relative, `S/combat/turret.rs:53-55`). See `put_on_map` (`S/sim/network.rs:168-181`) and `TestSim::face` (`S/testing.rs:256-267`).
- **Occupants**:
  - They are held in `Sim::held` as `Held { object, place: Place::Building(b), since, entered, .. }` (`S/network.rs:68-112`).
  - Entering is `room(b) > 0`, then `lower_shield_to_fire`, then `take_off_map(unit, Place::Building(b), true)` (`S/sim/network/entries.rs:286-311`).
  - `take_off_map` (`S/sim/network.rs:115-159`) is `pub(super)`. The checks are `holding::admits` (`S/holding.rs:70-81`) and `Sim::room` (`S/sim/holding.rs:86`).
  - The structures are the Bunker (GDO infantry, 4) and the Garrison (Recruit, Militant, Gunner, Disciple; 4).
  - A test puts a unit in a Bunker: `S/sim/tests/healing.rs:200-212`.
- **Research**:
  - `Player::techs: BTreeSet<Tech>` (`S/player.rs:73-74`). A line's levels are separate techs (`S/defs/research.rs:25-126`; `ResearchLine::techs` 439-508; `LineLevels::of`, `S/augmentation/levels.rs:113-123`).
  - Fill `techs` in `Sim::empty` (`S/sim.rs:175-180`) before any object is inserted, and the creation-time effects follow (`S/sim.rs:463-478`; `S/energy.rs:216-219`; `Fresh::players`).
  - `give_tech` (`S/sim/producers/research.rs:152-200`) is for completion mid-game.
  - Techs have no faction: a side's list comes from its faction's structures' `StructureDef::research.techs` (`S/defs/structures/research.rs:16-27`).
- **Energy**: `Object::energy: Option<u32>` in `energy::ONE` units (`S/object.rs:141-152`); `energy::start`, `max_of` and `units` (`S/energy.rs:50-64`).
- **Augmentation**: `Object::augmentation: Augmentation { constitution, metabolism }` (`S/object.rs:139-140`; `S/augmentation.rs:85-93`); `augmentation::set(o, aug, research)` (`S/augmentation/stats.rs:342-351`, `pub(crate)`); `is_augmentable` (68-70).
- **Debug commands** (`S/command.rs:265-338`): `Spawn`, `SetAugmentation` and `CompleteResearch` exist; nothing sets energy, facing or occupants. Reuse the functions, not the commands: `place_spawn` (`S/scenario/validate.rs:207-225`).

### For S2
- **Vision**:
  - `Vision::update` (`S/vision.rs:285-342`, phase 5f) and `settle_start`. A tile is Visible while `seers > 0` (`S/vision/player.rs:146-148`).
  - Add `Vision::see_all` beside `explore_all` (`S/vision.rs:361-365`): a permanent +1 on every tile. Re-apply it in `vision::load` (`S/vision/save.rs:114-145`) and the V1 check (`S/vision/check.rs:27-45`).
  - Hidden objects stay capped at Explored (`player.rs:254-255`).
  - Acquisition reach is already max(sight − inset, Range) (`S/orders/world/scan.rs:60-87`).
- **Power**:
  - Only GDO structures have power. It is derived in `economy::power::summary`/`summaries` (`S/economy/power.rs:67-89`; `ratio`, 39-45).
  - Its readers are turrets (`S/combat/power.rs:25-44`), the economy (`S/economy.rs:74`), the producers (`S/sim/producers/step.rs:77`) and `Sim::power` (`S/sim/resources.rs:14-16`).
  - The Syndicate Laser Turret's activity: `popup::is_active`/`active_in` (`S/popup.rs:123-132`; `S/sim/popups.rs:45, 84`; `S/combat/targeting.rs:181-182`).
- **The end**:
  - `S/economy/defeat.rs:89-161` (structure owners at tick start, `S/sim/phase.rs:108`; `defeat::step`, 399-407).
  - Defeated units turn neutral (186-206). `Outcome { tick, winners }` (47-55). The events are `PlayerDefeated` and `GameOver` (`S/events.rs:158-166`).
  - `Sim::held` is not passed to `defeat` today.
- **Prices**:
  - `Recipe` (`S/defs/structures/production.rs:129-146`). The makers' lists: `ProductionDef::recipes`, `construction::recipe` (`S/construction.rs:167-174`) and `warp_in` (`S/defs/structures.rs:48-54`).
  - Sites: `SiteDef::price` (`structures.rs:73, 290`). Expansions: `ExpansionDef::cost` (261-266). Research: `TechDef::cost`/`supplies` (`research.rs:581-585`). Augmentation: `augment_recipe` (`production.rs:53, 151-157`).
  - Recruits: `ArmyResource::CultsUnitControl.cost_of(kind).max(1)` (`S/production/queue.rs:89-95`).
  - The private model to generalise: `recipe_of` (`S/hp_restoration/repair.rs:82-89`).

### For AI
- The commands: `Command::Order { units, kind: OrderKind::AttackMove(Vec2) | OrderKind::Hold, queue }` (`S/command.rs:26-30`; `S/orders/registry.rs:280-285`).
- Idle units engage whatever their acquisition reach finds, so Hold needs an explicit order.
- `Ai` (`A/lib.rs:37-44, 92-133`). `View` (`A/view.rs:135-380`; `known`, 257-278). `Turn::give` (`A/turn.rs:63-72`). `army::attack_move`, private (`A/army.rs:295-303`). `Profile` (`A/profile.rs:9-24`).
- The client side:
  - `AiSlot { player, profile }` and `AiPlayers { Vec<Ai> }` (`G/ai_players.rs:30-55`). `think` runs before `StepSim` (82-108).
  - `Profile::ALL` also feeds Custom Game's dropdown (`G/front_end/custom_game.rs:247`), `--ai` and the replay's info (`G/front_end/launch.rs:101-103`).

### For C1 to C3
- **The main menu**:
  - `MainMenuButton` and `ALL` (`G/front_end/main_menu.rs:27-51`); `use_main_menu` (167-186); `AppScreen` and `shows_world` (`G/front_end.rs:27-50`).
  - The QA scripts `qa/menus/*.json` click at fixed pixels: with five buttons the panel re-centres to y 252, 306, 360, 414, 468.
  - "Four" appears in `main_menu.rs:3,165`, `tests/front_end.rs:1,58` and `docs/playtest/game-flow.md:13`.
- **Launch**:
  - `build_launch` (`G/front_end/custom_game.rs:294-320`); `Launch` and `start_game` (`G/front_end/launch.rs:68-138`).
  - `quit_to_menu`, `leave_game` and `end_game` (165-226; `end_game` and `show` are private).
  - `SimControl::paused` (`G/sim_driver.rs:128-148`).
  - Maps: `scan_maps` (`G/front_end/custom_game.rs:111-144`), which greys a map out on `Scenario::validate` problems the Arena may not care about. `MapChoice::row` is private.
- **The `ClientMode` trap**: `is_game()` is `self != Editor` (`G/lib.rs:137-139`), so a new mode counts as a game in about 20 checks.
- **The editor**:
  - Helpers usable as they are: `snap_spawn`, `dragged_spawn`, `clamp_to_map`, `spawn_rect` and `footprint_tiles` (`G/editor/objects.rs:37-100`); `orientation::Turn` (`G/editor/orientation.rs:14-60`); `sync_preview` and `Sim::preview` (`G/editor.rs:301-328`).
  - Bound to its document: `check_placement` and `spawn_at_point` (symmetry and Skirmish rules, `G/editor/objects/placement.rs:82-120`); `EditorDoc` (`G/editor/doc.rs:22-39`); actions (`G/editor/actions.rs`); the side panels (`G/editor/ui/layout.rs:104-168`); buttons (`G/editor/ui.rs:159-353`); text fields (`G/editor/ui/fields.rs:278-307`); dialogs (`G/editor/ui/dialog.rs`).
  - The overlay's shapes (`G/editor/overlay/shapes.rs:14-95`) and ghosts (`G/editor/overlay/markers.rs:40-80`).
- **The menus' widgets** (`G/front_end/widgets.rs`): `menu_button`, `dropdown` and `select_list`. They take clicks only while `Modal` is on, so a world screen handles its own (`G/front_end/replay_viewer.rs:245, 312`).
- **The game's end**:
  - The `Banner` (`G/hud/outcome.rs:43-90`).
  - `PlaytestMenu::GameEnd` with Restart and Quit (`G/playtest_menu.rs:49-77`; `G/playtest_menu/panel.rs:38-80`).
  - `hud::results`, shown only for a side defeated before the end (`G/hud/results.rs:45`; `game_time` 124-127). The model to follow is `ReplayResult::of` (`G/front_end/replay_viewer/result.rs:31-79`).
- **Files**: `list_maps`, `write_atomically`, `slug` and `path_for_new_map` (`G/editor/files.rs:23-116`). The folder is a resource, as `CustomGameMaps` is (`custom_game.rs:78-85`), so tests can use a temp folder.
- **Tests**:
  - Menu flows: `tests/front_end.rs:25-50` and `tests/front_end/custom_game.rs:21-74`.
  - Actions: `tests/front_end/map_editor.rs:49-77` and `tests/editor/main.rs:45-55`. Fields: `tests/editor/review.rs:59-99`.
  - Restart: `tests/playtest_menu/restart.rs`. The end menu: `tests/game_end/menu.rs`. The AI side: `tests/commands/computer.rs`.
  - Every client test is a module of `tests/game.rs`.

### For C1 (the editor survey, 2026-12-17, master `6f3fafdfd`; after C0)
- **Menu**: `MainMenuButton::Arena` second (`G/front_end/main_menu.rs:28-51`); `use_main_menu` (167-186) sets `AppScreen::ArenaSetup`. Five buttons re-centre to y 252, 306, 360, 414, 468 at 1280x720: `qa/menus/main_menu.json:2`, `custom_game.json:2` and `quit.json:2` (279 to 252), `editor.json:2` (333 to 360), `replays.json:2` (387 to 414). "four" in `main_menu.rs:3`, `T/front_end.rs:1,58`, `docs/playtest/game-flow.md:13`; the tests click through `MainMenuLayout`.
- **Screen** (`G/editor/arena/` submodules): toolbar Select, Paint, Height, Fill, Place, Undo, Redo, Start, Main Menu. Left panel: the Terrain and Height sections factored out of `layout.rs` `spawn_palette` (174-200) for both screens; share `spawn_side_panel` (104) and `spawn_status_line` (300). Right panel per side: the faction (an undoable doc edit that refuses, or clears that side's objects in the same step), the side played and the AI's mode (in a resource outside the doc, as `PlayTestSetup` is). Buttons queue new `EditorAction` variants (serde, for scripts), lit through `UiState::is_lit` (159-187). The menus' widgets are dead on a world screen (`modal_pressed`, `G/front_end/widgets.rs:264-280`): use the editor's `ui::button` (`ui.rs:348`) with `UiAction` and the `Activate` observer (`ui.rs:91,129`). C1 opens to the Arena's screen: `style_buttons` (229), `show_by_mode` (273), `rebuild_presets`, `rebuild_preset_editor`, `update_status_line`, `show_overlays`. Conflicts to settle: the map keys O/L/C/T, Ctrl+S, Ctrl+N, F5 (`G/input/bindings.rs:316-336`) behind the guard; F1's help and the status line's map wording (`texts.rs:61,110-174`); `report_placing` (`G/editor/input.rs:92-96`) reports structures only (R does nothing for a unit, F switches to Fill).
- **Placement** (new `arena/placement.rs` and `arena/check.rs`, on the Layout tool's model, `layouts.rs:250-370`, `layouts/check.rs:184-327`): `EditorTools` (`tools.rs:114`) gains `side: PlayerId` and `facing: Rotation`; `SetKind` offers kinds that are `placeable` (`S/scenario/arena.rs:145`) and of the side's faction; `Selection` (`state.rs:15`) gains `ArenaObject { side, index }`; `GestureKind` (`gesture.rs:27`) gains `MoveArenaObject`; press, drag, `delete_selected` and turn route on the kind; Turn also turns a selected object, re-checked. `check_object` validates a candidate `ArenaStart` with `Scenario::arena(..).validate()`, keeps the problems whose `arena_object()` (`S/scenario/problems.rs:130`) is this object, and refuses with "Can't place the X there: {ArenaProblem}" (its Display, 162-176). Ghosts: `ArenaPreview` and `update_arena_preview`, cached like `GhostKey` (`check.rs:271-327`); a `place_ghosts` arm (`markers.rs:61-80`); the selected object and objects with problems outlined in `draw_overlay` (245-290); `places_structure` (`tools.rs:183`) true for units on an Arena doc; `Turn::apply_facing` beside `apply` (`orientation.rs:60-98`); a hit test like `spawn_at_point` (`objects.rs:104`). Reused: `snap_spawn` 37, `dragged_spawn` 49, `clamp_to_map` 61, `spawn_rect` 68, `footprint_tiles` 83, the Ghost entities.
- **Problems and Start**: `sync_problems`' Arena branch feeds the panel and enables Start. Start as `build_launch` (`custom_game.rs:294-325`, validating at 311): `Launch { Scenario::arena(..), the side played, MenuRecordings (75) }` plus `AiPlayers::fight` for the other side; `Launch` (`launch.rs:69-80`), `start_game` (125), its info (96-114) and `leave_game` (188) assume `ai: Vec<AiSlot>`: C1 threads the combat slot through. An action sets a request flag (as `PlayTestRequest`), an exclusive system calls `start_game`. Trap: `OnExit(ArenaSetup)` runs after `start_game` has replaced the sim, so `leave_arena` skips `idle_sim` when a `Launch` exists and keeps the setup for C2's Edit.
- **Tests**: `T/arena/{entry, placement, start}.rs`: the entry and panels; place, drag, turn, delete with refusal reasons and ghost verdicts; one undo across terrain and objects; Start refused while there are problems; Start going InGame with the side played local and the other side the AI's; `T/front_end.rs` expects five buttons.
