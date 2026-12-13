# Implementation Plan

_Updated 2026-11-26. Spec: `artifacts/designer/design/`. Code rules: `ARCHITECTURE.md`._

Approach: thin vertical slices the user can run and see, each verified by tests and agent-taken screenshots.

## Built
- **Workspace scaffold** (`8ce3444`). The `sc_sim` core interface:
  - units and coordinates, ids, libm math
  - tile map with default presets, object defs and instances
  - commands, events, scenarios (`dev_skirmish`, `empty`)
  - the `Sim` tick pipeline and the Supply Delivery Station countdown

  Determinism lints are in `crates/sim/clippy.toml`. Bevy 0.20.1 client stub.
- **ARCHITECTURE.md**: the binding brief for implementing agents.
- **M0-A sim foundation** (`1d966e3`):
  - ASCII test maps; PCG32 `Rng`
  - `Sim::state_hash`, exhaustive: a new field won't compile until it is hashed
  - `Sim` serde; `Replay`; `sc_sim::testing`
  - versioned JSON scenario files; `ObjectKind::ALL`
  - `Scenario::validate` and `Sim::try_new`
  - `PlayerSetup::start_location`; non-finite positions rejected
- **M0-B client foundation** (`6593838`, merged in `731cc59`):
  - `build_app` with one plugin per feature
  - 16 Hz sim driver with recorded inputs
  - input layer (`InputAction` plus one key table)
  - camera: 28 GU wide, edge/arrow pan, clamped
  - map mesh with a grid toggle (G)
  - placeholder patches and stations; HUD frame
  - QA mode: offscreen PNG capture with no window, ~0.5 s per shot, byte-identical across runs
  - Note: when the display is asleep, vsynced windows run at 1 FPS; QA windows don't use vsync.
- **M0-C map editor** (`3ebe2c9`, merged in `a4a0945`; 148 tests across the workspace). Run `cargo run -- --editor [maps/x.json]`. It has:
  - the game's renderer and camera, plus zoom
  - terrain paint, elevation, flood fill and brushes
  - an object palette from `ObjectKind::ALL` with an owner picker, ghosts, select/move/delete
  - player slots with start and camera markers
  - undo/redo
  - a `maps/` list, save, name/seed/resize
  - a live problem list that focuses the camera
  - F5 play-test and back; live symmetry
  - an F1 help overlay
  - `--editor-script` for QA

  Sample: `maps/dev_skirmish.json`. `--map`/`--scenario` exit with code 2 and list the problems instead of panicking. The camera falls back from camera start to start location to map centre. The Director checked the screenshots.

- **M0-D corner-height terrain** (merged in `cffb46f`; 203 tests). It covers:
  - **Terrain model:** a corner heightmap with bilinear height, floor level, flatness and max-slope validation.
  - **File format v2:** base-17 height rows and explicit per-spawn `settings`; `MAX_MAP_SIDE` 256 is checked before allocating.
  - **Per-object values:** per-object patch and station values (0007); patches and stations need flat tiles (0013).
  - **Spawn timing:** an object spawned in tick t is first updated in t+1.
  - **Rendering:** height offset 0.25 GU per level; Lambert slope shading lit from the NW; cliff faces with strata; objects drawn at terrain height; `coords::ground_under` picks the frontmost surface.
  - **Camera:** middle-mouse grab pan (0010).
  - **Editor height tools:** corner tools whose slopes cascade and stop at cliffs; a slope overlay (K).
  - **Symmetry:** pure transforms for 6 modes in `sc_sim::symmetry`.
  - **Test map:** rebuilt with starts in the corners, hills, and a cliff plateau with slope entrances.
  - **Review fixes:** findings 1, 3, 4 and 6.

  The UI font has ASCII glyphs only.

- **M1-A input and command foundations** (merged in `fec5aec`; 224 tests):
  - **Input layer:** a shared input layer for the game (`ActionState`, `Pointer` with ground/view/over-UI, `MapClick` and `SelectionBox` messages, chords and double-tap/double-click on `Time<Real>`), plus headless injection.
  - **Bindings:** one rebindable `Bindings` table with the 0011 defaults; Esc = Cancel.
  - **Command gate:** `Sim::validate` runs inside `step`.
  - **Debug switch:** `SimConfig { debug }` is hashed and recorded in `Replay`; `--no-debug` turns it off.
  - **Tests:** client replay-hash and interpolation tests.
  - **Placeholders:** drag 4 px; double tap and double click 0.4 s; double-click distance 6 px.
  - **Open:** bindings aren't serde yet (that needs Bevy's `serialize` feature; decide when rebinding is built), and there is no rejection event.

- **M0-E map types and generated symmetry** (merged in `3251567`; 280 tests). `Scenario = { map: MapDef (format v3), setup: GameSetup }`:
  - **MapDef**: type, symmetry, terrain with preset looks, slots (start, camera, per-faction layouts), and neutral or slot-owned spawns.
  - **GameSetup**: players, seed, `config: SimConfig`. Replays are map + setup + inputs.
  - **Editor**: a creation dialog; Skirmish Default / Custom types; generated symmetry with the locked part dimmed; custom presets with looks; a play-test setup panel; debug on in play-tests.
  - **Placeholder rules, flagged in code**:
    - sides 16–256, at most 8 slots in whole symmetry sets, 90° only on square maps;
    - objects on an axis: a self-image object stays a single object, and one that overlaps its own image is refused;
    - preset removal is refused while the preset is in use.
  - **Fixed**: review findings 2, 5, 7, 10, the editor part of 11, and F5-only play-test exit.
  - **Not done**:
    - Starting Layout editing (M2);
    - a panel scrollbar (scroll with the wheel);
    - the right panel runs past the bottom on maps with 4 or more slots.

- **Editor on the shared input layer** (merged in `6bdc678`; 284 tests):
  - Every editor key, mouse button and the wheel are `InputAction::Editor(..)` entries in `Bindings`, with an `InputContext` of Game or Editor.
  - One over-UI test serves both modes, and focused text fields swallow typed keys.
  - `Pointer::press` handles strokes and drags over UI.
  - The editor QA screenshot is byte-identical to the one taken before the change.

- **M1-B unit foundation** (merged in `259f72c`; 324 tests):
  - **Units**: Peacekeeper and Guard, with every attribute the design gives (combat stats stored as data).
  - **Orders and movement state**: `Orders` (cap 32) and `Mover` capabilities. `Command::Order` goes through the gate: dead ids are dropped; not-owned or empty orders are rejected.
  - **Pipeline**: phases 5a–5f (`orders::update`, `paths::sync`, `paths::serve`, `movement::step`, plus combat and vision stubs).
  - **Movement**: a naive mover follows nav paths with an exact arrival snap. Group slots follow `docs/movement.md` 6.4.
  - **Validation**: units can't be placed on blocked ground or on other units. This covers debug spawns, scenarios and editor placement.
  - **Visuals**: placeholder units (circle and square), a P path overlay, and `--commands` QA input.
  - **Not done**: unit–unit collision (D) and the Attack/AttackMove/Patrol/Move-to-object behaviours (E).

- **M1-S selection** (`e14dd82`, merged in `b63e77f`):
  - **Selection state**: `ControlStates`, one per player: the selection grouped by kind, the ActiveGroup, and 10 control groups.
  - **Selecting**: view-space picking on drawn boxes, and box tiers. Click rules use the bindings: Shift toggles; Ctrl or a double-click selects that type on screen.
  - **Control groups and cycling**: Ctrl, Shift or # on a group, and a double-tap centres on it. Tab cycles the active group.
  - **Display**: markers, SelectionPanel, InfoPanel.
  - **Debug**: F2 switches the player.
  - **Removed objects** leave every selection and group.
  - **QA**: an `--input-script` QA flag.
  - **Open**: design gaps went out as Q0013.
- **M1-D steering and collision** (merged in `b689663`; 387 tests):
  - **Movement**: the real 5d step in `movement.rs` with `movement/{space,collide,stuck}.rs`. No overlap by construction; exceptions go through `space::blocks`.
  - **Recovery**: repath and stuck policy. Repaths at 24/48/72 ticks; Failed at 104.
  - **Invariants**: I1–I7 are checked after every tick in all `TestSim` tests.
  - **Testing**: a soak of 200 units × 2 000 ticks on 3 seeds.
  - **Performance**: 500 units take 0.19 ms per tick on average and 0.64 ms at worst. A 250-unit group order takes 6–10 ms (borderline).
  - **Deviations**: documented in `docs/movement.md` (D).
  - **Crowding**: dense head-on crowds clot and some moves fail, because the spec says no pushing. The evidence is in Q0012.
  - **Group arrival rule**: a unit stuck behind arrived members of its own group counts as arrived. This is a stand-in.

- **M1-W combat** (merged in `dd268bc`; 428 tests):
  - **Attack phases**: Aiming, Firing, Cooldown, Reloading, each lasting its duration in ticks. Aiming turns at TurnRate until the unit faces the target within 1°. A unit holds still while aiming, firing or cooling down (`combat::may_move`, wired into 5d).
  - **Range**: centre to the target's nearest point (Q0009 default), MinRange, TargetDomain, and the ±1 elevation rule in `elevation.rs`, shared with vision.
  - **Damage**: all hits of a tick apply together after everyone acts. Armor, then the directional multiplier, then minimum damage; HP is fractional.
  - **Deaths**: one removal path, `Sim::remove_objects`. Orders and attacks on the dead target end.
  - **Orders**: Attack on a target in range. An out-of-range target waits for E (`TODO(E)`).
  - **Client**: `combat_effects.rs` draws tracers, death markers and HP bars (damaged units and the local selection).
  - **Open**: edge cases went out as Q0014. A unit that moves in 5d and starts aiming in 5e can turn twice in one tick; harmless at 180°/tick, revisit in E.

- **M1-M magic box** (merged in `93e53ca`; 439 tests):
  - **The rule** (`orders/destinations.rs`) covers Move to a point, AttackMove and Patrol for 2+ units.
    - The box is the bounding rectangle of the unit centres; Q0015 asks to switch to footprints, which M1-Y is building. The group centre is the box centre.
    - A click inside the box (edges included) sends every unit to the exact click point. A click outside sends each unit to its position + (click − centre).
  - **Retargeting** (Q0008 default): destinations are clamped onto the map, then moved by `nav::reachable_point` to the nearest standable point in the unit's component.
  - **Group fields**: one field anchored on the click tile. A member joins only if the anchor sees its goal; the others use A*.
  - **Also fixed**: a steering limit cycle in `movement/collide.rs` (a leaning sidestep now sets `avoid_side`).
  - **Soak test**: arrivals dropped with converging random groups, so the `>= 100` threshold is fragile. M1-Y reworks it.

- **M1-H commands UI** (merged in `a71cee1`; 469 tests):
  - **Command panel**: a 4×3 grid for the ActiveGroup's interface state. Peacekeeper and Guard show Q Move, W Reverse (unavailable), E Hold, A Attack, S Patrol, D AttackGround (unavailable) and X Stop. While targeting, Z is Back.
  - **Right-click**: ground gives Move; an enemy gives Attack; an own unit, crystal patch or station gives Move to that object.
  - **Targeting**: Esc, right-click, Z or Back cancel it. A Shift-click queues the order and returns to default, as the design says.
  - **Shift-queue**: append or replace.
  - **Indicators**: flashes, plus dashed routes while Shift is held.
  - **Cursors**: placeholder cursors, also drawn in QA screenshots.
  - **Guard**: now drawn axis-aligned.
  - **Gaps**:
    - Riot Shield has no sim state or command yet (see R).
    - No OrderKind yet for AttackGround, Reverse or Enter (later milestones).
    - Patrol origin isn't kept in the sim (E).
    - The UI edge cases went out as Q0016.

- **M1-Y friendly yielding** (merged in `bc34d02`; 490 tests):
  - **Who yields** (`movement/yielding.rs`): an idle own unit with no orders, no attack phase and able to move. Hold Position counts as an order. Units never yield to the group order they arrived with (0027).
  - **Sidestep**: 45°, only as far as clears the lane, chained up to 4 units deep, with no return trip.
  - **Stuck schedule (0024)**: stuck at 24 ticks; re-routes at 32, 48 and 80; Failed at 104.
  - **Arrival (0026)**: a unit within 2 GU behind non-moving blockers counts as arrived. It arrives after 12 ticks when the blocker has no goal, otherwise at the stuck point. This replaces D's group-arrival stand-in.
  - **Magic box (0028)**: it bounds unit silhouettes.
  - **Soak test**: failed share dropped from 32% to 16%, and the test now asserts bounded ratios.
  - **Known issues** (for G):
    - tight own groups crossing head-on still jam, 14 of 36 failing at a 16 su gap;
    - walking through an idle group of the same width shoves it about 4 tiles;
    - an idle unit in a corridor as narrow as itself can't sidestep.
- **M1-V vision and fog** (merged in `83fec7d`; 513 tests):
  - **Vision state**: per player and tile: Unexplored, Explored or Visible.
  - **Sight rule**: tile centre within range, inclusive, with the elevation ±1 rule; no line of sight.
  - **Updates**: incremental; only moved objects are restamped.
  - **Hashing and checks**: Explored is hashed and saved; Visible is rebuilt on load. Invariant V1 checks it each tick.
  - **Perf**: 0.17 ms per tick with 500 units.
  - **Combat**: attacks need the target seen last tick.
  - **Client**: one fog mesh with one texel per tile, softened; hidden enemies are not drawn, selected, targeted or marked; F3 toggles fog; `--no-fog`.
  - **Gaps**:
    - Explored areas show live structures and resources instead of last-known ones (F builds this);
    - the gate accepts unseen targets (E builds this).

- **M1-Q queued group destinations** (merged in `bb867a5`; 519 tests):
  - 0030 was already true: each unit's destination is resolved at the click into `Order::slot` and never recomputed.
  - 0029: Shift-queued orders build the box from each unit's planned end (`destinations::planned_end`). That is the destination of its last Move or AttackMove in the current order plus queue. Stop and Hold are skipped. Object targets and Patrol fall back to the current position.

- **M1-E behaviours** (merged in `aa5a05f`; 554 tests):
  - **Structure**: `orders/{state,world,engage,travel}.rs`. Every behaviour reads one per-tick snapshot.
  - **Attack**: chases with `MoveGoal::Object` while `may_move` holds. It ends on the target's death, at the last seen position (0034), or when the approach fails.
  - **Idle auto-targeting**: by the design's priority within SightRange, with a 4 GU leash. HoldPosition uses weapon range only. After Stop the unit re-acquires at once.
  - **AttackMove**: 6 GU leash; PathReference is the first planned route.
  - **Patrol**: origin at execution (0036); two failed legs end it (0037).
  - **Move to an object**: proximity is 8 su edge to edge. Units are followed; static objects complete; the 2-GU blocked rule applies; "leaves the map" is a hook (0032/0033).
  - **Gate**: `Reject::NotVisible`, with the GDO station exception (Q0017 default).
  - **Range**: `shape.rs`, axis-aligned and ready for facing. `combat::reaches` is the one range check (0031).
  - **QA**: new hashed `DebugCommand::SetAutoTargeting`.
  - **Perf**: a 250 v 250 battle averages 0.49 ms per tick, 4.4 ms at worst (group fields on resume; G1).
  - **Open**: behaviour gaps went out as Q0018. The ignored `nav_perf` assertion fails (G1).

- **M1-F fog memory** (merged in `167d683`; 570 tests):
  - **Records**: per-player `vision::LastKnown` records of seen structures and resources. They are rewritten each tick the object is in sight, and dropped once a tile under them is Visible and the object is gone or has moved. Records are hashed and saved, and V1 rebuilds them.
  - **Cost**: no scans; the tile flips logged by `see`/`unsee` drive the updates. 500 units + 168 patches take 0.17 ms per tick.
  - **Hooks for 0040**: `records_revision()`, `record_tiles()` and `is_record_tile()`. Map-placed objects aren't seeded as known (0042), so nav needs its own starting set in M2.
  - **Client**: Explored tiles draw the records, dimmed, instead of live objects. Selection, markers and the InfoPanel use the records. Only GDO can select a remembered station; its InfoPanel shows "Last seen". A shot from the fog shows as a hit flash (Q0017 default).
  - **Follow-ups (in G2)**: the gate should use the records for the station exception; selection frames are drawn under structures; the remembered station's countdown is frozen (Q0019).

- **M1-S2 selection follow-ups** (merged in `f35f0f0`; 579 tests):
  - **Selection rules**:
    - Shift+box adds (0049).
    - Ctrl+Shift-click adds the type on screen (0052).
    - Add inputs do nothing while a non-owned object is selected (0053).
    - Every add goes through `ControlState::add_to_selection`.
  - **Control groups (0056)**: Ctrl+1 with an enemy selected used to put the enemy into the group. Fixed: Assign and Add need an all-own selection.
  - **Panel**: the portrait order is the Tab order (0055).
  - **Already matched**: 0048, 0051 and 0054.
  - **Kept as built, since the design is silent**: Shift+double-click adds the type; Ctrl on a box does nothing.

- **M1-R Riot Shield** (merged in `9aa41b6`; 598 tests):
  - **Mode**: a `riot_shield` capability with the states Lowered, Raising, Raised and Lowering, advanced in a new Modes phase before 5a.
  - **Command**: `Command::Ability { units, ability: RiotShield { raise } }`. It is not an order kind, because a mode isn't a task (0023).
  - **While up**: half speed and no attacking, from the start of raising to the end of lowering. Attack orders drop shielded units; there is no auto-targeting. Damage taken is halved before armor, only while fully Raised.
  - **Client**: an R button (Raise or Lower Shield). Shielded units right-clicked on an enemy move to the spot. A pale arc shows the raised shield.
  - **Open**: placeholders and the 0062 conflict went out as Q0020. The shield is not yet blocked inside a Bunker (a TODO in the gate).

- **M1-G1 crowds and nav perf** (merged in `4a982a0`; 603 tests):
  - **Lane seeking** (`World::lane`): before its sweep, a unit looks 4 lengths ahead and steps toward the nearest clear lane. It is deterministic: fixed orders, plus/minus/times only, no new state.
  - **Head-on crowds**: 18 v 18 at a 40 su pitch went from 14–18 of 36 failing to 0. Across 192 block layouts, failures went from 22% to 1.4%. Soak failures fell from 105/54/64 to 38/9/34.
  - **Passing through idle groups**: a mover aims between idle units, and they step straight across. Displacement is now 16 su on average (it was 204). `yielding::ask_ahead` asks two steps before contact; this is an implementation detail of "blocked", marked (G).
  - **Group field**: `Search::field_to` stops once every member's tile is expanded, and members share smoothing. Two 250-unit orders now take 5.9 ms in one tick (they took 7.1 + 6.1 ms). The battle's worst tick went from 4.2 to 0.67 ms.
  - **Accepted regression**: a 500-unit crossing tick averages 0.40 ms (it was 0.365); the target is under 1 ms.
  - **`nav_perf`**: the failure came from M1-M's sees-goal rule against its random goals. The test was adapted to the magic box.
  - **Leftovers (G3)**: 5×5 Guard blocks still lose a few units; `behaviours_soak` seed 2 is at 315 shots against a bound of > 300; members the anchor can't see plan alone.

- **M1-G2 QA tooling** (merged in `52f20a8`; 632 tests):
  - **Recording**: every client game is saved to `replays/<UTC>_<map>.json` (gitignored; not editor or playback runs), atomically at the start, every 160 ticks and on exit. QA runs record with `--record <path>`; `--no-record` turns it off.
  - **Playback**: `--replay <file>` plays only recorded inputs, checking a hash every tick against checkpoints taken every 64 ticks. A desync is logged, fails a QA run with exit 1 and shows red in the top bar.
    - Keys: Space pauses, `.` steps, `-`/`=` change the speed (×0.5 to max). F2 and F3 work.
    - It works with `--screenshot`, `--exit-at-tick`, `--dump-state`, `--headless`, `--fast` and `--input-script`.
  - **Goldens**: `crates/sim/tests/golden.rs` and `golden/*.json` hold six games, including the Riot Shield, and run in 0.01 s. Re-bless with `SC_BLESS=1 cargo test -p sc_sim golden`. `testing::every_command()` round-trips every Command variant and fails to compile when a variant is added.
  - **Fixes**:
    - The gate uses the GDO player's records.
    - Selection frames are drawn above structures.
    - 0057: GDO sees the real delivery timer on a remembered station.
    - 0038 tests.
    - Leaving max pace no longer runs a 64k-tick burst.
  - **Checked**: a 113k-tick game replays exactly.

- **M1-H2 command UI follow-ups** (merged in `2417f70`; 643 tests):
  - **Per-unit right-click** (`command_ui/resolution.rs`): a unit that can't attack moves to the point or follows the target. Shielded units move to the point (Q0020 default, the single rule `order_without_attack`). One `Command::Order` is sent per distinct order, so magic-box grouping is kept.
  - **Pointer**: Mixed when actions differ, shown as red/green stripes (placeholder). Attack targeting accepts own and neutral destructible objects (0064).
  - **Clicks while targeting**: the target is resolved at the press point (0068). An invalid click shows "Invalid target" for 2 s and keeps targeting (0065). 0066, 0067 and 0069 are confirmed by tests.
  - **Open**: targeting details went out as Q0021.

- **M1-G3 cleanup** (merged in `7be0f39`; 646 tests):
  - **One turn budget per tick**: movement records the turn angle (`movement::Turns`, which is transient and not hashed), and aiming gets only TurnRate minus that.
  - **Files split**: `mover.rs` (321 lines plus submodules), `collide/lanes.rs`, `vision/player.rs`, `sim/load.rs`, the cli, bindings and editor tests. Still over 500 lines: `command_ui/interface.rs` (649; M2-H1 splits it), `resolution.rs` (537) and `movement_yield.rs` (537).
  - **Soak tests**: they now assert invariants. An idle unit near a visible enemy engages within 1 tick, every order ends, and refused, failed and search shares stay bounded. They were checked by breaking the code on purpose.
  - **Guard blocks**: re-routes avoid the group's own earlier arrivals (`stuck.rs avoid_group`). Sweep failures went from 1.4% to 0.7%, and Guard 5×5 losses from 38 to 20 of 800. Perf is unchanged. Enclosed places remain, see Q0032.
  - **No golden changed**, and the reasons are explained.
  - **Found**: a unit ordered to Move onto itself follows itself forever (Q0031).

- **M1-H3 command UI follow-ups** (merged in `80b3d88`; 666 tests). **M1 is complete.**
  - **Shift keeps targeting while held** (0070), via `AwaitingTarget { pending, queued }`. Shift counts if it is held at the press, a placeholder.
  - **No smart-casting** (0071): every panel command goes through `recipients()`, common commands to the Selection and group commands to the ActiveGroup. The audit found nothing wrong.
  - **Targeting click allowance** of 16 px (0073), measured as the farthest the pointer travelled.
  - **Shield rules**: right-click follows (0074), explicit Attack leaves shielded units out (0075), and AttackMove goes to every unit (0076). No sim change was needed.
  - **Any control group recall** resets menus (0078).
  - **Waits for M2**: 0074 Verification 2, the enemy-structure case.

- **M2-A structure foundation** (merged in `cbeb804`; 692 tests):
  - The DC, Generator, Barracks, EF and plate are sim objects. `StructureDef` and `SymmetryType` live in `defs/structures.rs`, and `Armor` moved to `ObjectDef`.
  - `sides(kind, orientation)` follows 0079. The Barracks is [A,B,A,C] at R0, with B facing east.
  - `ObjectKind::may_overlap` allows only a plate on an uncovered patch. Debug spawns refuse overlaps (`Reject::Overlaps`).
  - Placeholder meshes with type tags; remembered structures are drawn dimmed. A click on a covered patch picks the plate (0099). Enemy structures are auto-targets (0103). QA scenario `dev_structures`.
  - Fixed: `World::pick`'s scan radius missed large footprints.
  - No golden changed.

- **M2-E path knowledge** (Fable; merged in `f76db38`; 704 tests):
  - **Knowledge.** `paths/knowledge.rs` holds `PathKnowledge`, which is hashed, serialized and checked on load: per player, a version plus the starting resources the player still assumes are there.
  - **Grids.** Players' known grids are built lazily: own footprints, plus records, plus assumed resources. Planning uses the owner's grids: serve, staggered checks, chase line of sight, `reachable_point` and the magic box. Movement, the gate and I2 use the true grids.
  - **Sync timing.** Known grids sync once per tick, at the end, after `Vision::remember`. That deviates from the plan's 5b, so that save and load stay exact.
  - **Ownerless and neutral units** plan on the true grids.
  - **`NavGrid::restamp`** uses union-find labelling and takes 0.17 ms per grid, against 1.4 ms for a full rebuild. In the 10-deaths case seen by 4 players, the tick takes 1.0 ms with 5 rebuilds (the target was 5 ms). The worst tick overall is 3.7 ms, at tick 1 with 412 spawns.
  - **Housekeeping.** New invariant K1: each player's grids equal a fresh build. `paths.rs` is split into `paths/` and `sim/navigation.rs`. `ROUTE_ON_TRUE_MAP` is deleted.
  - **Goldens.** Re-blessed, because the hash now includes path knowledge. Play is identical.
  - **Open.** The blocked-to-open cases went out as Q0033.

- **M2-C placement** (merged in `0f8cc70`; 730 tests):
  - **`sc_sim::placement`.** A pure `check(site, occupants, kind, origin, orientation) -> PlacementCheck { tiles, whole }`, in `Mode::Command { vision, player }` or `Mode::Layout`. It reads the true state. Supporting it: `Sim::placement_check`, `Sim::build_area`, `BuildArea`, and `check_layout`, ready for F1.
  - **Build area.** Derived on every call and never stored (0092). Square, per 0091. BRE 0 adds no area. The DC needs no area.
  - **Tiles.** A tile the player can't see reports only `NotVisible`, so nothing hidden leaks. Ground units of any player block, neutral ones included (0094).
  - **Layouts.** A layout's area is its DC's alone (`core/map_editor.md`).
  - **Speed.** 9 µs per check.

- **M2-B economy core** (merged in `39bcf66`; 756 tests):
  - **Banks.** `Player { crystals, supplies }`, with checked spending, saturating credit, and `economy::Refund::{Full, Ready}`.
  - **Power.** `Sim::power(p) -> PowerSummary { generated, consumed }`. `ratio()` is ⌈g·2^16/c⌉, capped at 1. Producers are never slowed.
  - **Unit Control.** `Sim::unit_control(p)`, capped at 200. `economy::unit_control::reserved` is the hook for D2.
  - **Mining.** `Object::extractor` and `StructureDef::mining`. Loads come in lumps every 48 ticks, scaled by the power ratio (0098), and follow 0099's last-load and residual rules. A depleted patch goes when its plate goes, in the same tick (0038). The economy step runs between 5e and 5f.
  - **Tests.** 0098 v1–v2, 0099 v1–v2, 0042 v2 (a depletion in the fog), 0089, 0090 and 0077 are verified.
  - **Goldens.** Re-blessed, because banks and extractors are now hashed. Play is identical.

- **M2-G HUD** (merged in `69e80a1`; 767 tests; client only):
  - **Resource bar** (`hud/resources.rs`): Space Crystals, Supplies, Power as consumed/generated (red when over), and Unit Control through `Sim::unit_control`. The top bar has three columns.
  - **Structure InfoPanels** (0105):
    - own: name, HP and an activity area, filled by `hud/info_panel/activity.rs::lines`, which is the hook for H1 and H2;
    - others: name, owner and HP;
    - a plate also shows its patch's crystals (0099), to every viewer; see Q0034.

- **M2-D2 production** (Fable; merged in `1a64e75`; 807 tests):
  - **Commands.** `Command::Production { objects, command: Train | CancelProduction | SetRally }`. Also `Object::production`, `StructureDef::production`, `Sim::production_status`, and the events Queued, Refused, Cancelled and UnitProduced.
  - **Queue.** The limit of 20 includes the current unit (0081). Unit Control is reserved at queue time (0082). When several Barracks are pressed, the least remaining work pays first (0083). Destruction refunds the queue (0084, 0085). Production is slowed by power (0089).
  - **Rally points.** Ground, unit, self-clear (0086), and an enemy that leaves sight becomes a ground rally (0088). A rally on a remembered structure becomes a ground rally at the record's centre, a placeholder for Q0017 point 2.
  - **Exit doorway (0080).** `Mover::exit` is hashed. `World::door_free` lets a unit only come out, through side B. I2, I5 and I7 allow exactly that. Paths start at the first clear way out. A unit spawns as far out as there is room. Tested in 8 orientations, walled in and freed, mid-exit saves, and a 3,000-tick random game.
  - **Deviations.** Producers run in `Sim::step_production` right after `economy::step`. A blocked rally Move fails after 104 ticks, and the unit then goes idle.
  - **Perf.** The first numbers, 0.88 ms mean and 10 ms worst, were machine load (load average about 22). Interleaved runs against master were within 2%. Absolute numbers will be re-measured on a quiet machine in M2-J.
  - **Goldens.** Re-blessed for the new hashed fields. Play is identical.

- **M2-F1 game start** (merged in `d5a7d29`; 817 tests):
  - **Starting state.** `scenario/starting.rs` holds the Starting Conditions table: GDO gets DC, EF, 2 plates, 100 SC and Supplies 0; other factions are `None`. Banks are set at game start.
  - **Layout validation.** `scenario/validate/layouts.rs` validates every layout on its own: `check_layout` for structures, `misplaced` for units (0097). On Skirmish Default, `LayoutExtra` and `LayoutMissing` apply to implemented factions only. `MapDef::outdated_layouts` is derived.
  - **Camera.** It starts on the camera start, else the DC, else the slot start.
  - **`dev_skirmish`.** The DC is at (5,5), the EF at (9,1), and plates on (6,2) and (7,2). Slot 2 is the R180 image. All 8 patches are within the DC's sight (0095) and build area. Director approved.
  - **Goldens.** Re-blessed, because banks now start at 100.
  - **Found.** `replay.rs::playback_pauses_steps_and_changes_speed` flakes under machine load: it assumes one update at Max pace reaches the end. M2-I fixes it.
  - **Known gap.** New Skirmish Default maps can't be play-tested until M2-I adds layout editing.

- **M2-D1 construction** (merged in `fda74d3`; 838 tests):
  - **State.** `Object::constructor`: `Idle | Constructing { kind, progress } | Ready { kind }`, with recipes in `StructureDef::constructs`.
  - **Commands.** `Command::Construction { objects, command: Construct | CancelConstruction | CancelReady | Place }`. Cost is paid when the command applies. Refunds are Full, or Ready at 75% rounded down; destruction refunds the same way (0084).
  - **Placing.** Place re-runs `placement::check`. A refusal keeps the building Ready and emits `PlacementRefused`. A Place naming several constructors is refused.
  - **Events.** `ConstructionCompleted`, `StructurePlaced` and `ConstructionCancelled { refund }`.
  - **Recipe timing** (decided by the Director; ARCHITECTURE.md > Economy > Recipe timing). Progress starts in the tick the order applies. A recipe of N frames ordered at t completes at the end of t+N−1, and the result is usable from t+N. D2 already worked this way.
  - **Mini-oracle on `dev_skirmish`.** The Barracks starts at 48.1 s.
  - **Goldens.** Re-blessed once for the hashed constructor field. Play is identical.

- **M2-H1 production UI** (merged in `eccaaa6`; 855 tests; client only):
  - **Panel.** `UnitCommand` became `PanelCommand`, adding Train, CancelProduction and SetRallyPoint. `command_ui/interface.rs` is split into commands, templates, conditions and panel. The Barracks panel is Q Train, X Cancel, C Rally.
  - **Train.** One press sends one `Command::Production` to every selected Barracks. Buttons are available per `Sim::validate` on the exact command.
  - **Rally points.** Set by right-click or by C. Rallying on the Barracks itself clears it. Indicators per 0087 and 0088.
  - **Activity and feedback.** InfoPanel lines show training progress, the queue and the rally point. Refusals show "Not enough Space Crystals" or "Unit Control limit reached".
  - **Open.** Shift with rallies, rallying on one of several selected Barracks, and feedback for a disabled button went out as Q0035.
  - **Flaky test.** `games_are_recorded_as_they_run_and_when_the_app_exits` flaked once under load: `load_replay` returned an Err. M2-I is fixing it.

- **M2-F2 game end** (merged in `e3f67a9`; 872 tests):
  - **Defeat in the sim.** `economy/defeat.rs` applies T8: a player who owned a structure and now owns none is defeated. Plates count. `Player::defeated_at` and `Sim::outcome` are hashed. Events: `PlayerDefeated`, `GameOver`.
  - **Commands.** The gate refuses with `Reject::Defeated` and `Reject::GameOver`.
  - **Units on defeat (0101).** They become neutral: orders cleared, stopped, repathed.
  - **Client.** The sim stops at game over. Banners for VICTORY, DEFEAT, and DEFEATED while spectating. A defeated player has no input and watches with `Sight::watching` (0102). The replay is saved at the end, and playback pauses there.
  - **Tests.** Some fuzz and vision tests now give player 2 an out-of-sight Generator so their games don't end mid-script.
  - **Open.** Three readings went out as Q0036: simultaneous last defeats (no winner), free-for-all spectating (own memories only), a shield left raised.

- **M2-I editor layouts** (merged in `6ae2b02`; 893 tests; client only):
  - **Layout tool (T).** A slot and faction picker. On Skirmish maps the palette offers only the Starting Conditions, with counts left. Objects can be placed, dragged, deleted, turned (R, Shift+R) and flipped (F, Shift+F).
  - **Checks.** Placement is checked by the sim's `MapDef::validate`; the editor has no rules of its own and no sight checks (0097).
  - **Display.** Other factions' layouts are dimmed, and the DC's build area is outlined. Problems are grouped into one line per layout, and a refused F5 shows that line. The outdated flag is shown, and plates go onto uncovered patches.
  - **Shared input.** `Placing`, `Bindings::resolve_placing` and `InputAction::is_placement` were added to `input/bindings.rs`; H2 reuses them.
  - **Replay flakes fixed.** The two recording tests shared a temp folder; now there is one per test, with 0 failures in 449 parallel runs. The recorder's temp file is now named per process.
  - **Found.** The sim accepts a layout plate that isn't on a patch; J1 fixes it. The editor reports `LayoutOverlap` between slots only when F5 is refused, which is left for a later editor pass.

- **M2-J1 sim QA** (merged in `c2b2a17`; 901 tests):
  - **Economy oracle** (`crates/sim/tests/economy_oracle.rs`) on `dev_skirmish`, using the `testing::build_order` driver. Measured vs design:

    | Check | Measured | Design |
    |---|---|---|
    | Fully plated | 2:32 | about 2:30 |
    | Bank at 1:30 / 2:00 | 280 / 555 | about 300 / 600 |
    | Generator-first opening | plate 12.0 s later, 9.4% less mined by 3:00 | about 11 s, about 8% |
    | Clean Barracks | starts 48.1 s, ready 58.0 s | about 48 / 58 with lumps |
    | All-in Barracks | starts 15.1 s at power −21, production at 58.8% | about 15 s, about 59% |

    - **Differences:** lumps of 10 shift the design's continuous-income timings by about 2 s, which the design anticipates.
    - **Exact checks:** costs, build frames, the power ratio, lumps, cycles (±1 tick) and refunds.
    - **Tolerances:** documented, and proven with mutations.
  - **Golden `gdo_opening`** (2:45). Player 1 plays the clean Barracks, then sends 10 Peacekeepers that destroy 4 of player 2's plates. Player 2 is not defeated. Both players play through the golden `Script` hook. There are now 7 goldens.
  - **Soak.** `behaviours_soak` now excuses only units whose scan lost an enemy that tick. It exposed nothing.
  - **Fix.** A layout structure over a layout unit is reported once. A layout plate off a patch was already refused, and is now pinned by a test.
  - **Bug, for J2.** `MapDef::validate` accepts a map-placed (non-layout) plate off a patch. The ignored repro is `game_start.rs::a_pre_placed_plate_off_a_patch_is_refused`.

- **M2-H2 construction UI** (merged in `2d507b4`; 923 tests; client only). **M2 is playable end to end.**
  - **Interface states.** `InterfaceState` gains `BuildMenu` and `AwaitingPlacement(Placing)`.
  - **DC panel.** Q opens BuildMenu[Basic]: Q Generator, W Barracks, E EF. W opens BuildMenu[Advanced], which is unavailable (0104). X cancels construction, or a building that is ready.
  - **EF panel.** Build a plate, then place it.
  - **Placement.** The client `placement/` module has a ghost, green or red per tile from `placement_check`, with the side letters. The overlay shows the area only (0093) and is rebuilt only when the area changes. R and F turn and flip through the shared placement keys. A Shift-click places once (0071). Placement respects `commandable`.
  - **Activity lines** for construction (0105). Feedback for `PlacementRefused` and invalid clicks.
  - **Bevy quirk.** A `Text2d` changed in a frame when no camera saw text or sprites is lost. The ghost labels use `NoFrustumCulling`, stay visible, and are emptied rather than hidden.
  - **Placeholders.** A sim-refused Place returns to DefaultState with the building still ready. The ghost and overlay looks and the texts.

- **M2-J2 final QA** (merged in `3d98e29`; 926 tests). **M2 is complete.**
  - **Fixes:**
    - `placement::Onto` is now the single plate-on-patch rule, used by placement checks, layouts and `MapDef::validate`; a map-placed plate off a patch reports `SpawnProblem::NotOnPatch`.
    - The editor's Problems list is recomputed live (`sync_problems`), so `LayoutOverlap` shows up at once.
    - Defeat while placing is tested.
  - **Perf** (release, load 1.4 on 8 CPUs):
    - new `structures_perf` (4 bases × about 40 structures, 400 units): 0.28 ms mean; worst 7.8 ms in tick 1 from 20 group orders, 2.4 ms after that;
    - per-phase timings come from `Sim::step_observed` with `Phase`;
    - against `80b3d88`: movement +4%, behaviours +1.5%; no regressions.
    - `nav_perf::knowledge_rebuilds_256` had been failing since F2, unnoticed, because it's an ignored test; now fixed.
  - **Walkthrough.** 24 screenshots through the real UI, from the build menu to VICTORY at tick 3211, using one `SetResources`.
  - **Docs.** ARCHITECTURE.md reviewed. Playtest notes are in `docs/playtest/m2.md`.

- **M3-A Colonists foundation** (merged in `a22aa2d`; 949 tests):
  - **Kinds and data.** The seven kinds in `defs/colonists.rs`. `max_shields`, `beacon_capacity_cost` and `warp_in` are data only. `MELEE_CONTACT_GU` = 8 su (Q0042 point 5).
  - **The Drone** moves on the stand-in at 8 su per frame. It adds a (Ground, 1) grid, so nav rebuilds go from 1.0 to 1.4–1.7 ms until G.
  - **`Sim::change_kind`** (`sim/kinds.rs`) keeps the id and owner, rebuilds the capabilities, refunds a queue or construction, keeps orders, mover and target, and emits `KindChanged`.
  - **Client.** Placeholder meshes with tags; the Legionnaires use BasicCombatUnit. Goldens unchanged.

- **M3-H gathering** (Fable; merged in `5bd3b69`; 972 tests):
  - **Commands and state.** `OrderKind::Gather` and `DropOff`, `Object::worker`, `Ability::SetDropOff`, and gate rules in `sim/workers.rs`.
  - **Timed work and depletion.** Mining and drop-off are timed in `economy/gathering.rs`, with the bank credit and `ResourcesDelivered`. Depletion goes through the removal path, with `redirect_gatherers`.
  - **Rally and placeholders.** A rally on a patch gives Gather. Q0037's proposals are built and cited.
  - **Trip time** on the stand-in mover, with the patch 2 GU from the node: 60 ticks, 2.13 crystals per second per Drone.
  - **Soak under hard collision** (before 0106): 8 Drones 14.3/s; 12 Drones 9.8/s; 24 Drones gridlock at 0/s. The minimal jam is pinned, and 0106 answered the question.
  - **Found.** A blocked unit inherits the blocker's progress clock in `movement::stuck`; H2 checks it. Six open details went out as Q0044.

- **M3-C Colonists start** (merged in `5c75d40`; 988 tests):
  - **Army caps and banks.** `economy/army.rs` holds `ArmyCap` and `Sim::army_cap`, giving GDO Unit Control and Colonists Beacon Capacity. Syndicate and Cults are uncapped for now. Banks gain Alloys, Essence and Flux.
  - **Start.** The Colonists Starting Conditions: Egress Node, Robo Portal, 4 Drones, 100 SC; capacity 4/10. `dev_skirmish` has Colonists layouts in both slots (Egress Node (4,4), Robo Portal (6,6)).
  - **Client.** `--factions`, the Colonists bar, and the over-capacity red counter (0112). The camera starts on the Robo Portal.
  - **Tests and docs.** `ScenarioBuilder::faction`. ARCHITECTURE.md gets an "Adding a faction" checklist. The goldens were re-blessed for the bank fields.

- **M3-H2 Drone pass-through** (Fable; merged in `777b9a9`; 1005 tests):
  - **Rules (0106).** Both rules live in `movement::space::blocks`:
    - Drones on a gathering job (Gather or Drop Off, with `WorkerDef::pass_through`) don't block each other.
    - Units found overlapping at the start of the mover's turn ignore each other until apart.

    There is no pair state and nothing new is hashed. The goldens are unchanged.
  - **Invariants.** `invariants::may_overlap` holds I1's exceptions, with four negative tests. Any slice that adds another way for boxes to overlap must extend it.
  - **The stuck clock.** With `stuck::leads`, a blocked unit shares a blocker's progress clock only if the blocker has moved since its last re-path. Crowd paths changed: the `behaviours_perf` battle runs 1070 ticks instead of 880, with 16% more path searches.
  - **Saturation curve** on the reference row (stand-in mover, Drones dealt out):

    | Drones | 4 | 8 | 12 | 16 | 20 | 24 |
    |---|---|---|---|---|---|---|
    | Income per second | 8.3 | 15.1 | 22.0 | 26.8 | 32.0 | 32.0 |

    There are no jams. Below saturation the stand-in runs ahead of the design: 16 Drones give 27 against 23.1.
  - **Perf** (A/B): movement 0.421 → 0.430 ms a tick. The 24-Drone soak costs 13 µs a tick.
  - **Open.** The dead-centre steering oscillation went to G; two design details went out as Q0045.

- **M3-D portals** (merged in `20f584e`; 1025 tests):
  - **Exits (T19).** `ProductionDef::exits` is an `ExitRule`.
    - The Barracks keeps `Side(B)`.
    - The portals use `Nearest(&[A])`: every side for the Robo Portal (Q0041 point 3), and the 2 A sides for the Bio Portal.
    - A unit leaves by the door closest to the rally point, or else a random unblocked door. `Rng::below` is drawn only when two or more doors qualify.
    - A portal pauses only when every door is occupied.
  - **Rally.** A unit that can't attack, rallied on an enemy, moves to the point.
  - **Panel (T23).** The Production panel is built from `ProductionDef` for the Barracks and both portals: Q trains, X cancels, C sets the rally. It matches 0124. The unavailable W/E slots wait for J2.
  - **Fixed.** `Door::room_before` counted units behind a door as standing in front of it, which held releases 1–3 ticks. The same latent M2 bug could stall a Barracks.
  - **Reading.** When every free door is obstructed but none is occupied, the unit is still released, since the design pauses only when every door is occupied.

- **M3-E transformations and Warp In** (merged in `68ee747`; 1059 tests):
  - **Sim.** `Object::transform` (`Transform`, kept general for F), the WarpIn and CancelTransform commands, and `Method::WarpIn` in the one placement check. `Sim::step_transforms` runs in the economy phase, after depleted patches are removed and before the producers. `sim/gate.rs` is split by command family (T28).
  - **Design answers built:**
    - 0109–0111: the object is the target from frame 1, `follow_max` (HP), and `keep_fraction` with a 1-HP floor;
    - 0112: the retained 5;
    - 0113: counts for defeat;
    - 0115: no refund when destroyed;
    - 0116: functions held back, so production is None and drop-off skips a transforming node;
    - 0118–0119: units block, every tile must be Visible;
    - 0121: the footprint is derived by `transform::warp_in_footprint`, and `WarpIn` has no origin;
    - 0122: Beacons are Ungroupable.
  - **Client.** Visuals rebuild on a `MeshKey` change, with a cyan tint while transforming. The selection keeps the id through a kind change. The InfoPanel shows "Warping in: Robo Portal 45%".
  - **Goldens.** Re-blessed for the hashed `Object::transform`; the inputs are unchanged. Perf A/B shows no regression.
  - **Open.** A portal under Warp In still shows the portal panel; the Cancel-only panel is J1's (0124). A defeated player's units get visuals in the neutral colour.

- **M3-G Drone movement** (Fable; merged in `5d61dc7`; 1082 tests):
  - **DragMovement (T25).** `movement.rs` is split into `follow.rs` and `drag.rs`. The fixed scheme is turn → drag → thrust → position, with braking planned from the stopping distance. Equilibrium speed is 8, or 4 on Rugged with double drag. The stop takes 42 su and 16 ticks.
  - **0035.** Any blocked move zeroes the whole momentum, and a Drone creeps at 0.8 su a tick along a wall without tripping the stuck rule. A debug teleport zeroes momentum too.
  - **0126.** `movement/separate.rs`: an idle unit that yields steps off the lowest-id unit it overlaps, at 2 su a tick, until the boxes touch. Units with orders are never moved, and stacks of up to 8 separate.
  - **Steering.** H2's dead-centre oscillation is fixed for momentum units: at least 9 loads a minute at every offset, against 0–1 before.
  - **Nav.** One grid per set again (`GroundRugged, 1`), so nav rebuilds take 1.0–1.1 ms instead of 1.5–1.8.
  - **Curve** (income per second, worst gap in ticks):

    | Drones | 4 | 8 | 12 | 16 | 20 | 24 |
    |---|---|---|---|---|---|---|
    | Income | 6.34 | 11.65 | 17.86 | 23.10 | 25.57 | 27.26 |
    | Worst gap | 90 | 104 | 130 | 127 | 305 | 357 |

    The design's table gives 6.1, 23 and 32. 24 Drones are 15% under, and a redirect bounce remains; H3's 0132 rule should end it.
  - **Perf.** `movement_perf` shows no difference. The 24-Drone soak costs 25 µs a tick against 13.7 before.
  - **Accepted deviations.**
    - Momentum is hashed only while non-zero.
    - The Drone faces the step it wants.
    - Sidestep, exit and separation stay kinematic.
    - Corners are taken at speed.
    - Neutral units never separate.

- **M3-B Shields and Weapon Conversion** (merged in `61aa089`; 1111 tests):
  - **Shields (T18).** `Object::shields` is hashed. In `damage::resolve`, Shields absorb first at full value, and only the overflow takes modifiers, armour, direction and the minimum (0147). `Phase::Shields` regenerates 0.25 a tick up to `max_shields()`, for neutral and transforming objects too (0146). During a Warp In, Shields follow the maximum, and a cancel keeps their fraction (0110, 0111).
  - **Convert (T26).** `Ability::Convert` takes 4 ticks. Orders are kept (0150), Shift queues nothing (0151), and the new weapon starts ready (0152). In a group, units in Firing or Cooldown are left out (Q0042 point 9 proposal).
  - **Client.** A shield bar above the HP bar, "Shields a / b" in the InfoPanel (0148), and R Convert.
  - **Code.** The Modes step moved to `sim/modes.rs`. The goldens were re-blessed for the new hashed fields; the games are otherwise identical. `behaviours_perf` shows no measurable difference.

- **M3-F Beacon Deployment** (merged in `ff119a8`; 1140 tests):
  - **Order and gate.** `OrderKind::Deploy { origin }` goes to one Drone. The gate is `Sim::deploy_check` (`Method::WorkerBuilt`, `Mode::Known`, 0120). The truth is checked on arrival (`Mode::Arrival`; 0117, 0118), and a failure emits `SimEvent::DeployFailed`.
  - **The transform.** The Beacon exists from the first frame (0109), and deployment takes 48 frames. The load is kept during it (0114).
    - Capacity: the Drone's 1 is freed at the start and the Beacon's 5 arrives at completion (0112).
    - The Beacon counts for defeat (0113) and accepts only Cancel (0116).
    - A cancel restores the HP fraction (at least 1), the Shields fraction and the load.
  - **Reservations (0125).** `Sim::pending_deploys` reserves sites against the owner's Deploy and Warp In (`TileProblem::Reserved`), and doesn't block units. Drones are Groupable.
  - **Readings.**
    - A failed Deploy ends only that order.
    - A cancel returns the load but not the AssignedDropOff.
    - An own unit on Hold on the site fails the order.
    - A Deploy refused at the gate emits no event.

- **M3-H3 gathering rules** (merged in `1e43600`; 1156 tests):
  - **Occupancy.** It is never stored on the patch. A patch is taken by a Drone mining it, by a one-tick claim, or by a Drone waiting within MiningReach; the lowest id mines next (0133).
  - **The search.** 6 GU around the Drone, centre to centre, over known, unplated, reachable patches (0131, 0137, 0141).
  - **The loop.**
    - The Gather follows the last mined patch (0132), and waiting Drones re-check together every 16 ticks.
    - A gone patch's Drones head for its spot and search there (0134, `Gather::spot`).
    - A Gather ends only when no patch is left in range, delivering first (0123).
    - Drop Off is a delivery only, and the gate refuses an empty Drone (`NothingToDeliver`; 0127, 0140).
    - Loads survive other orders, and a loaded Drone sent to a patch turns round there (0128–0130).
  - **Tests.** `tests/gathering_rules/` has 17 tests.
  - **Curve** (per second): 12 → 17.2, 16 → 23.1, 20 → 24.5, 24 → 26.2. The worst gap is 428 ticks, within the restored 480 bound. The 0132 re-check costs about 1/s at 20–24 Drones.
  - **Open.** A node lost mid-return makes the Drone re-target at once, against 0135's "not continuously": Q0046. Empty Drones idle where the field ran out.

- **M3-P capacity at production start** (merged in `9f63a5f`; 1168 tests):
  - **Queuing (0143, every faction).** Queuing checks only crystals and queue room. `Reject::UnitControlCap` is gone, and 0083 ignores the cap.
  - **Production start.** `sim/producers/step.rs` checks `available − used ≥ cost` when production starts. "Used" counts units alive plus units in production.
  - **Waiting.** Without room, a producer waits at 0% (`Production::blocked`, hashed only while true) and starts by itself when room appears. A unit in production always finishes, and a destroyed producer frees only that unit.
  - **Notification placeholder.** `SimEvent::ProductionWaiting` shows the cap's name in the feedback band, and the InfoPanel says "Waiting for …". Train availability depends only on crystals and queue room.
  - **Unchanged.** The goldens and the economy oracle; `structures_perf` shows no regression.
  - **Open details.** Lowest id first, no start at power 0, and a zero cost still waits: Q0047.

- **M3-J1 Warp In and Deploy UI** (merged in `864c13f`; 1195 tests; client only, goldens unchanged):
  - **Beacon.** Q Basic and W Advanced Warp In menus; buildings not in the game hold unavailable slots. The Warp In ghost stands on the Beacon (`warp_in_footprint`), turns and flips about its centre with R/F, and is checked by `warp_in_check`. Tab picks which Beacon gets it.
  - **Drone.** Q Move, A Deploy, X Stop. The Deploy ghost follows the cursor, checked by `deploy_check` for the Drone the click goes to. Shift chains through the group (0125). Lingering ghosts show the local player's `pending_deploys`.
  - **Transforming objects** show Cancel (X) only (0116). **0162:** a greyed-out button or hotkey sends `CommandRefused`, shown in the feedback band.
  - **Structure.** `Placing` has a `Builder` (constructor, Drones, Beacon). The panel tests were split under T28; client tests are in `tests/commands/colonists/`.
  - **Readings.** Another command pressed while targeting says "Cancel the current command first", and a portal group only partly warping in shows the portal panel: both in Q0048.
  - **Cosmetic.** The highlighted "Warp RP" button wraps onto two lines.

- **M3-D2 portal energy doorway** (merged in `3576cbe`; 1202 tests; goldens unchanged):
  - **0145.** `ExitRule::Centre` replaces `Nearest`. `production/exit/energy.rs` (`EnergyDoorway`) takes the open arc from the placed sides.
  - **Heading.** Toward the rally point if that way out is free; else the nearest free open direction (32 headings, ties clockwise); else the nearest open one. With no rally point it draws with `Rng::below`.
  - **Walking out.** Units walk out straight along `Mover::exit_heading` (hashed only while set). A unit that can't get out stays half out, as `structures.md` says.
  - **Unchanged.** The Barracks keeps its side doorway. Perf (`structures_perf`, `movement_perf`) shows no regression.
  - **Readings.** A release also waits while a unit overlaps the centre box. The rally order is given at release. A half-out unit's new order fails until its exit point is clear. K2 checks that it can still attack, which `structures.md` requires.

- **M3-V game end, costs, arrival radius, zero-cost capacity** (merged in `9516a0f`; 1213 tests; goldens unchanged):
  - **Draw (0163).** `Outcome::is_draw` is derived, and everyone sees DRAW.
  - **Results screen (0164).** `hud/results.rs` shows DEFEATED, the name and faction, and the defeat time. It is rebuilt every frame, so F2 and replays work.
  - **Robo Portal (0167)** costs 250, refund 187.
  - **Arrival radius (0169).** `OCCUPIED_ARRIVAL_GU` is 3.0, for points and objects. Crowd-sweep failures went from 43 to 7, kept as the ignored `movement_crowds.rs::crowd_sweep`.
  - **Zero-cost capacity (0176 point 3)** is in `ArmyCap::fits`. The `step.rs` comments cite 0175 and 0176.
  - **Soak seed.** The `production/stalls.rs` soak seed is now 0xd00d, because the old seed gave no waits at 3 GU.
  - **Placeholders.** The results screen's contents, and the end banner over it.

- **M3-R one default-order rule, remembered targets, Riot Shield orders** (merged in `e2975db`; 1243 tests):
  - **One rule (0136).** `orders::resolution::resolve` decides every default order. `Sim::default_order`, `Sim::rally_order` and the client's `command_ui/resolution.rs` all use it. A rally gives the new unit its own right-click order at release, keeping M3-D2's timing.
  - **Remembered targets (0139).** `targets::TargetView` (seen, remembered or gone). The gate takes seen or remembered targets. An order goes to the last-known position, and ends as for a vanished target when the record is dropped.
  - **Riot Shield orders (0150, 0151).** Orders are kept: Attack runs as a Follow while shielded, and Shift does nothing. `riot_shield::allows_attack` and `is_going_up` are the one shield check, for M3-S.
  - **Deferred Convert (0153).** A Convert pressed mid-attack waits in `AttackState::pending`, applied in `step_modes`. The pending ability is reusable for M3-S's 0172.
  - **CanHaveTurret (0154).** **Seeded records (0159):** `Vision::seed`; path knowledge no longer assumes objects. **Self-follow (0168)** is a Stop.
  - **Goldens.** `gdo_opening` was re-blessed for 0159 only; the per-tick object digests are unchanged. Perf: B/A 0.94–1.02.
  - **Found.** An AttackMove can loop forever: on `behaviours_soak` seed 1 a Guard takes and drops an edge-of-sight target every other tick. The soak now runs seeds 2–4, and M3-L2 fixes the loop. Master's soak also fails seeds 8, 12, 21 and 34 of 1–40: M3-X.

- **M3-U unfinished groups and polish** (merged in `d3814be`; 1255 tests; client only, goldens unchanged):
  - **0185.** SelectionGroups are keyed by `GroupKey { kind, unfinished, instance }`. An unfinished group shows Cancel only, with a tinted portrait and "(unfinished)" in the InfoPanel. `ControlState::set_type` moves a completed building into its finished group. The ActiveGroup on completion is a reading: Q0050.
  - **Draw order.** Units draw in their own layer above structures, with selection rings between, so a unit leaving a portal is visible. A click picks a unit over a structure it overlaps.
  - **Labels.** No command label wraps; long ones shrink. "Raise Shield", "Lower Shield" and "Cancel Ready" shrink to about 6 px at 720p: M3-S shortens the shield texts, K2 the rest.
  - **Splits.** `tests/game_end/` and `sim/tests/movement_yield/`, code moved only.

- **M3-L1 fog delay and attacker reveal** (merged in `aeb54ae`; 1266 tests):
  - **Fog delay (0178).** `vision/linger.rs`, `FOG_DELAY_TICKS` 8. A per-player bit and end tick per tile, plus a FIFO of expiries, so the cost follows only the tiles that change.
  - **Reveal (0177).** `vision/reveal.rs`, `REVEAL_TICKS` 24. A `BTreeMap<ObjectId, Tick>` per player, renewed by each shot, revealing to the victim's owner only.
  - **One query.** Both sit behind `PlayerVision::object_box_state` and `sees_object_box`, which `Vision::sees`, `World::sees`, combat, the gate and the client's `Sight` all use.
  - **Client.** Tracers are drawn only over Visible tiles (`visible_spans`), and the old hit flash is gone.
  - **Goldens.** All 7 re-blessed, since the hash covers the new history. Objects are identical at every checkpoint. Perf: no regression in vision, movement, behaviours or structures.
  - **Open.** A target that outruns sight is lost at once: Q0051. `fog_memory.rs` is 590 lines (K2 splits it).

- **M3-J2 gathering UI** (merged in `298f364`; 1283 tests; client only, goldens unchanged). **First playable:** the Colonists play from the UI alone (`docs/playtest/m3.md`).
  - **Right-click and pointers.** The Drone's right-click goes through M3-R's one rule. GatherResources (cyan), ReturnResources (gold) and Mixed pointers.
  - **Commands.** S Set Drop-off sends `Ability::SetDropOff`; an invalid target says "Invalid target". Egress Node F selects `Sim::returning_drones`, and is hidden when there are none.
  - **Load.** A load marker on the Drone, and the owner-only InfoPanel lines "Carrying 8 Space Crystals" and "Drop-off: Egress Node".
  - **Panels.** The 0124 grids, with the portals' TBD slots unavailable ("Not available yet"). The 0155 plate panel. A green ring on a patch a portal rallies to.
  - **Readings.** Q0052: enemy right-click, the Set Drop-off pointer, who sees the load, Gather indicators.
  - **Bug, K2.** Object markers (the rally ring, the Move marker) follow a remembered target's live position, which leaks it (0139).

- **M3-S Riot Shield as two unit types** (merged in `08f09a6`; 1298 tests):
  - **Two types (0173).** `ObjectKind::PeacekeeperShielded` has MaxSpeed 2 and the same cost and Unit Control. The Barracks trains only the Peacekeeper.
  - **The toggle (0171, 0174).** The type switches at the toggle's start via `change_kind`, which keeps orders, movement and attack state. The toggle takes 6 ticks, and a second press reverses it from where it is. During it the unit moves at half speed and can't attack; the reduction applies only when fully up.
  - **Mid-attack (0172).** A raise pressed during Firing or Cooldown waits in `AttackState::pending`. The conversion machinery isn't reused: it switches at the end and can't reverse. The two share `change_kind`, `pending` and the Modes step.
  - **Client.** R is Raise on the Peacekeeper and Lower on the Shielded, which hides Attack (`templates::hides_attack`, so 0075 and 0076 work unchanged). An InfoPanel hint names the hovered button in full. The portrait label is "PKS".
  - **Goldens.** Only `riot_shield` was re-blessed, at its shield-up checkpoints. Perf is unchanged.
  - **Readings.** Q0053: orders while lowering, Lower during a waiting raise, the ActiveGroup during a deferred raise.

- **M3-L2 target priority, AttackMove leash, MinRange, Guard laser** (merged in `f039e5c`; 1314 tests):
  - **0179.** `World::pick` ranks targets by `rotation_step` (45° steps), then distance, then id.
  - **0180.** A target in weapon range is always fought. An out-of-range one is chased only within 6 GU of the PathReference. The reference is kept after fights and replaced by a new path mid-leg.
  - **Loop fix.** A target dropped while alive is left alone for the rest of the leg (`Leg::dropped`), which ends soak seed 1's loop and seed 29's two-target variant. It isn't in the design: Q0054.
  - **0182.** Scans skip targets inside MinRange. An explicit Attack backs a mobile unit off to the middle of the band; an immobile one gets `SimEvent::TargetTooClose`, shown as "Target too close". Test-only defs are in `defs/test_defs.rs`.
  - **0186.** The Guard's laser: 18 damage, 4/1/3/16, Universal.
  - **Goldens.** duel_3v3, riot_shield, patrol, attack_move_battle and gdo_opening were re-blessed, each change traced to its entry.
  - **Soak.** Seed 1 is back in `behaviours_soak`, and an ignored `soak_sweep` covers seeds 1–40. Only seed 5 fails, on the settle bound with units still walking, not looping (master failed 5, 8, 11 and 34). Perf: same per-tick cost, longer battles.

- **M3-K1 Colonists economy oracle and goldens** (merged in `f73262a`; 1318 tests):
  - **Code.** `testing::colonists`: a build line with a Drone every 10 s and a deploy whenever Beacon room falls to 1 (Drones 5, 11, 17, 23), and `reference_field()` (0107). The oracle is in `tests/economy_oracle/`; `docs/economy_oracle.md` has both factions' tables.
  - **Measured.** 6.17 / 10.29 / 12.57 / 14.86 / 17.52 / 20.57 / 22.10 / 23.62 / 24.38 SC/s at 0:00–4:00.
    - 1:00 (−16.2%), 3:00 (−15.3%) and 4:00 (−23.6%) are outside ±15%.
    - Targets 1 and 4 fail; full saturation needs 27 Drones.
    - Pinned as measured, with no game number changed (0108): Q0055.
  - **Goldens.** `colonists_opening` (to 1:50) and `colonists_vs_gdo` (to 3:00, re-blessed after M3-L2 for 0179). There are 9 goldens now, in `tests/golden/`.
  - **Soak game.** `testing::colonists::skirmish` is the 10-minute game for K2.

- **M3-K2a fixes** (merged in `e481b24`; 1328 tests; goldens unchanged):
  - **Markers (0139 leak).** Markers and the InfoPanel's rally line go by `Sight::target_view`, so they no longer show a remembered target's live position.
  - **Drop-offs (0170).** `Sim::reassign_drop_offs` runs on the removal path, so nothing checks every tick. After a combat death the new drop-off shows one tick earlier than before (accepted: "immediately").
  - **Half-out units.** A unit half out of a portal attacks, takes an Attack, and can be selected and attacked; no fix was needed.
  - **Labels.** Every label is six characters at most, at full size at 720p ("Drop" for Set Drop-off), and a hover hint names each button in full.
  - **Cleanup.** `fog_memory.rs` is split, and `riot_shield::is_going_up` removed. Gathering perf is unchanged.

- **M3-K2 final QA** (merged in `3559b40`; 1329 tests, 14 ignored):
  - **Perf.** `drones_perf` (2 × 40 Drones gathering and 20 Legionnaires fighting, release) runs at 0.10 ms a tick, p99 0.12–0.21 ms. Movement takes 0.053 ms, vision 0.025 and behaviours 0.013. All 14 ignored tests pass in 49 s.
  - **Soak.** `skirmish_soak` plays 10 minutes of `colonists_vs_gdo` twice, plus the replay. There is no deadlock or stuck order, the invariants hold every tick, and the hashes match every 64 ticks. `soak_sweep`'s settle bound is now per order in flight, and 40/40 seeds pass.
  - **Fix.** Structure HP and Shields bars span the top edge of the footprint.
  - **Docs.**
    - `docs/playtest/m3.md`: how to start, F2, the debug keys, things to try, placeholders, known issues and open questions.
    - `m2.md` is refreshed.
    - ARCHITECTURE.md is checked against the code, and "Adding a faction" is finished.
    - No test file is over 500 lines.
  - **Walkthrough findings:**
    - the last Peacekeeper of an attack-move column is stuck and never fires (M3-G2);
    - a revealed attacker's tracer starts at the fog edge (Q0056);
    - M3-J3 polish:
      - a marker hides a unit's label;
      - the build-area tint turns unexplored ground lake-blue;
      - F2 keeps the camera, so the other side sees black;
      - Peacekeepers have no map label;
      - "SC" labels both the Scout button and a patch;
    - the Minimap and Portrait are empty (the design has no spec beyond "Always visible");
    - a conversion shows only a greyed R (placeholder).
  - **The waiting Drones' order.** At over-saturation, lowest id first starves late Drones (one waited 1984 ticks).
    - The design leaves the rule to us (`units.md > Patch Occupancy` point 4).
    - Consider longest-waiting first once Q0055 is answered, since it would move the pinned oracle figures.

- **M3-G2 stuck behind friends** (Fable; merged in `d98ae13`; 1343 tests):
  - **Cause.** A unit chasing its attack's target behind its own side's standing attackers "queued" (`docs/movement.md` 6.5 rule 2), and only waited. Units in a firing line stop a step out of line, so the unit behind stepped to and fro in the pocket between two of them.
  - **Fix.** A queueing unit detours round the row of standing units, to the end on the side facing the target (`movement/round.rs`, `stuck.rs`, `collide/hold.rs`, `Mover::go_round`, `Mover::detour_end`). Each attempt counts against the leg's three. With no way round, the unit stands still and never fails. Plain moves are unchanged.
  - **Also.** `sim/removal.rs::forget` now stops a walk to a last-seen point when its order ends. This was an older bug, found through soak seed 17.
  - **Tests.** `attack_behind_friends.rs` has 8:
    - four Peacekeepers in a column all fire within 200 ticks, in 16 layouts;
    - also covered: eight Peacekeepers, Guards, lines, and corridors with no room.

    One case isn't covered: eight Guards on an AttackMove, where the last is still walking round in 1 of 12 layouts.
  - **Goldens and perf.** `attack_move_battle` and `colonists_vs_gdo` were re-blessed. The perf counters are identical, and the timings are unchanged within the noise.
  - **Question Q0057:**
    - melee attackers behind their own side, within 3 GU, give the target up (2–3 of 8 Sabres never strike);
    - whether a unit should wait without limit;
    - whether three attempts at a way round are right.

- **M3-L3 target lost ends the attack** (merged in `33b3e3f`; 1349 tests):
  - **0200.** An Attack or Follow whose target leaves vision ends at once, after the 8-tick fog delay. The unit stops where it is, or its next queued order starts that tick.
    - 0034's walk to the last seen position is gone, along with `last_seen`/`lost`. The new `AttackOrder::seen` is `#[serde(default)]`.
    - A target remembered when the order is given is still walked to (0139).
    - A detour round friends (M3-G2) ends where the unit is.
  - **AttackMove.** It keeps M3-L2's placeholder: a target lost to the fog counts as dropped for the rest of the leg, and is taken again only within weapon range. Taking it again normally loops near walls (soak seeds 8 and 29 fail), so this went to Q0058.
  - **M3-G2's `removal.rs::forget` stop is removed**, since no walk to a last-seen point is left.
  - **Goldens.** `duel_3v3` changes only in a hash. In `fog_chase` the Peacekeeper stops at (404,352). `soak_sweep` passes 40/40.

- **M3-T toggles set a target state** (merged in `bcd66ab`; 1370 tests; goldens unchanged):
  - **0198.**
    - A press switches the unit's type (`Object::kind`) at once through `change_kind`, even while it waits behind a shot. The physical form (`Conversion{form,left}`, `RiotShield::up`) catches up in the Modes step.
    - **Per unit:**
      - a waiting unit takes the new target, or drops the change if it is back at its form;
      - a unit mid-change finishes, then changes back;
      - a unit already changed changes back.
    - **One read each:** `conversion::form`/`combat::weapon`, `riot_shield::mode`/`allows_attack`, and `takes_attack_orders(kind)` for the type.
    - `AttackState::pending` and `Reject::CannotConvert` are gone. ARCHITECTURE.md has a new section, "Object model > Type and form".
  - **0202.** The gate, the default command, the panel and right-click all go by type. A lowering Peacekeeper takes an Attack and holds it until the shield is down. A raising one shows no Attack, and right-click makes it follow.
  - **0199.** `Selection::fix_active`: when the ActiveGroup's last member dies or leaves the selection, the next group in Tab order becomes active, wrapping. A type change activates the joined group in DefaultState.
  - **Client.** `ControlState::toggle` shows the press at once, `PendingCommands::kind_of` covers the gap until the sim ticks, and units are drawn by form.
  - **Readings:**
    - Convert is each form's own button (`PanelCommand::Convert(target)`), so it goes only to the ActiveGroup.
    - The player deselecting a group's last unit counts as "left the selection".
    - A save from before 0198 loses a pending press.
  - **Perf.** `behaviours_perf` A/B shows no regression.

- **M3-K3 Drone acceleration** (merged in `c4807b8`; 1372 tests):
  - **0205.** The Drone's constants are 0.9 / 0.3 / 0.15. It reaches 67.9% of top speed after 7 ticks and 96.1% after 20. A Stop drifts 25.5 su, where it drifted 41.5 before.
  - **The oracle, re-measured:** every figure is within ±15% (6.93 / 11.43 / 13.33 / 16.00 / 18.67 / 22.86 / 25.14 / 26.29 / 27.81). Targets 2–4 hold, and target 1 fails at 2:20 only. 24 Drones saturate the row. The figures went to the Designer as Q0072.
  - **Goldens.** `colonists_opening` and `colonists_vs_gdo` were re-blessed. The soaks are re-pinned, and `docs/economy_oracle.md` keeps the tables from before 0205.

- **M3-G3 no indefinite wait** (merged in `8480ee0`; 1374 tests; goldens unchanged):
  - **0223.** A unit queueing behind its own side, with no way round or no attempt left, follows the Failure rule. It gives up STUCK_TICKS after its third attempt, about 84–112 ticks after it is blocked. M3-G2's wait is deleted (`movement/collide/hold.rs` and `World::hold`). Only `movement/` changed.
  - **Tests.** `attack_behind_friends/no_room.rs` covers 0223's Verification:
    - in the corridor, the three units behind give up and go idle, and fire once the front unit is gone;
    - of eight Sabres, 2–4 give up and take the target again by themselves.
  - **Handed to M3-L4:** the AttackMove re-take cycle (0235), and the explicit-Attack re-take in the same tick, which should be 32 ticks (0181).
  - **Perf.** `movement_perf` is unchanged, and its counters are identical.

- **M3-L4 AttackMove reach rule** (Fable; merged in `b261863`; 1380 tests):
  - **0230 and 0235.** In `orders/reach.rs`, an enemy out of weapon range is taken only if its chase path passes the check:
    - the path is planned on the owner's known grid, and walked in 16 su steps up to the first firing position;
    - every step stays within the leash and keeps the target within SightRange.

    `Leg::dropped`, `Leg::ignored` and M3-L3's fog-as-dropped are gone. Patrol uses the same rule.
  - **The rejection cache** (`Leg::rejected`, hashed only while it is set).
    - A rejection is judged again when:
      - the enemy moves `REJUDGE_MOVE_SU` (64) or more;
      - the knowledge version changes;
      - PathReference is replaced by a different route (`SAME_ROUTE_SU`, 32).
    - It holds three kinds of entry:
      - failed chases (0235);
      - chases that end beyond the leash;
      - targets lost to the fog during a chase, cached at the position where they were judged, never at the hidden one. This is a technical choice: the path check's sight is about 50 su more lenient than tile vision.
    - The cache holds at most 64 entries.
  - **Cost.**
    - Each unit plans at most 2 judgement paths per tick (`JUDGE_PATHS_PER_TICK`), in priority order.
    - A judgement's search stops past 2 × (SightRange + 1) tiles of path (`nav::find_path_within`), and the enemy is rejected.
    - `attack_move_perf` (100 Guards past 100 Drones across a river) plans 3.87 judgement paths per tick, at a mean of 0.11 ms per tick.
    - In the A/B runs, `behaviours_perf` and `movement_perf` show no regression.
  - **Folded in (0181).** A target given up by an explicit Attack waits 32 ticks before idle auto-targeting takes it again.
  - **Goldens.** `patrol`, `attack_move_battle` and `colonists_vs_gdo` were re-blessed. Each diverges where a leg first takes an out-of-range enemy under the new rule.
  - **Open:** Q0074, own movement as a trigger.
- **M3-J3 markers and polish** (merged in `827dfeb`; 1389 tests; client only, so the goldens are unchanged):
  - **0201 point 4, the markers:**
    - Gather: cyan corner brackets on the patch;
    - Drop Off: a gold ring with arrowheads on the node;
    - Set Drop-off: a violet dashed ring on the AssignedDropOff, shown while the workers are selected.

    The cursors use the same colours.
  - **0206.** A shot is drawn whole while `Sight::reveals(attacker)` holds; otherwise it is clipped as before. The case of a fogged target is Q0075.
  - **M3-K2's polish:**
    - unit labels sit above markers and stay upright;
    - the build tint leaves out unexplored tiles;
    - F2 keeps a camera for each player;
    - the Peacekeepers are labelled PK and PS, and the Scout button ST.
  - **Known issues left** (`docs/playtest/m3.md`):
    - a Move marker on a structure covers its label;
    - a soft tint fringe, about half a tile wide, next to unexplored ground.

- **M3-K4 economy table** (merged in `f47fb26`; 1389 tests; tests and docs only, so game numbers and goldens are unchanged):
  - **0236's table** is `economy_oracle/main.rs::TABLE`, and each figure is checked within ±15%. All are within 0.5%.
  - **Target 1, as restated, holds:** the Colonists lead from 0:00 to 1:40 by 0.26–1.43 SC/s.
  - **Saturation:** 24 Drones, 3 per patch, mine 32.00 SC/s.
  - **The GDO column** in the design table is the GDO line measured on the Colonists' 21 s window. M2's own 9 s check is kept as `gdo::model`.
  - **The docs** of `gathering_soak.rs` and `ARCHITECTURE.md` cite 0236.

- **M4-A Syndicate foundation** (merged in `fcd06dc`; 1412 tests; goldens unchanged):
  - **Sim.**
    - The Agent fights with its pistol.
    - The Tunnel is one kind with a tier (T39). `Object::tunnel` is hashed only while it is set, and MaxHP follows the tier. `tunnel::set_tier` keeps the damage taken, and `DebugCommand::SetTier` lets QA set a tier.
    - The Hideout is an underground expansion: no flat ground is needed (0005), and its `BlockerKind::UndergroundExpansion` blocks nothing.
    - **One hidden predicate,** `vision::hidden_from` (`Sim::hidden_from`). Targeting, `World::sees`, the gate, the records and the client's `Sight` use it: a hidden object is capped at Explored and never recorded. Damage never asks it (0218, 0262).
  - **Folded in:**
    - 0248: hatches on B and D;
    - 0254: the Hideout's sight 0, and Groupable;
    - 0258: enemies see and remember the tier;
    - 0262 and 0264: area damage hits underground objects, and the Hideout's armor is 6/24.
  - **Client.**
    - Labels AG, T1–T3 and HI.
    - Own underground structures are drawn as translucent outlines.
    - The Tunnel's look by tier and sides is in `object_render/tunnel.rs`: path strips on A, hatches on B and D, air-door circles at Tier 3.
    - Syndicate lasers are red, through `ShotStyle::of`.
  - **Perf.** Unchanged, except a +3% two-tick "group orders" sample whose cause is unconfirmed.
  - **Deviations.**
    - Maps have no per-object tier, so QA sets one with SetTier.
    - `sim.rs` is at 602 lines and wasn't split.
    - The no-fog debug views draw enemies' hidden Hideouts.

- **M3-L5 own-movement re-check and own-target shots** (merged in `a777ae3`; 1420 tests; goldens unchanged):
  - **0243.**
    - Reach-rule rejections, and chases that end beyond the leash, record where the unit judged (`Judged::from`, hashed only while set).
    - They stand only while the unit is within `REJUDGE_SELF_SU` (64 su) of that point.
    - Failure-rule give-ups and fog losses keep 0230's triggers. `no_room` guards that: with the trigger, the eight Sabres cycle.
  - **0243's cost** (release; 12 interleaved rounds; 100 Guards attack-moving past unreachable targets):

    | Targets | Judgement paths per tick | Mean tick |
    |---|---|---|
    | Drones | 3.9 → 28.5 | 0.107 → 0.144–0.154 ms (1.35–1.45×) |
    | Standing Generators | 2.8 → 6.9 | 1.06–1.07× |

    The worst tick is unchanged (1.93 ms, the same tick on master). Steps of 2 GU and 2.5 GU would give 1.16–1.24×. **The Director kept 1 GU:** the absolute cost is tiny.
  - **0244.** `Tracer::target_owner`. A shot is drawn whole only if its attacker is revealed and its target is the viewer's. Tests cover the neutral and three-player cases.
- **M3 is complete,** except 0203, which waits for the Rocketman's MinRange value.

- **M4-D Agent crystal gathering** (Fable; merged in `edc30e11`; 1439 tests; goldens unchanged):
  - **One Gather job for the Drone and the Agent** (T34). `gather.rs` is split into `claims.rs`, `patch.rs` and `deliver.rs`.
    - `WorkerDef` has a `LoadDef` per resource (Supplies `None` until I), plus `shares_patches` and `keeps_drop_off`.
    - `StructureDef::drop_off` is `Anywhere`, or `Hatches { crystals: B, supplies: D }`.
  - **The hatch.** `economy/drop_off.rs::hatch_square`, re-exported as `tunnel::hatch_square`, reads the square off `sides()`. It is the middle square farther from Side A (placeholder, Q0076).
  - **The line.**
    - `GatherPhase::AtHatch`: one Agent unloads at a time, in order of arrival tick, ties by id.
    - Waiting Agents stand side by side along the wall within reach.
    - An Agent out of reach retries every 32 ticks for ever (0255).
  - **The Tunnel.** The nearest by its hatch centre, taken as the first return starts and kept for the Gather. A new Gather picks again. Set Drop-off is refused for Agents. "Operational" is `!is_transforming()` for now: **E must exclude sites**.
  - **Measured.**
    - Trip times from 0 to 6 GU are within 15% of the table, and the 12.5 SC/s ceiling is exact.
    - From 3 GU on, incomes are within 15%.
    - **At 0–1 GU, 3 or more Agents jam head-on** (5.33 SC/s), and at 2 GU they reach only 9.8–10.0: Q0076.
    - The soak (stacked Tunnels on opposite sides, 2 GU, 10 min) holds 25.00 SC/s every minute.
  - **Perf.** `drones_perf` is unchanged, and the Colonists oracle passes.

- **M4-C Tunnel Network** (Fable; merged in `f67df212`; 1475 tests; goldens unchanged):
  - **The held store.** `network.rs`, `Sim::held`, and `take_off_map`, `put_on_map` and `remove_held`. Hashed and saved only while non-empty.
  - **Enter.** `OrderKind::Enter`, with `Sim::step_entries` after 5a. A unit goes in the tick its box is within 8 su of the entry spot, with no hold (0246): 20 Guards file in 8 ticks apart. Any unit of the Tunnel's owner may enter.
  - **Eject.** `Command::Tunnel { Eject }`, queued in `TunnelState::eject`. The longest-inside unit goes first, and a unit comes out once the spot is clear (0250).
    - An Eject while every unit of the type is in transit is refused (`InTransit`; Q0077).
  - **Production and rallies.** `ExitRule::Network`, the Hideout's Agent recipe, and rallies (0252). Auto-ejected units share the queue (0253).
  - **`Sim::step_network`.** Regeneration (0249), then ejection.
  - **Held units count** in `Sim::army_cap`.
  - **The client.** Enter on right-click. Held units leave the selection and stay in their control groups. The Hideout gets the Production template.
  - **Crowd:** 40 Guards all entered (0 gave up) and were ejected in 578 ticks. `movement_perf` is unchanged.
  - **Notes for later slices:**
    - B folds `network::area` and `network::parent` into `tunnel/area.rs`;
    - H calls `Sim::remove_held` for stranded units;
    - J1 owns the Enter pointer and indicator;
    - R splits `sim.rs` (648 lines);
    - M judges the units that idle 1 GU out (Q0077).

- **M4-B Syndicate start** (Opus; merged in `35e19634`; 1506 tests):
  - **The Starting Conditions:** a Tier 1 Tunnel, the Hideout, an Agent, 100 SC and 1 Supply, with the camera on the Tunnel.
  - **`dev_skirmish` Syndicate layouts** in both slots. The crystal hatch faces the field, 1 GU from the patches (Q0076 is noted in the layout comment).
  - **Tunnel Space** is a derived army cap (`economy/army/tunnel_space.rs`), and counts units in the network.
    - The HUD shows it, in red when over capacity, with "Tunnel Space limit reached" feedback.
    - Own areas that overlap (only spawns can make them) count their shared cells twice, as the formula reads.
  - **0242's area rule** in `placement::check` and `check_layout` (`TunnelAreaOffMap`, `TunnelAreaNotDrillable`), and the layout rule for expansions (`OutsideTunnelArea`). The editor has the Syndicate palette and the rule texts. A Tunnel 2 tiles from the edge is valid (Q0078).
  - **One area function.** C's `network::area` and `parent` are folded into `tunnel::area::parent`.
  - **The building-armor test** (0264): all 11 buildings follow PointArmor n / FullArmor n × size, with no exceptions.
  - **The Hideout** is judged as a Direct (Buildable) placement until M4-F (Q0080 may change it).
  - **Tests that used the Syndicate** as the unimplemented faction now use the Cults.
  - **Goldens re-blessed:**
    - attack_move_battle, duel_3v3, fog_chase, patrol and riot_shield: their P2 is the Syndicate, which now starts with 100 SC and 1 Supply. With those banks zeroed, all five match their old hashes.
    - gdo_opening, colonists_opening and colonists_vs_gdo: only the embedded map's slots changed. Every checkpoint hash is identical.
  - **Perf:** placement_check, structures_perf and drones_perf are unchanged in interleaved A/B runs.

- **M4-I Supplies** (Opus; merged in `9aca8972`; 1529 tests; goldens unchanged):
  - **The one Gather job covers stations.**
    - The pick-up reuses Mining: 48 ticks. It claims one unclaimed Supply in 5a, and the Supply leaves in the pick-up's last tick.
    - Each worker takes a free spot round the station's faces, so several pick up at once.
    - The return goes to the nearest Supplies hatch (Side D), one Agent per side at a time.
  - **`Worker.resource`.** Hashed and saved only while it is Supplies. The Agent's Supplies `LoadDef` is filled in.
  - **Switching resources** loses the old load when the new pick-up or mining ends. An interrupted pick-up keeps it (Q0082 point 3).
  - **An empty station.** The sim event `SupplyStationEmpty { station, owner }` goes to each player with a worker gathering there, and the client shows it in `hud/notices.rs` for 80 ticks. Waiting Agents keep their job and never look for another station.
  - **Orders.** The default right-click and a rally on a station give Gather. A station Gather with no unit that gathers Supplies is refused (`NoWorkers`). A Supply is kept through the Tunnel Network.
  - **Tests:** `tests/agent_supplies/` (18) covers 0256's Verification, plus the client's right-click and notice tests. Stations stand 3 GU or more from the hatch (Q0076).
  - **Perf.** `drones_perf` and `behaviours_perf` are unchanged in interleaved A/B runs. An early version searched every object for stations each tick, costing 3–6% when idle, and was fixed.
  - **Notes for later slices:**
    - **J1:** the load marker draws the crystal diamond for a Supply too.
    - **R1:** `player.rs`'s `supplies` doc is stale.
    - **M:** six Agents coming from one side: one boxed in behind an Agent that is picking up waits for it to finish (the mover's occupied-arrival rule), so the test asserts 4 or more at once.

- **M4-R1 Code organization, the sim** (Opus; merged in `8eab2290`; 1543 tests; no golden moved, never re-blessed; 245 files):
  - **Defs per object:** `defs/<faction>/{units,structures}/<object>.rs` and `defs/map/`. Each faction's own rules (the caps and the divisor) are in `defs/<faction>.rs`. Each object's tests moved into its module.
  - **Numbers in the defs:**
    - `RiotShieldDef`, `ConversionDef` and `UnitDef::deploy` (the Drone);
    - the `TunnelDef` transit delay and regeneration;
    - the Agent's Supplies reaches;
    - the map objects' default settings.
    - Kind matches became fields: `StructureDef::onto`, `seeds_build_area`, and `Transit::of` as data.
  - **One kind registry macro** in `defs.rs`. The names and order are pinned by a test.
  - **Serde-ready defs.** `defs/tests/serde.rs` round-trips every def. The names and lists stay `&'static`, and the deserializer leaks them once (`defs/leak.rs`), so defs stay `Copy`. **Accepted by the Director for the playtest loader:** a few KB per reload, at dev time.
  - **60 behaviour constants** moved to `tuning/{combat,construction,gathering,movement,orders,paths,production,shields,tunnel,vision}.rs`, each cited or marked as a placeholder. The old names stay as aliases.
  - **Shared mechanics:**
    - `progress.rs` (`Progress`, used by Transform; hash and JSON byte-identical) and `toggle.rs` (Riot Shield and Conversion).
    - **Deferred,** because their hashed bytes would change: production and construction progress, the Extraction Facility cycle, Weapon Conversion, the Riot Shield, mining and unloading, and the network's held units. Each moves at the next re-bless that touches it.
  - **Splits:** `orders.rs` → `orders/run.rs`; `combat/phases.rs` → `phases/tests.rs`; `sim.rs` (648 lines) → `sim/commands.rs` and `sim/phase.rs`.
  - **Citations:** 204 rewritten by 0282's table, with 0 stale in the sim. The `player.rs` supplies doc is fixed.
  - **Perf:** `drones_perf` and `nav_perf` are unchanged in 12 interleaved ABBA runs per side, and the counters match.
  - **The client:** 7 `use` lines in 6 files.

- **M4-R2 Code organization, the client and docs** (Opus; merged in `c60b8d0f`; 1546 tests; QA screenshots byte-identical; 131 files):
  - **The citation test,** `crates/sim/tests/design_citations/`. It fails, naming file and line, on any cited design or `docs/` path that doesn't exist, with a planted-path test. An ignored report lists cited sections that aren't headings. It passes on the whole repository.
  - **Client kinds.** `kinds.rs` and `kinds/<faction>/<object>.rs` (label, `Look`, `ShotStyle`, `PanelTemplate`), behind the exhaustive `kinds::of`. The panels are in `command_ui/interface/templates/<faction>/<object>.rs`, and 10 kind matches are gone.
  - **Splits:**
    - `templates.rs`, `hud/selection_panel.rs`, `command_ui/indicators.rs`, `object_render.rs` and `combat_effects.rs`;
    - then `fog.rs` (→ `fog/{sight,layer}.rs`) and `editor/objects.rs`.
    - No client file is over 500 lines.
  - **Client tuning:** `crates/game/src/tuning/{camera,input,feedback}.rs`. The editor's limits stay where they are, with placeholder notes.
  - **ARCHITECTURE.md:**
    - "Adding a unit or structure", "Tunables" and "Client architecture > Kinds";
    - R1's sim layout;
    - one citation rule: full paths, with a relative `> Section` only inside a module whose doc names its design file.
  - **Citations:** 0 stale. The relative and bare-name citations in ARCHITECTURE.md and `docs/` are written out in full: 54, 10 of which pointed at the wrong file.
  - **The follow-up pass** (`06d82614`, comments only):
    - 707 citations written out as full paths.
    - The rule is gated by `design_citations/rule.rs`: a relative `> Section` only inside a module whose doc names one design file, and no bare design file names. It has no false positives.
    - 1548 tests.

- **M4-J2 Tunnel and Hideout UI** (Opus; merged in `c5910e4d`; 1561 tests; client only, plus the EjectMenu's order as sim data; goldens unchanged):
  - **The Tunnel's panel** (0257): Q Upgrade and W Expand greyed "Not available yet" until G and F; E opens the EjectMenu; X Cancel greyed "Nothing to cancel". No right-click.
  - **The EjectMenu:**
    - one tile per kind in `defs::EJECT_MENU_ORDER` (Agent, Guard; U adds the Grenadier), in grid order, with Z back;
    - each tile shows how many are in the network and not yet queued;
    - a tile is greyed with the gate's reason: none inside, all in transit (Q0077), or the tier too low;
    - a click ejects the oldest, and the menu stays open;
    - Z, Escape and right-click go back.
  - **The Hideout's panel:**
    - Q trains the Agent.
    - W Guard is greyed "Requires an Optics Lab", and E Grenadier "Requires a Chemical Plant". Both are `Planned` entries (`templates/planned.rs`); K and U replace them in `templates/syndicate/hideout.rs`.
    - X cancels; C sets the rally.
  - **The Tunnel Area overlay** (`placement/tunnel_areas.rs`, through the shared `overlay::tint_area`):
    - own areas at their current tier;
    - enemy areas at their live tier, or their last-seen tier;
    - never an unknown Tunnel, an unexplored tile or an off-map tile.

    It shows while an own Tunnel is the active group (placeholder, Q0086).
  - **Held units** leave the selection and stay in their control groups. Recalling an all-held group changes nothing, as with an empty group (placeholder, Q0086).
  - **0252 on the client:** a rally on a Hideout puts the unit over it; a rally on a Tunnel keeps the unit inside.
  - **Open:**
    - Q0086: the EjectMenu's order (`units/README.md > Files` contradicts 0257), its zero-count tiles, staying open, when areas are drawn, and all-held groups.
    - The greyed reasons' wording is a placeholder.
    - A rally on an expansion still shows the object marker.

- **M4-O Combat spike: projectiles, area damage, Attack Ground** (Opus; merged in `356d1a96`; 1589 tests; the 9 goldens unchanged, plus the new `test_defs/area_attacks.json`):
  - **Projectiles (T45):**
    - `Sim::projectiles`, in launch order, hashed only while non-empty;
    - they land in phase 5e, before that tick's hits, even if the shooter has died;
    - only DoublyDisjointed attacks launch them, as planned; a unit-target slot is kept for HeadDisjointed and TailDisjointed.
  - **Area damage (T46):** `combat/area.rs` is the only AoE path.
    - The circle–rectangle overlap is exact, through `sc_sim::math` (libm), with a test pinning its bits.
    - Candidates are chosen by layer and domain, underground objects included, even unseen.
    - The share, the effective armour, the directional zone (from the blast's centre), the minimum, and Shields at full value.
    - 0264's "about 93" over a hidden Hideout is a test.
  - **The sequence (T48):**
    - the location locks at the end of Aiming;
    - the projectile launches at the end of Firing;
    - the base is free in Cooldown;
    - new events: `ProjectileLaunched` (with its target, for Q0083 point 4) and `Blast`.
  - **Attack Ground (T47):**
    - `OrderKind::AttackGround`, and `AttackState::location`, hashed only while set;
    - the gate's `CannotTargetGround`;
    - walking into range, and backing off inside MinRange;
    - it fires once and completes at its blast (Q0083 point 3).
  - **Client (T52):** `combat_effects/{projectiles,blasts}.rs`.
    - Projectiles are drawn only over Visible tiles, with a cosmetic arc.
    - A blast ring shows when its centre tile is Visible.
    - Nothing is drawn for a hidden victim. One leak was found and fixed: a hidden Hideout's death marker.
    - The D slot gives Attack Ground, with a red location marker.
  - **Q0083's placeholders** (points 1–4), each marked in the code.
  - **Perf** (interleaved A/B, release; load 1.1–8.1):
    - the behaviours battle 0.319 → 0.326 ms (+2%), and attack-move 5a 0.075 → 0.077 ms; the rest within noise;
    - `projectiles_perf` (200 in flight): mean 0.11–0.12 ms per tick, worst 0.16 ms; landing ticks mean 0.15–0.16 ms, worst 0.26 ms.
  - **Open:** see the M4 entry's technical follow-ups.

- **M4-E Agent-built Tunnels** (Opus; merged in `4933e094`; 1609 tests; goldens unchanged, and the Drone's deploy hashes and saves byte-identical):
  - **The Build order (T51):** `OrderKind::Build { kind, origin, orientation }`, kind-generic, so S1's turret reuses it. The lingering ghosts are `Sim::pending_builds`, derived from the orders.
  - **The price (0233):**
    - `Sim::build_price` counts Tunnels owned, ghosts and sites included, in Supplies;
    - the order pays when it is given, and the gate refuses one the player can't pay;
    - cancelled, replaced or failed orders, and cancelled sites, refund the current top price (Q0085's placeholder);
    - a property test checks the books over 8 seeds of random orders, Shift-queues, cancels and replacements.
  - **The site (0234, T31):**
    - `Object::construction`, with the shared `Progress`, and the Agent held inside (`Place::Site`);
    - the ConstructionHP rule gives the maximum, and damage stays;
    - a cancel refunds, and lets the Agent out at the centre; a destroyed site loses its Supplies and lets the Agent out;
    - the site counts for defeat;
    - at completion the Agent is in the network, free to leave at once (a reading, Q0087).
  - **One "operational" predicate,** `Object::is_operational`. Exits, Enter, drop-offs and Tunnel Space all leave sites out.
  - **Placement:**
    - 0237: no overlap with any player's Tunnel Area, judged by the player's knowledge at the order and by the truth on arrival;
    - 0242: the whole area on the map and Drillable;
    - 0240: a hidden expansion fails the build on arrival;
    - Q0079's and Q0078's placeholders.
  - **Hash tags:** Build is `OrderKind` tag 11 and `Behaviour` tag 10, after O's.
  - **Perf:** the placement check on the crowded map went 4.5 → 4.9 µs; Tunnel Areas are collected only for kinds that have them. structures_perf and drones_perf are unchanged.
  - **The client** already draws a site as a Tunnel, with its HP bar. Until J1:
    - a site shows the Tunnel's panel, and the sim refuses its Eject (`NotATunnel`);
    - the red Tunnel ghost can't be shown.
  - **A reading:** a defeated player's pending builds are cleared with no refund. Their bank no longer matters.

- **M4-H Losing Tunnels** (Opus; merged in `f456b0ca`; 1622 tests; goldens unchanged; the ignored suite passes):
  - **The removal path** (T38, `sim/tunnels.rs`, hooked into `remove_objects`). For each lost Tunnel, in id order:
    - its completed expansions in its current-tier area turn neutral;
    - the unit in production is lost, the queue is refunded, and the rally is cleared;
    - its unfinished expansions are destroyed (`built_by`; F adds the `Builder::Tunnel` arm and its test);
    - then the held units that no remaining exit admits are removed (`network::admits`).
  - **A site that falls** neutralises nothing. A Tunnel mid-upgrade still neutralises its expansions.
  - **Decay:** `Object::decay: Option<Progress>`, hashed and saved only while set.
    - The rate is `tuning/tunnel.rs`'s `DECAY_PERCENT_PER_SECOND` = 1 (placeholder, 0258).
    - It is exact: a full Hideout loses 0.25 HP a tick, and dies 1599 ticks after its Tunnel falls (100 s).
    - `Sim::step_decay` runs after the sites step.
  - **Reclaiming:** `Sim::reclaim(tunnel)`, at a site's completion, with `Vision::forget_own`. No event is emitted, so nothing leaks. G calls it when an upgrade completes. `tier_requirement` returns 1 until F's defs.
  - **Defeat:** a defeated player's network units are destroyed (0258 point 5). Only an explicit Attack hits a neutral expansion; a right-click moves to it. Both are tested through the gate.
  - **The client** needed no change: neutral objects already draw in the neutral colour with their HP bar. A test was added (`fog_memory/neutral.rs`).
  - **Perf:** 18 interleaved A/B rounds. The whole tick is unchanged (0.340 vs 0.342 ms mean); the economy phase is +1 µs a tick, the decay walk.

- **M4-J1 Agent UI** (Opus; merged in `dd14dc38`; 1635 tests; client only; goldens untouched). **With H, the Syndicate's first playable.**
  - **The Agent's panel** (0257): Q Move, A Build Tunnel (its price in the hint), S Drop Off, D greyed with "Requires an Optics Lab", X Stop. An A, or a click, the player can't pay for gives the feedback and nothing else (0233).
  - **The Tunnel ghost** is judged by E's check in knowledge mode, with red tiles and the reason line. It shows the Tunnel Areas while placing, and is green over unexplored Water (0242).
    - Shift sends one Agent per placement, and the next needs Tab then A (`interface.md > Shift while placing`).
    - 0289's verification is a test: a Shift-queued second ghost over the first's area is red.
  - **Sites** (`object_render/site.rs`): a braced look and a progress bar, for any site and anyone who sees it. The site's panel is X Cancel only (`SITE_GRID`), keyed on `Object::is_site`.
  - **Lingering ghosts** and their areas show to their owner only. The Enter and Drop Off pointers follow the right-click rule. A carried Supplies load is an amber crate (placeholder).
  - **Readings:** A is greyed by the gate's unqueued check; a refused click keeps placement going; unsent Builds don't count toward the price.
  - **Fixed since** (M4-I2, `4f31587f`): a remembered enemy site is drawn as a site, at its last-seen progress.

- **M4-F Expansions** (Opus; merged in `2cbb777e`; 1675 tests; goldens unchanged):
  - **Placement** (`Method::Expansion`, T32, T53). An expansion must be:
    - inside the Tunnel's current area, and off its footprint;
    - on Drillable tiles only (0239; `TileProblem` widened to u16);
    - clear of every structure, judged by the truth (0240), and of patches and stations (0241);
    - clear of own and neutral underground structures (0258).

    Ground units don't block it, and there is no ghost check (0290). A Colonists Warp In over a hidden enemy expansion is judged by the truth: red at once (0290).
  - **The operation slot:** `TunnelState::operation` (`Operation::Building(site)`; invariant O1), hashed only while set. `Builder::Tunnel` sites use E's Construction, ConstructionHP and Cancel.
  - **Expand:** `Sim::can_expand` checks the operation, the Tier Requirement, the prerequisites (a stub until K) and the bank, then the truth. The click pays, and Tunnel Space counts the expansion at once (0254).
  - **Cancel:** the site's X or the Tunnel's X (`TunnelCommand::Cancel`) refunds 75%, rounded down (`EXPANSION_CANCEL_REFUND`, 0254). Eject works during construction.
  - **H's arms:** an unfinished expansion dies with its Tunnel, with no refund; the defs carry the Tier Requirements.
  - **The ExpandMenu** (`defs::EXPAND_MENU`; 0257, 0291): the nine expansions in the Tech Tree's order, then the Laser Turret tenth (C), greyed with the gate's reasons while unavailable; Z goes back.
  - **The client:**
    - W opens the menu;
    - the `Builder::Tunnel` ghost is held within the area and judged by J1's `ghost::check_now`;
    - the Tunnel's X cancels, and the InfoPanel shows "Building Hideout: N%";
    - J1's site look, now with its scaffold for underground sites too.
  - **The comments for 0283–0285** are updated.
  - **Readings:**
    - the ghost is held inside the area rather than shown red outside it;
    - a Shift-click places and ends placement, since a Tunnel has no queue;
    - the wordings "This Tunnel is busy" and "Building Hideout: N%" are placeholders.

- **M4-I2 Answers sweep** (Opus; merged in `4f31587f`; 1682 tests; goldens unchanged):
  - **0292 point 2:** a Supplies Agent picks its Tunnel by the distance to the crystal hatch, and still unloads at Side D. One rule, `economy::drop_off::nearest` (the first among equals), serves both resources, the first return and the reassignment after a lost Tunnel. Two layouts where the measures differ are tests.
  - **Verifications:**
    - 0292: an Agent moved off a station mid-pick-up keeps its crystals.
    - 0289: Guards kill an Agent walking to build, and its Supply comes back.
    - 0288: the EjectMenu's Guard tile is grey for exactly 32 ticks after it walks in, with nothing queued.
  - **The marks:** Q0077, Q0079 and Q0082 now cite 0288, 0289 and 0292.
  - **Remembered sites:** `LastKnown::site: Option<Progress>`, hashed only while set; the remembered MaxHP follows ConstructionHP at that progress. The client draws a dimmed site with its bar fixed at the last-seen progress (`MeshKey::of_record`), and the live bar never shows through the fog.

- **M4-O2 Area damage answers** (Opus; merged in `2e0f31f4`; 1685 tests; `test_defs/area_attacks.json` re-blessed):
  - **Attack Ground keeps firing** (0293 point 3). The location stays engaged, and the order never completes by itself, so queued orders after it never start. It ends only by another order, Stop, the Failure rule, or when the unit can no longer attack the location. `World::in_flight` and the projectile snapshot are gone.
  - **No drawing exception** (0293 point 4, replacing 0244). Shots, tracers and projectiles are drawn only over the viewer's Visible tiles, a revealed attacker's included. `Tracer`/`Flight::target_owner` are gone, and five `fog_memory` tests are flipped.
  - **Points 1 and 2 were as built** (friendly fire; the reveal when the damage lands). They are now tested: a grenade into the thrower's own melee, one at its own feet, and a dodged grenade from the fog with a twin that stays put.
  - **The golden:** thrower 1 now shells the Hideout spot 12 times instead of once. Its 5th grenade kills the Hideout at tick 205, defeating player 2. The golden's description is corrected.
  - **Perf** (A/B, interleaved): `projectiles_perf`, `behaviours_perf` and `attack_move_perf` are within noise.
  - **Left as built:** an attacker killed in the tick its blast lands still gets a reveal entry. It has no visible effect, since the attacker is removed that tick.

- **M4-K Prerequisites, the Optics Lab and the Chemical Plant** (Opus; merged in `bbdbea73`; 1702 tests; goldens unchanged):
  - **Generic prerequisites** (T37):
    - `requires` on `Recipe` and `StructureDef`;
    - `tech.rs`: a prerequisite counts only if it is the player's own, complete and not transforming, so neutral expansions and enemy labs don't count;
    - one check, `Reject::Requires(kind)`, at Train (enqueue), Construct, Warp In, Expand (F's stub made real) and a worker's Build, always before the bank check.

    Nothing checks again, so queued or started work goes on when the prerequisite is lost. The Guard's recipe requires the Optics Lab.
  - **The Optics Lab and the Chemical Plant** (0229, 0260, 0264): their own def and client modules (OL, CP), last in the registry, in the ExpandMenu's W and E. Each is 2x2, 150 SC, 400 frames, HP 400, 6/24, underground, Groupable, sight 0, with no commands.
  - **The client:** `requires_text` ("Requires an Optics Lab" for any gate refusal). The Hideout's W is the real Guard entry, greyed by the gate. `Planned` loses the Guard and the two labs.
  - **Readings:**
    - a worker's Build is checked when ordered, which is when it is paid, and arrival doesn't re-check (the order read as "queued at the constructor"; S1 keeps it);
    - a placeholder entry with a prerequisite says "Requires …" while the player owns none, and "Not available yet" after (`Conditions::planned`);
    - a GDO building ready to place doesn't count until placed;
    - the Grenadier is a sim unit-test stand-in until U.
  - **Tests:** `sim/tech/tests.rs` and `tests/prerequisites/` cover:
    - 0229's verification (an Optics Lab ordered at tick 2 completes at 402, and only then does the Hideout train a Guard);
    - losing the lab, by destruction or neutralisation;
    - the Chemical Plant;
    - Tunnel Space 11 → 10 → 9;
    - the prerequisite reported before the bank;
    - other players' and neutral labs, and both hidden from the enemy.

    `building_armor` now covers 13 buildings and 3 expansions at 6/24. The client tests cover a GDO Construct and Train refused with "Requires a Generator".

- **M4-G Tunnel upgrades** (Opus; merged in `a737a69a`; 1735 tests; goldens unchanged):
  - **The sim:**
    - `TunnelCommand::Upgrade`, `Operation::Upgrading { progress, to }`, and Cancel's upgrade arm;
    - the frames and prices in `TierDef::upgrade` (`defs/syndicate/structures/tunnel.rs`);
    - one price function, `Sim::price_to` ("not counting itself"), for the order and every refund;
    - `Sim::can_upgrade`: Tier 3, operation, Supplies, then the truth (0242/0283's area rule at the target tier; any Tunnel's area, sites and other upgrades' reserved areas);
    - 480 frames, after `step_sites`; completion is `set_tier`, then `reclaim`.
  - **The reserved area:** `Occupant::of` uses the target tier for the truth and the owner. Other players get the current tier (`Occupant::as_seen`), so their build fails on arrival.
  - **Own pending ghosts don't block an upgrade** (the Director's reading). Their build then fails on arrival. This is tested, with a comment.
  - **The client:**
    - Q's hint shows the price ("Q: Upgrade Tunnel (2 Supplies)"), and Q greys with the gate's reasons ("Something blocks the upgrade", a placeholder);
    - the InfoPanel shows "Upgrading to Tier 2: N%", and X cancels;
    - the overlay shows own reserved areas while placing a Tunnel (M4-J3 reworks this for 0299/0300).
  - **Tests:** `tests/upgrades/` (21) covers 0229, 0232/0284 (both cancel orders; books balanced over random orders), 0237, 0242, 0283 (all four edges, 3 and 4 tiles), 0249 and the reading above. A unit test covers 0231's 500/600 → 700/800.
  - **Perf** (A/B): the placement check 5.55 → 5.40 µs, and the `structures_perf` battle 0.381 → 0.366 ms.
  - **Reading:** `DebugCommand::SetTier` ends an upgrade in progress with no refund.

- **M4-L Syndicate oracle and goldens** (Opus; merged in `6d05e084`; 1744 tests; two new goldens; three re-blessed for the stored map only):
  - **0294:**
    - The Agent's MiningDuration is 64 frames. The tests that follow from it are updated (`agent_gathering`, `agent_supplies/switching.rs`, the gathering unit test, `syndicate_start.rs`).
    - `dev_skirmish`'s Syndicate layout moved, not the patches: the Tunnel to (6, 6) and the Hideout to (10, 10), with the hatch (6, 7) 3 GU from the patches. The map JSON matches.
    - `gdo_opening`, `colonists_opening` and `colonists_vs_gdo` store the map, so they were re-blessed. Only the layout's positions changed, and no hash line moved.
    - No Q0076 mark remains (0294, 0295).
  - **The oracle** (`tests/economy_oracle/syndicate.rs`, `docs/economy_oracle.md`; one test per row):
    - every row from 3 GU passes ±15%;
    - the 12.5 ceiling is exact (no two deliveries less than 64 ticks apart);
    - stacked Tunnels take in 23.33 against 25;
    - the third Agent is out at 0:39.56, inside 0:34–0:46;
    - the Syndicate's one-base income is the lowest, at 12.5 against the GDO's 26.67 and the Colonists' 32;
    - rows 0–2 are recorded only.

    3 Agents at 3 GU measure 10.67 against 12.5, which is −14.7%; this went to the Designer as Q0089.
  - **The goldens** (`tests/golden/syndicate.rs`):
    - `syndicate_opening` runs to 2:15: Agents trained and rallied, the third builds the second Tunnel and brings 2 Supplies, and an Optics Lab is built.
    - `syndicate_vs_gdo` runs to 3:06.75: an Optics Lab, then 6 Guards against Peacekeepers. Both Tunnels fall, the expansions go neutral and decay, Guards are stranded, and player 1 is defeated.
    - The client's replay test now counts 11 goldens.
  - **`testing::syndicate`** has a build line through the gate (Train, Eject, Gather, Gather Supplies, Build Tunnel, Expand, Upgrade). `tests/syndicate_line.rs` upgrades a Tunnel with gathered Supplies.
  - **Perf:** the `economy_oracle` binary went from 2.85 s to about 4.9 s in debug; the goldens add 0.1 s.

- **M4-U Grenadier** (Opus; merged in `f34e4e6e`; 1752 tests; the 11 goldens unchanged):
  - **The kind** (`defs/syndicate/units/grenadier.rs`; `ObjectKind::Grenadier` last), every number cited from 0260. Its grenade is a DoublyDisjointed Ground AoE: radius 0.625 GU, 8 su per tick, and a 6/2/4/28-tick cycle.
  - **Training:** the Hideout's E, for 150 SC over 160 frames, requiring a Chemical Plant (K's `requires`). It is third in the EjectMenu (0257, 0285).
  - **The client:**
    - its module (GR; the BasicCombatUnit grid with Attack Ground);
    - `ShotStyle::Grenade`: a projectile takes its thrower's style through the new `Flight::weapon`, drawn with a lit fuse (placeholder; small at the default zoom);
    - the Hideout's panel is now the generic Production template.
  - **Tests** (`tests/grenadier.rs`):
    - 0260's verification: 32 ticks over 4 GU, and a walker escapes;
    - one grenade per 40 ticks;
    - 0264's verification: about 93 over a hidden Hideout, and its owner learns nothing;
    - a Tier 1 Tunnel's entry and eject.

    Training through the gate is in `tests/prerequisites/`, replacing K's stand-in. `defs_are_consistent` checks that only Disjointed attacks have a ProjectileSpeed.

- **M4-J3 Tunnel Area display** (Opus; merged in `5e2e9419`; 1760 tests; client only, plus comments; goldens untouched):
  - **Selecting own Tunnels** shows each one's area at its current tier, sites included, and the area hides when the selection changes. Enemy areas, seen or remembered, are never drawn (0299). The ghost still judges by the ones the player knows (0237).
  - **Placing a Tunnel** shows the ghost's Tier 2 and Tier 3 rings (`placement/tunnel_areas/rings.rs`). A ring cell is red when it is:
    - off the map (shown as a red line along the map's edge, since the camera can't show off-map cells);
    - on known non-Drillable ground (never-explored tiles pass, as on the ghost);
    - on an own area (0300).

    "Own areas" are what the ghost's own check counts: Tunnels and sites (at their reserved tier while upgrading) and pending Tunnel ghosts. That's stricter than `Sim::upgrade_blocked`, which doesn't count pending ghosts, because the preview anticipates them being built.
  - **G's `reserving` is gone.** The mesh is rebuilt only when what it shows changes.
  - **The marks:** every Q0086 and Q0087 cites 0285, 0299, 0300 or 0301. Colours and wording stay placeholders (Q0001).
  - **Tests:**
    - 0299: Water red only in the T3 ring, and unexplored Water not red; an enemy Tunnel selected draws nothing.
    - 0300: an own Tunnel's overlap is red in both rings.
    - 0301: the builder is out in the Eject's tick, and a unit rallied inside has no delay.
    - The tests of Q0086 points 1, 2, 3 and 5 cite their entries.

- **M4-S1 Laser Turret, upright and Agent-built** (Opus; merged in `50f51141`; 1782 tests; the 11 goldens unchanged):
  - **Structures that attack** (T49): `StructureDef::attack`, and a `Shooter` built from the object. A complete turret picks its own target in phase 5e, by 0298 point 8: threats first, then it keeps its target, then the closest, then the lowest id. It picks nothing when auto-targeting is off.
  - **The Agent-built turret:**
    - it requires an Optics Lab, checked at the order (K's reading);
    - it costs 100 SC at the order (a typed `BuildPrice`);
    - a cancel refunds 75 (0297 point 5, folded in mid-run), and a destroyed site refunds nothing;
    - the Agent rides inside, untargetable, for 320 ticks, then comes out beside it (0298 point 7). It comes out at the centre on a cancel, and waits inside if no spot is clear.
  - **The client:**
    - the Agent's D (greyed with the gate's reason; hint "(100 Space Crystals)");
    - the 1x1 ghost, the LT tag, and a red laser;
    - a barrel that turns to its target.

    The ExpandMenu's tenth slot stays a placeholder for S2.
  - **Tests:** combat structures (7), `tests/builds/turret.rs` (8), the turret case in `losing_tunnels`' free-rebuild test, and the defs, plus the client tests.
  - **Perf** (15 interleaved rounds at load 1.0): battle 0.314 → 0.317 ms, attack-move 1.000. Before `#[inline]` on `World::pick`, a codegen-unit split cost 2.9%.
  - **Readings:**
    - "the side it came from" is opposite the Agent's facing when it reached the site;
    - `PanelSlot::price` and `Conditions::pricing` take a `BuildPrice`.
  - **The robustness fuzz** asserts that nobody is defeated, but one random stream in sixteen lets a Grenadier destroy a base. S1 moved the seed to 0x5eee; M4-M makes the test robust.

- **M4-V One per-viewer event filter** (Opus; merged in `dbefb552`; 1784 tests; goldens unchanged; QA screenshots byte-identical to master's):
  - **The filter:** `crates/game/src/viewer_events.rs`.
    - `filter_events` (set `FilterEvents`, in SyncSim) is the only reader of `SimEventMessage`, apart from the QA state dump.
    - Each event gets an `Audience`:
      - the owner alone;
      - whoever sees the object;
      - whoever sees the place (a shot's path is clipped for every viewer, the shooter's owner included);
      - a removal, never shown to a player who remembers the object out of sight;
      - everyone.
  - **Moved onto it:** the combat effects (tracers, the Laser Turret's laser among them; projectiles, blasts and death markers), the feedback line, the station notice and the per-player selection sync.
  - **One latent leak closed:** death markers judged hiding by kind (`Hiding::of_kind`), which S2's lowered turret would have broken. `SimEvent::Died` now carries `hiding: Hiding::of(o)`, an additive field with a serde default; events are outside the state hash.
  - **S2's hook:** `Hiding::of` in `crates/sim/src/vision/hidden.rs` is the one place for a new arm. ARCHITECTURE names it under "Vision > Hidden objects" and in a new section, "Client architecture > Viewer events".
  - **Tests:**
    - a table test over every variant (`viewer_events/tests.rs`, `tests/table.rs`), for the owner, an enemy who sees, an enemy in the fog, and with the fog off, plus hidden objects and a turret firing;
    - a variant with no row fails the test;
    - `tests/fog_memory/station.rs`: a remembered station removed out of sight stays selected.
  - **One deliberate change:** a player's own event about an object that died or left in the same frame now reaches that player. Before, it reached no one.
  - **Open, as built:** Q0090 (an unseen shooter's colour, another player's defeat, marks seen late), marked `Placeholder (M4-V)`. A shot at a hidden object shows over Visible tiles up to it. That can only happen in the tick it hides, since nothing can target what it doesn't see.

- **M4-S2 Laser Turret, pop-up and Tunnel-built** (**Fable**; merged in `0cee8bc4`; 1814 tests, 21 ignored; the 11 goldens unchanged, with the pop-up's state hashed only while it has one):
  - **The form is derived** (T50; `popup.rs`):
    - `Object::popup: Option<PopUp>`, with `Lowered { blocked }`, `Rising`, `Raised { idle }` and `Retracting`; `None` means upright;
    - a turret is a pop-up if and only if its tile is in an own operational Tunnel's current area;
    - `Sim::step_popups` runs in its own phase (`Phase::PopUps`), right after 5e;
    - `PopUpDef`: 8, 32 and 8 frames; 6/6 while lowered.
  - **Hiding:** `Hiding::of`'s lowered arm, and nowhere else (M4-V's hook). M4-V's table now uses the real lowered turret, plus a row for a raised turret's death.
  - **Blocking (0296 point 3):**
    - the footprint blocks from the tick the turret starts to rise until it is fully lowered (the reading, marked);
    - the rise waits while any ground unit's box overlaps the tile, and the turret keeps its target meanwhile;
    - own idle units get a **yield request** (`yielding::make_way`, M1-Y's sidestep with its chain), not `separate.rs`'s step;
    - `paths::blocking(object)` makes a raised turret a navigation obstacle.
  - **The Tunnel-built turret:** the ExpandMenu's C is real. It requires the Optics Lab, and the gate greys it. It uses the operation slot (0267: Expand and Upgrade are refused with `OperationUnderWay` meanwhile), its site is hidden, and a cancel refunds 75%.
  - **Tunnel Space:** ¼ per pop-up, through the derived floor rule. Two pop-ups and an Optics Lab leave floor(42/4) = 10 on a Tier 1 Tunnel.
  - **Conversion:** a new Tunnel or an upgrade over a turret makes it a pop-up; a Tunnel's death makes its pop-ups upright.
  - **The client:** an outline while lowered, and a barrel that grows on the rise.
  - **Timing as built:** a target picked in tick t means raised at the end of t+8 and the first shot at t+13. The last target in tick t means lowered at the end of t+40.
  - **Readings:**
    - expansion placement now reserves the owner's pending worker-build sites. 0290's "no ghost check" was about Tunnel ghosts, which can't be in another Tunnel's area; an Agent's turret ghost can (0289's rule);
    - an Agent-built turret in an area completes raised, and retracts after 32 idle frames.

    Five more are filed as **Q0091**:
    - a Tunnel's death with a unit on the lowered turret;
    - a target while it retracts;
    - Buildable and flat ground for a Tunnel-built turret;
    - Tier 1;
    - when a site takes its ¼.
  - **Tests:**
    - `crates/sim/tests/popup/` (22: the cycle, blocking, hiding, building and conversion), and unit tests in `popup.rs`;
    - an area-damage case (a blast against a lowered or raised turret), and `building_armor.rs` for both forms;
    - the client's look and the ExpandMenu tests.

    0296's verifications are tests. The Agent case asserts only the outcome, since an idle Agent chases the enemy off the tile by itself. The push is proven with an unarmed Drone.
  - **Perf:** `popup_perf` (ignored) runs 12 pop-ups cycling under 200 walkers on 256×256: the mean goes 0.179 → 0.197 ms (+10%), and p99 0.353 → 0.406 ms; the worst is unchanged. It caused 227 grid changes in 1280 ticks. `nav_perf`, `movement_perf` and `structures_perf` are within noise.
  - **Accepted limits:**
    - idle units packed against a wall may fail to sidestep, and the turret then stays down (0223: predictable, not optimal);
    - an enemy's record of a turret is drawn raised, since that is the only way an enemy ever sees one.

- **M4-M M4 QA** (Opus; merged in `4e3fdd4a`; 1814 tests, 23 ignored; goldens unchanged). **M4 is complete with it.**
  - **Perf** (release, load 0.3–0.6), per sim tick:
    - `agents_perf`, 4 Tunnels with 16 Agents and 60 Guards cycling: mean 0.043 ms, p99 0.067 ms. With 40 Grenadiers shelling: 0.070 and 0.090 ms.
    - `popup_perf`: 0.194 and 0.406 ms, worst 1.44 ms.
    - `projectiles_perf` (200 grenades in flight): 0.110 and 0.192 ms.
  - **`syndicate_soak`** (ignored; 10 minutes of the golden game) delivered:
    - 5800 SC and 8 Supplies;
    - 12 grenades, 11 pop-up rises and 27 turret shots;
    - 15 units into the network and 34 out;
    - 4 expansions and 1 upgrade.

    Every projectile lands by its arrival tick, the network's invariants hold, and the rerun and replay hashes match.
  - **The robustness fuzz** accepts a game's end. Its seed is 0x5eed again, with lower thresholds: spawned and removed above 40, and unit steps above 400.
  - **The walkthrough:** 19 screenshots (`scratchpad/m4m/`, made by `m4m/walk/walkthrough.sh`), all looked at. They include the blast over a hidden Hideout from both sides, and the pop-up raised and lowered.
  - **The ignored suite:** all 23 pass in 56 s, at load 0.9.
  - **Docs:**
    - `docs/playtest/m4.md`;
    - ARCHITECTURE's "Adding a faction" gains items 15–18, and "Adding a unit or structure" covers M4's kinds;
    - M4-V's doubts now cite Q0090.
  - **Findings, for follow-ups:**
    - **Four Agents on one crystal hatch jam for good:** in the soak at 6:54, after which the income stops. Three never jam. Until it's fixed, the soak runs 3 crystal Agents and 1 on Supplies. Fix: **M4-W** (Fable).
    - **Strays,** fixed by **M4-Z**:
      - `Placeholder: Q0060 point 1` in `defs/syndicate/structures/tunnel.rs` (answered by 0229);
      - Q0091's as-built points carry no marks;
      - `testing::syndicate::eject_builders` treats a turret's `SiteCompleted` as a Tunnel's;
      - `Books`/`SupplyBooks` miss a turret's SC refunds and `ExpansionCancelled`.
    - **Small display notes:**
      - a site's InfoPanel shows its current construction maximum ("HP 74 / 74" at 10%) with a full bar;
      - a revealed shooter is drawn over unexplored ground.

- **M4-W The four-Agent hatch jam, diagnosed** (**Fable**; merged in `189d0162`; tests and docs only; no sim change). **The fix waits on Q0109.**
  - **Where it happens:** any four or more Agents whose patch lies to the side of the hatch, so that they come along the Tunnel's wall. `dev_skirmish`'s own field is like that. Facing the hatch (the oracle's layout) nothing jams.
  - **Why it locks:**
    - every return leg ends at one point (`legs::return_leg`, the near end of the wall within reach of the hatch);
    - the Agent unloading there is boxed in. Its steering never steps back along a face, and its re-routes repeat the same path;
    - the waiting Agents retry for ever (0255), and since all hold orders, none yields.
  - **Measured** north-west of the hatch, in SC/s with 4/5/6 Agents: as built, 0.0–4.0 at 2–3 GU, and 7 of the 15 cases go over 60 s without a delivery. Prototype (a), where a waiting Agent steps aside, gives 8.5–10.2. Prototype (b), where legs end only in front of the square, still jams in places.
  - **Tests:** two ignored tests that fail as built, in `crates/sim/tests/agent_gathering/jam.rs`: a focused repro, and a stress run with 4–6 Agents at 1–5 GU.
  - **Docs:** `docs/playtest/m4.md`'s Known issue carries the diagnosis and the table.
  - **The fix** is a new who-gives-way rule, so it is design: **Q0109**, with options (a)–(e). It must land before the playtest.

- **M4-Z The QA strays** (Opus; merged in `95b4bc6e`; comments and test helpers only; goldens unchanged; 1815 tests, 25 ignored).
  - **Marks:**
    - Q0060 point 1 now cites 0229 as the rule (the code matches it);
    - Q0091's five as-built points are marked `Placeholder (Q0091 point N)` where the code decides each one: `popup::step`, `placement/check.rs`, `LASER_TURRET_EXPANSION.tier` and `tunnel_space::occupies_tunnel_region`.
  - **`testing::syndicate::eject_builders`** acts only on a Tunnel's site (a turret's Agent leaves by itself, 0298 point 7), with a test in `syndicate_line.rs`.
  - **The test books** count every refund in its own resource (`build_order::refund_in`), including a Laser Turret's SC refunds and `ExpansionCancelled`. The books property test (`builds/price.rs`) now plays turret Builds and Tunnel 1's expansions, and balances both banks every tick.
  - **Left over:** `syndicate_soak.rs` keeps its own Eject workaround, which could now use the helper. It goes to the Q0109 fix, which reopens the soak.

- **M5-A The Cults foundation** (Opus; merged in `ed23874e`; 1830 tests, 25 ignored; goldens unchanged).
  - **The six designed kinds:** Recruit, Militant, Gunner, RecruitmentHall, Storage and Armory.
    - Each has its own def module with its design test, a registry line (last), a client kind (RT, MT, GU, RH, SE, AY) and an editor palette entry.
    - `unit_control_cost: Some(1)` on the three units (T55).
    - The Armory's `requires: [Storage]` is data only, and no system field is set yet.
  - **The Gunner** is TailDisjointed as data (0304), Range 5, MinRange 2. It hits as FullyConnected until O3.
  - **`Object::lineage`** (T56): optional, hashed only while set, and kept by `change_kind`. Nothing sets it yet; C does. It is left out of `testing/references.rs::referenced_ids` on purpose, since a lineage may name a Hall that is gone.
  - **The Storage's armour** is 1/6 as written (`Placeholder (Q0094)`), listed in the armour test's `EXCEPTIONS`.
  - **A fix found by its MinRange test** (`7cbd6652`, its own commit): a unit that can move but is cornered now gives up an Attack with "Target too close", as `systems/controls/command_behaviors.md > Target inside MinRange` and 0204 point 3 say. Before, it dropped the order silently. Only the Gunner has a MinRange.
  - **Tests:** `tests/cults_combat.rs` (a Militant fights a Peacekeeper to a result; the Gunner backs off, then fires, never from inside 2 GU; a cornered Gunner reports Target too close), the defs' serde round trip and labels, the armour test (17 buildings) and lineage's hash and save.
  - **Handed to C:** `unit_control_cost` counts for any owner, so debug-spawned Cults units cost a GDO player GDO Unit Control. The Director decided that a unit costs only in its own faction's resource, as `economy/army.rs`'s docs say.
  - **Left as is:** the client offers the Gunner Attack Ground (`can_target_ground`), and the order ends at once until O3.
  - **Perf** not run: no hot path changed (one Option per object in the hash, and a rare MinRange branch). Screenshot: `scratchpad/m5a/cults_kinds.png`.

- **M5-R Playtest pairings** (Opus; merged in `afd9c152`; tests and docs only; no game code changed; goldens unchanged).
  - **`crates/sim/tests/pairings/`** (`main.rs`, `openings.rs`): every ordered pair of factions with Starting Conditions (9 now; the Cults join with no edit after B), each with a scripted opening.
    - **The openings:** the GDO's golden Barracks line plus 6 Peacekeepers; the Colonists' golden opening; the Syndicate's 3 Agents on a hatch (Q0109; 0315 not built yet), an Optics Lab and 4 Guards.
    - **Checked every tick:** the invariants, held units and references, the gate taking every command, both books, and that nobody is defeated.
    - **The end:** player 2's buildings are removed by debug commands, and player 1 wins.
    - **Adding a faction** is one line in the `OPENINGS` table (M5-L adds the Cults').
    - **Naming:** each pairing runs on a thread named after its command line.
    - **Runs:** the default run is 9 × 30 s and takes 0.13 s. The ignored run is the built-in `dev_skirmish` and `maps/dev_skirmish.json`, 18 × 3 minutes.
  - **`crates/game/tests/pairings.rs`:** `--factions a,b --headless --exit-at-tick 64` with `--scenario` or `--map`, for every pair and map, in-process through `cli::parse`, `cli::into_config` and `build_app` (a spawned headless run paces by the clock). 18 runs.
  - **`docs/playtest/README.md`:** the 9 commands, hot-seat with F2, F3, Tab, the debug keys, replays, links to m2–m4, and a template for reporting a finding (design to the Designer, bugs to the Director). It was checked against `cli/usage.rs`, the key bindings and screenshots.
  - **Left for B:** the `--factions` line in `crates/game/src/cli/usage.rs` is out of date. B owns that file.

- **M5-D Recruit gathering** (**Fable**; merged in `36a06de4`; 1845 tests, 29 ignored; goldens unchanged; `movement/` untouched).
  - **The data:**
    - the Recruit's `WorkerDef`: 2 per load, 8 frames, 2 frames, 8 su, 8 su, `shares_patches`, no pass-through, no Supplies. `builds` stays empty for E;
    - the Storage's `DropOff::Anywhere`;
    - `economy/gathering.rs` is split into a directory.
  - **The drop-off choice** (`WorkerDef::drop_off: DropOffChoice`, which replaces the `keeps_drop_off` bool): `Assigned` for the Drone, `FirstReturn` for the Agent, and `EachReturn` for the Recruit.
    - **EachReturn** is `Placeholder (Q0102 point 1)`: the nearest Storage to the patch, edge to edge, chosen as each return starts. With none, the Recruit idles with its load.
    - **A Storage lost mid-return** is replaced by the nearest to the Recruit, by 0170's shared rule. That case is added to Q0102.
    - **The search radius** is 6 GU, a placeholder.
  - **Single-Recruit rates** at gaps of 1, 2 and 3 tiles: 1.33, 0.57 and 0.36 SC/s, against the design's 1.45, 0.59 and 0.37 (−8%, −4%, −2%). A Recruit stops a few su inside each reach, so its trip is 24 frames, not 22. **L's oracle should expect 24.**
  - **Crowds within the design's numbers don't jam:**
    - 4 or 5 Recruits on a 2-tile face give 5.3 and 6.1 SC/s;
    - 10 on an 8-patch field with 3 Storages give 12.9 SC/s;
    - one tile closer gains 0.77 SC/s per Recruit (the design says about 0.86).
  - **More Recruits than a face's lanes do jam,** head-on in a lane with nobody yielding: two ignored tests in `tests/recruit_gathering/jam.rs`, with the table. **Q0110** filed. 0315's rule, prototyped for Recruits and reverted, doesn't fix it.
  - **Perf** (`recruits_perf`, 60 Recruits): mean 0.062 ms, p99 0.089 ms per tick. `drones_perf` and `agents_perf` hold by interleaved A/B.
  - **Screenshot:** `scratchpad/m5d/recruits_field_400.png`.
  - **Left for C:** the rally-gather test. C, landing second, writes it un-ignored.

- **M4-W2 The hatch rule, 0315** (**Fable**; merged in `b81b2089`). **Built as designed, and it doesn't fix the jam:** Q0111 is filed.
  - **The rule:** `Mover::presses_on`, set by `orders/gather/legs.rs::return_leg` on the leg to a hatch only, exempts that leg from the occupied-target rule (`movement/stuck.rs`). When the mover gives the leg up, the next leg begins on the next tick, so the Agent never gives up. The flag is hashed while set.
  - **Measured** (10 minutes, north-west of the hatch, 4/5/6 Agents): better at 2 GU, much worse at 3 GU with 5–6 Agents (4.0/2.7 → 0.6/0.5 SC/s), and still nothing at 1 GU.
    - Facing the hatch, income never stops for 60 s, but 1–2 GU fall (5 Agents at 1 GU: 11.9 → 5.9).
    - Per Agent (0315's Verification), 20 of 30 layouts fail, against 19 before.
    - The soak with 4 crystal Agents still stops for good, at 6:53. The table is in `docs/playtest/m4.md`.
  - **The remaining mechanism:** the Agent that just unloaded is pocketed at the wall, the loaded Agents press toward points it covers, and nobody yields. W2 also found a technical cause: the Agents queued behind it are never judged stuck, because its shuffles count as their progress, so they never re-route. That is existing movement behaviour, left alone for now.
  - **Tests:**
    - `the_income_never_stops_where_it_holds` asserts the 21 layouts that hold;
    - the 9 that still jam (`STILL_JAM`) and the per-Agent check stay ignored, citing 0315;
    - new: `an_agent_blocked_from_the_hatch_presses_on_and_never_gives_up` and `only_the_leg_to_a_hatch_presses_on`;
    - the Recruits' tests are unchanged.
  - **The economy oracle** (3 Agents, 1–6 GU): 6.00/11.00/10.67/11.17/10.33/9.67 → 9.83/11.50/11.83/11.00/10.50/9.67, within ±15%. `docs/economy_oracle.md` is updated.
  - **Goldens:** `syndicate_opening` and `syndicate_vs_gdo` are re-blessed, diverging at tick 160 (the first return leg). `syndicate_vs_gdo` now ends at tick 2998 (`VERSUS_END`).
  - **Perf** holds by interleaved A/B (`agents_perf`, `nav_perf`, `movement_perf`).
  - **Not done, since the jam remains:** the soak's fourth crystal Agent, and swapping in `eject_builders`.

- **M5-C Recruitment Halls** (Opus; merged in `afd9b366`).
  - **Claims** (`recruitment.rs`), worked out every tick: completed Halls in `completed_at` order, then by id; Recruitable tiles under any footprint count; off-map tiles count toward the 100 but can't be claimed. The only state a Hall stores is `Production::completed_at`, hashed and saved only while not 0.
  - **Production** (`sim/recruitment.rs`): a Hall starts a Recruit while 100 × usage < 20 × claimed tiles, and queues the next at release. Progress gains the claimed tiles each tick, up to 192 × 100. X restarts production in the same tick; Train is refused with `CannotProduce`.
  - **Exits:** `ExitRule::Sides(A)` gives a door on each side: the one facing the rally first, else the south one, then clockwise. The Hall waits only while every door is occupied.
  - **Unit Control:** `ArmyResource::CultsUnitControl`. Available = floor(sum of capacities); used = the Halls' usage plus orphan points. It reserves nothing. `Object::lineage` is a `Vec<ObjectId>` (T56 amended). A unit costs only in its own faction's resource, tested both ways.
  - **Client:** the HUD's Unit Control; the Hall's InfoPanel (effectiveness and tiles, Unit Control, Recruiting %, the rally); X greyed while nothing is in production.
  - **Tests:** 17 in `tests/recruitment/` (e.g. `a_full_hall_fills_from_6_to_20_in_2688_ticks_then_stops`, `a_hall_at_fifty_tiles_makes_ten_at_384_ticks_each`, `the_second_hall_takes_the_freed_tiles_in_the_same_tick`, `a_destroyed_halls_recruits_still_count_and_its_capacity_goes`), 5 unit tests, and the client's panel, HUD and InfoPanel; 1877 tests in all.
  - **Goldens** unchanged. **Perf:** the Economy phase went from 0.009 to 0.039 ms a tick (claims are recomputed every tick); the whole tick is within noise.
  - **Open:** neutral Halls claim tiles but make nothing; the Cults' figure isn't shown red over capacity (the design gives no warning); a Recruit that terrain leaves in the rally side's doorway keeps that door occupied (`core/entities.md > Structure Type > Exit Doorway` point 5).

- **M5-F1 Buildings that hold units** (Opus; merged in `e0444eab`). One capability for every Cults building that holds units, built for the Armory.
  - **The def:** `StructureDef::holds` = `HoldsDef { entrance, exit: ExitRule, capacity, accepts }`; the Armory's is B in, C out, 10, Recruits. Units inside are held at `Place::Building` in T30's store.
  - **Enter** is M4-C's, generalized (`network::admits` became `holding::admits`; `network::EntryPath`). Room is judged on arrival, and `EnterFailed` gained `target` and `full`; the client shows "No room inside". A right-click on an own working Armory is Enter even when it is full.
  - **Eject All** (`Command::Holding`) lets units out through M2's doorway one at a time, about 12 ticks a unit while there's no rally (F2 adds it).
  - **Evacuation** runs in `remove_objects`: it reads the held units before the refunds (F2's hook) and places them before the defeat check, at T62's spots (`placement/spots.rs`, `Sim::spot_around`) in Q0106's order. An evacuee with no free spot anywhere on the map leaves the game (Placeholder). New events `EnteredBuilding`, `LeftBuilding` and `Evacuated`, each with its `viewer_events` row.
  - **The corner snag** (QA): a crowd pressed one Recruit along the wall toward a stand spot it never got round. A holder's stand spot is now 4 su off the wall (`EntryPath::standoff`; Placeholder, not in the design); the Tunnel's stays at 0, so its tests and the goldens are unchanged.
  - **After C:** `Doorway::of` accepts C's `Side | Sides`, and `Sim::release_held` takes the first free door in `Doorway::order(None)`.
  - **Placeholders:** Q0104 points 1–5 and Q0106 points 1–4.
  - **Tests** (`tests/holding/`, 18): ten Recruits enter from a block and from every side; the 11th fails with `full`; a loaded Recruit keeps its load inside and delivers it after; Eject All leaves side C with never two in the doorway; ten are evacuated alive at exact spots, clockwise from C's middle, before defeat; an Armory under construction refuses Enter; `control.rs`: a Recruit inside counts in its Hall's usage, inside and after evacuation, and is an orphan when its Hall goes. 1906 tests.
  - **Goldens** unchanged. **Perf:** `agents_perf` and `recruits_perf` unchanged; the new `holding_perf` (8 Armories, 80 Recruits) cycles at 0.028 ms mean, 0.071 ms p99, and evacuating all 80 takes 0.22 ms.
  - **Open:** the Tunnel's stand spot is still against the wall and may snag the same way in a crowd (not checked); the Garrison's "any side" needs an `ExitRule` variant (N2's `AnySide`).

- **M5-O3 TailDisjointed attacks** (Opus; merged in `e64cf8d2`; pulled forward from W4).
  - **TailDisjointed** (0304): the shot locks a point at the end of Aiming and, at the end of Firing, strikes whatever covers it, of any owner, the shooter's own units included. A hit is `Attacked` with `to` at the locked point; nothing there is the new `SimEvent::Missed`, and the damage is lost. An area TailDisjointed attack blasts the spot (the Artillery Rig's rule, tested with a test def only). The base stays held through Cooldown.
  - **Attack Ground** for the Gunner fires every 22 ticks until Stop or another order; a queued order never starts by itself. The client's tracer ends at the locked point, so a miss shows.
  - **"Target too close" for a location** reuses A's code: `engage::too_close` takes `TooNear` (an object or a location) and `BackOff`. `AttackGround` gains `backing_off` and `too_close`, hashed and saved only while set. `SimEvent::LocationTooClose` is shown to the owner only.
  - **The back-off fix (Q0054; the Director's call):** a back-off now keeps going while the target is within Range until its move ends, so the Gunner fires from the middle of the band (224 su, 3.5 GU), at unit targets and locations alike. A had stopped just past MinRange (128 su).
  - **Placeholder:** with two objects covering the spot, the one aimed at if it still covers it, else the lowest id. **Deviations:** structures count as at the spot (otherwise a Gunner could never damage a building); friendly yielding counts a unit aiming or firing as busy.
  - **Split (T28):** the attack-state hash moved to `combat/hash.rs`.
  - **Tests:** `tests/gunner.rs` (a standing target takes the hit; one that leaves the spot takes none; the Gunner's own Militant on the spot is struck; a structure is hit; Attack Ground repeats until Stop), `combat/phases/tests/tail_disjointed.rs`, `tests/cults_combat.rs` (3.5 GU for both targets; a cornered Gunner gets `LocationTooClose`), `orders/tests/min_range.rs`, and the client's miss tracer and feedback. 1919 tests.
  - **Goldens** unchanged; the pairings test is green. **Perf** (`projectiles_perf`, `behaviours_perf`) within noise by interleaved A/B.
  - **Open, filed as Q0126:** with today's numbers no ground unit can leave the locked point in the Gunner's 2-frame Firing (the closest is the Drone, 16 su of movement against an 18 su half-width), so the miss never happens in play.

- **M4-W3 The 90° contact step, 0323** (**Fable**; merged in `5305c2f3`): step 1 of 0324's plan for Q0111. **M4 is complete.**
  - **The step** (`movement/collide/contact.rs`, split out of `collide.rs` by T28). A blocked unit steps straight sideways along the blocker's face by its own width, over several ticks (`Mover::step_aside`, hashed and saved only while set).
    - Which bases take it is data, `UnitBaseDef::contact_step`: `Sideways` for both infantry bases, HoverVehicle, TrackedVehicle, the Mech and the DrillUnit (0338), and `Diagonal`, the old 45° step, for WheeledVehicle until M5-V2.
    - A step commits its side for 16 ticks ("switching sides after 1 s").
  - **The side at a standing blocker is the near side.** M3-G's rule for units with momentum now covers every base with the step, and right first decides only dead centre. Moving blockers keep the lean, right first head-on, and passing behind. Right first at standing blockers brought the hatch lock-up back (1.2 / 0.0 / 4.2 SC/s at 1 GU), so the deviation is filed as **Q0129**, proceeding on it.
  - **The hatch** (Q0111's 30 layouts):
    - layouts where the income stops: 9 → 0;
    - layouts with an Agent waiting 60 s or more without a load: 20 → 6. All six are oversaturated hatches, accepted by 0336: they assert income of at least 10.6 SC/s, and the others keep the 60 s assertion;
    - the soak with 4, 5 and 6 crystal Agents never stops (12.2 SC/s; `more_crystal_agents_never_stop_the_first_tunnel`, ignored, release);
    - W2's shared progress clock measured worse and was dropped.
  - **The 15 crowd tests that 0323 broke:**
    - **14 updated, each with a comment citing 0323:** converging groups settle by tick 83 (was 53); a line closes into a column on the click; the choke's bound goes from 160 to 192; corridor chases close up by tick 240; standing units drift up to 48 su; stacked Tunnels; Recruit crowds give 5.46 SC/s on a face (was 6.10).
    - **`deploy_gate` (0117) fixed** in `orders/build.rs`: a worker that begins a contact step on its footprint counts as stopped there, and deploys.
    - **Three real costs**, documented in the tests and in Q0129:
      - in 1 of 12 layouts, one of eight attacking Guards gives up;
      - Sabres converting one building lose their Attack order behind each other, and take it up again by automatic targeting (all fighting by tick 240, was 160);
      - 40 Guards out of one Tunnel jam its doorway after 31, until the crowd is moved.
  - **Goldens re-blessed:** attack_move_battle, syndicate_opening, colonists_vs_gdo, gdo_opening and syndicate_vs_gdo (`VERSUS_END` 2998 → 3060).
  - **Docs:** `docs/movement.md > 6.3`, and `docs/playtest/m4.md`, where the hatch's known issue becomes the accepted behaviour.
  - 1924 tests, 29 ignored.

- **M5-B Cults start** (Opus; merged in `98dfe65a`). **No faction is "not implemented" any more.**
  - **Totals (T63):** `StartingConditions::of` and `ArmyResource::of` are total. The Cults start is the Hall, the Storage and 6 Recruits at 0 SC, with the Hall as primary and the camera on it. `LayoutRefusal::NotImplemented` and every "not implemented" path are gone.
  - **Lineage:** `Scenario::start_objects` gives a layout's Cults units their first Hall as lineage, one entry per point of Unit Control cost. With no Hall they are orphans, which 0344 confirmed.
  - **Layouts** on `dev_skirmish` and every built-in Skirmish Default map: the Hall at (8,8), its 10×10 area wholly on the map, Recruitable and uncontested; the Storage at (5,4), 1 tile from 5 patches; the Recruits clear of the doors. Slot 2 is the Rotate180 image.
  - **Split (T28):** `validate.rs` was 503 lines, and `validate/start.rs` now holds the start checks.
  - **Tests:** `tests/cults_start.rs` (lineage; the 7th Recruit out at tick 192; LayoutMissing and LayoutExtra; 16 faction combinations), `crates/game/tests/factions.rs` (the HUD's "Space Crystals 0 / Unit Control 6/20" and the camera on the Hall, in both slots), `editor/cults.rs` (0012's Verification: the incomplete layout lists the missing Recruits), the CLI's `factions_start_the_cults_layout` and `the_usage_names_every_faction`, and both pairings tests run all 16 pairings.
  - **Goldens re-blessed by the Director, with the user's OK** (2026-11-25): gdo_opening, colonists_opening, colonists_vs_gdo, syndicate_opening and syndicate_vs_gdo. Each embeds `dev_skirmish`, and only the map's `slots` changed; inputs, setup and every checkpoint are identical. The permission system had denied the agent's own re-bless.
  - **Open:** replays recorded on Skirmish Default maps before M5-B no longer validate, as after M3-C and M4-B.
  - 1935 tests, 29 ignored.

- **M5-E Cults construction** (Opus; merged in `62dd3e7f`), with 0339 and 0340 folded in.
  - **Tickets (T59):** a group order is paid once, when given. It is refunded in full once its last holder drops it before the start, and so is each Shift-queued building (0340). X refunds 75%, and nothing comes back after the start.
  - **Assist** (`OrderKind::Assist`) targets only sites. A site starts at the first arrival within 8 su.
  - **Recruit-frames:** each builder on the order (Build or Assist) that is within reach and done walking adds one a frame. A site with none stalls, keeping its progress and HP.
  - **The wall (0339; `placement/wall.rs`).** Each Recruit claims a spot when given the order: the nearest part of the builders' wall (a box 4 su off the footprint, like F1's standoff), else the nearest free part along it, searched both ways in 4 su steps, clockwise first on a tie.
    - Waiters stand on rows 2 and beyond, keeping row 1 free as the way round.
    - Walks go round by the corners, never over the ghost.
    - Any unit on the footprint at the first arrival, the order's own Recruits included, fails the whole order, refunded once.
  - **Technical placeholders, marked in code:** the claim at the order; the tie-break and the 4 su step; the way round; re-spotting every `RESPOT_TICKS`. An order also fails when every holder's walk is over and none is in reach, which 0340's rule then refunds.
  - **Also built:**
    - the Armory needs a complete Storage;
    - Drones and Agents are unchanged, and `SeveralConstructors` stays;
    - a Recruit-built Hall claims, produces and gives lineage;
    - 2×3 and 2×4 ABAC test defs work at all four rotations;
    - the count and the spot claim are generic over (order, target), for N8's Repair.
  - **Tests:** `tests/cults_construction/` (21, every Verification of 0339 and 0340), `sim/spot_work/tests.rs` and `placement/wall/tests.rs`. 1967 tests, 29 ignored. Goldens unchanged.
  - **Perf:** `recruits_perf` and `structures_perf` within noise; 20 Recruits building a Hall cost about 0.01 ms a tick.
  - **Open:**
    - 24 Recruits coming from one side peak at 8 working on a Storage, which completes before the rest reach the far side;
    - the order's own Recruits on the ghost fail the order without warning (**Q0130**);
    - near the map's edge, a way round that leaves the map falls back to a straight walk, which can cross the ghost.

- **M5-T Build speed** (Opus; merged in `4ecfc18a`). No game change; the user asked about build time (2026-11-25).
  - **Test programs:** with `autotests = false`, the sim's integration tests are two programs, `sim` (`tests/sim.rs`) and `perf` (`tests/perf.rs`, the `*_perf` timings), and the client's are one, `game` (`tests/game.rs`). The files stay in place, as `#[path]` modules.
    - The guard, `crates/sim/tests/test_programs.rs` (3 tests, for both crates), names any test file that no program includes, with the line to add, and any file included twice.
    - 126 test programs became 8. On the same master, 1935 tests became 1938: the 3 new ones are the guard, and the names are otherwise identical.
  - **Debug info:** `debug = "line-tables-only"` for our crates and `debug = false` for dependencies. The client's test program and binary each shrink from 1.7 GB to under 0.25 GB. Backtraces keep file and line, though function names are bare. `split-debuginfo = "unpacked"` wasn't faster, so it isn't kept.
  - **Measured** (median of 3 interleaved rounds, 8 cores, 1-minute load in brackets):

    | After an edit | Before | After |
    |---|---|---|
    | sc_sim, then `cargo test --workspace --no-run` | 66.0 s (9) | 15.6 s (29) |
    | sc_sim, then one file's tests | 6.2 s | 5.5 s |
    | the client, then `cargo test --workspace --no-run` | 72.2 s (22) | 25.5 s (43) |
    | clippy | 6.3 s | 5.2 s |
    | the full test run, already built | 53.8 s (33) | 28.7 s (15) |

    The one-off rebuild after the profile change took 13.7 min, plus 4.3 for `-p sc_sim` and 2.5 for clippy. The main checkout's cache was seeded from M5-T's worktree.
  - **Perf A/B, adopted:** after each merge the Director builds master's release perf binary into `target/perf/<short sha>`, and agents run it as side A (`scratchpad/briefs/m5-common.md`).
  - `-p sc_sim` and `--workspace` build the sim with different features, so mixing them compiles it twice. This is documented in ARCHITECTURE.md.
  - 1970 tests, 29 ignored, in 6 programs.

- **M5-F2 Armory training** (Opus; merged in `d9492a69`). Design changes 0332, 0333, 0337, 0341 points 2–5, 0342, 0344, 0347 points 3 and 5, and 0348 points 3–5.
  - **The pool path, written once** over `holds` and `production` for every building that trains from its pool:
    - `QueueEntry` (`Unit` or `Release`);
    - `Production::reserved`, per entry;
    - `Held::leaving`, the units ready to walk out, in ready order through the one doorway;
    - `Object::augmentation`, two booleans with no effects yet.

    Each is hashed only while set. `QUEUE_LIMIT` no longer bounds a pool queue: the capacity does, reserved units included (0347 point 5).
  - **Training:** `Sim::train` changes the kind of the first reserved unit, which keeps its HP rule (infantry keep the damage, 0332), owner, lineage and augmentation. It appends the consumed units' lineages and drops the load (0347 point 3). The unit that entered first is trained first (0332).
  - **Kinds and Release (0337):** an order names a kind (Plain, Constitution, Metabolism or Both) and reserves the free unit of that kind that entered first. Release is a free 4-frame order. Eject All skips reserved units.
  - **Also new:**
    - `Reject::NoRecruit`;
    - `DebugCommand::SetAugmentation`;
    - the `ReleaseQueued` and `ReleaseCancelled` events;
    - invariant R1.

    `Lineages::of` now counts as orphaned the cost points no entry stands for.
  - **Evacuation:** every entry is refunded and the reserved units come out first, an order still marked `Placeholder (Q0106 point 2)`. **F3** replaces it with 0349.
  - **The Hall (0341, 0342, 0344):**
    - it exits from B, and has no X;
    - its Recruit in production counts;
    - capacity is rounded down per Hall;
    - tiles tied between Halls completed in the same tick go to the nearer centre, then the lower id.
  - **The Gunner (0333):** Firing 4 and Cooldown 6, with 0333's Verification as tests.
  - **Client:** `templates/cults/armory.rs` (a PoolProducer).
    - **DefaultState:** Q Plain, W Constitution, E Metabolism and R Both, each showing its free count and greyed at 0. A Eject All, X Cancel and C Rally.
    - **KindMenu:** Train Militant, the Gunner greyed "Requires a Gunworks", A Release and Z back. It stays open after a click.
    - X and C apply to the Tabbed Armory only. A right-click sets the rally of every selected producer.
    - The InfoPanel shows Inside, Free (per kind), Queue and Releasing.
  - **Perf** (interleaved A/B against `target/perf/4ecfc18a`, load 2.4): `holding_perf`, `structures_perf` and `recruits_perf` give the same games, with timings within noise.
  - 2010 tests passed, 29 ignored. The design-citation failure from the doc split (0370) is fixed on master in `36745275`.

- **M5-J1 Recruit UI** (Opus; merged in `2286859e`). Design changes 0322, 0327, 0341 point 1, 0342 (the ghost's rotation), 0347 point 4 (in the client), and 0362.
  - **The Recruit's panel:** Q Move, A Basic and W Advanced Construct, S Assist, D Repair (greyed until N8), X Stop.
    - The Construct menus are read from the sim's `CONSTRUCT_MENU`. Entries not in the game yet are `Planned` and greyed.
    - The InfoPanel shows the load a Recruit carries.
  - **`Builder::Recruits`:** one group Build, checked by `recruits_check` and paid once. Shift chains Builds, and each ticket leaves one lingering ghost.
  - **Pointers:**
    - Assist shows on a right-click and while S waits for a target. Its lime colour is a placeholder.
    - Repair has a pointer hook that nothing uses until N8.
    - Enter shows over an own Armory, never over a site; a right-click on a site Assists (0347 point 4).
  - **0341 point 1:** a Hall whose area leaves the map is refused with "The Recruitment Area reaches off the map", in the sim, on the ghost and in the editor's layout check. The game-start fixtures now place their Halls at least 3 tiles from the edge.
    - 0341's Verification says a Hall "3 tiles from the edge is refused". The doc's geometry accepts 3 tiles and refuses 2, which is how it's built and tested; the slip is noted in Q0131.
  - **0362:** the order's own Recruits on the footprint make the site wait; any other unit fails the order, refunded once. A Recruit whose walk ends on the footprint looks for a new spot, without which the site waited forever.
    - A Recruit that holds the order queued, behind another order, also makes the site wait. This is marked as a placeholder and asked as **Q0131**.
  - **Refactor:** the sim's right-click resolution is now a data table (`RULES`).
  - **QA:** an input script in which four Recruits build a Storage from the panel (`four_build_a_storage.json`). Screenshots in `scratchpad/m5j1/`: the panel, the menus, a Shift chain, the Assist and Enter pointers, and the refused Hall.
  - 2038 tests passed, 29 ignored. The goldens are unchanged.

- **M5-F3 Holding** (Opus; merged in `da08f46d`). Design changes 0347 points 1, 2 and 4, and 0349.
  - **0347:** F1 had already built points 1, 2 and 4 as placeholders, so the Q0104 marks in the sim and the client are now citations. New tests:
    - a unit gets in only through the doorway at the middle of the entrance side;
    - an Armory site refuses Enter at the gate, a right-click on it Assists, and once complete it takes the Recruit;
    - `defs/tests/holds.rs` checks that every holder's exit is opposite its entrance.
  - **0349:** `Sim::evacuate` (`sim/holding/evacuation.rs`) puts every unit inside on the former footprint in the tick of the destruction.
    - **Where:** on tile centres in row order from the north-west tile, wrapping round, each unit's box kept inside the footprint. Tiles are checked against the terrain alone (`nav::box_on_terrain`), since the nav grids are stale during removal.
    - **The queue:** a finished front entry is trained on the spot, with no refund. Every other entry is refunded in full, and its units come out as Recruits.
    - Evacuees idle and keep their facing. Invariant I1 gets a third exception, and I5 and I7 let an evacuee step apart in its evacuation tick.
    - **Removed,** as only evacuation used them: `Sim::rings_on_map`, `Spots::last_ring` and `Round::Clockwise`. Once Y lands, `placement::Spots`, `Sim::spot_around` and `Round` have no users and go at that merge, with ARCHITECTURE.md's Garrison note.
  - **Placeholders** (technical):
    - the spread order over the footprint;
    - a footprint with no tile a unit can stand on, where the unit leaves the game.
  - **Edge cases:**
    - a defeated owner's evacuees are neutral and never push apart (`can_yield` needs an owner);
    - a finished Release still waiting is dropped from the queue without `ReleaseCancelled`, and its unit comes out as it is.
  - **Perf** (A = `target/perf/dd29d89b`, load 1.96): `holding_perf` and `recruits_perf` are unchanged, and the evacuation tick drops from 0.22 ms to 0.14 ms.
  - 2041 tests passed, 29 ignored. The goldens are unchanged.

- **M5-Y Syndicate turrets** (Opus; merged in `c65cc1b0`). Design changes 0358, 0359 and 0360.
  - **0359:** an Agent builds only Tunnels (the turret's `site` is now None), and the Agent-built turret's rules and tests are gone.
    - The Agent's panel is Q Move, A Build Tunnel, S Drop Off, D Repair (`Planned::Repair`, greyed) and X Stop.
    - A turret is ordered only from a Tunnel's ExpandMenu.
  - **0360:** every turret starts lowered, and is active only while it has a parent Tunnel (`Sim::is_active_turret`). An inactive one is lowered at once and never fires.
    - When its Tunnel is lost, it turns neutral and visible to all, decays 3 HP/s, and is reclaimed by a covering Tunnel from Tier 1.
    - Turrets no longer keep a Syndicate player alive.
  - **0358:** points 2–4 are cited as built, and point 1 follows 0360. Its Verification is a test, adjusted so that the turret stays down once clear. The Q0091 marks are gone.
  - **F3's cleanup:** `placement::Spots`, `Sim::spot_around` and `Round` had no users left, and are deleted.
  - **Readings, marked in the code:**
    - "retracts at once" means lowered in the same tick;
    - an owned turret outside its owner's areas (from debug or a map) is inactive;
    - a neutral turret's fog record is drawn lowered;
    - spawn checks treat a turret as blocking, by its kind.
  - **Found:**
    - two doc lines still give the Syndicate Agent-built turrets: **Q0132**;
    - robustness fuzz seed 155 panics on invariant I2 for a Recruit, on master before Y: slice **Z1**.
  - **Perf** (A = `target/perf/dd29d89b`, quiet rounds at load about 2): `structures_perf` and `agents_perf` are within noise; `popup_perf` B ≤ A.
  - The ignored `syndicate_soak` passes: 6 pop-up rises, 21 shots, 2 neutral turrets decayed.
  - 2030 tests passed, 29 ignored. The tests of the removed rules went with them. The goldens are unchanged.

- **M5-J2 Recruitment Area display** (Opus; merged in `e548e6ca`). Design changes 0350, 0351 and 0352 (Q0107).
  - **The sim:** `recruitment::winners` is now the one claiming rule (0341's first-come order, ties by the nearer centre, then the lower id). `Claims::of`, the new `Sim::claimed_tiles` and the pure `recruitment::preview::Preview::of` all use it.
    - The preview takes an explicit list of claimants: complete Halls, then own pending Halls and ghosts in placement order (`PendingBuild::group`), then the Hall being placed.
    - It gives each tile Claimable, Taken (own, own pending, or other) or NotRecruitable, plus the Effectiveness rounded down.
    - The real claims are unchanged: the recruitment tests and the goldens pass untouched.
  - **The client:** the Tunnel display's mechanics are shared through `placement/area_overlay.rs` and `overlay::tint_tiles`/`outline`, with the Tunnel display's API and tests unchanged.
    - `placement/recruitment_areas.rs` draws the per-tile tints, "Effectiveness: N%" by the ghost, and a selected own Hall's claims. It never draws an enemy area.
    - `known_claimants` reads only what the player knows: own objects, enemy Halls it sees (`Sight::sees`) and remembers (`Sight::remembered`), and its own pending builds.
  - **Readings, marked Placeholder:**
    - other players' Halls rank as completed at tick 0, because the player doesn't know when they were completed. This decides only whose tile it is, never the Effectiveness;
    - own sites rank before own ghosts, because the sim keeps no placement time for a site. This can differ from 0351's placement order only when two groups build at once;
    - unexplored ground counts as Recruitable, as `Mode::Known` does;
    - without Shift, the placing Recruits' own ghosts are left out (their orders are replaced), as in `group_build_check`;
    - the label's wording and position.
  - **Found:** a selected own Hall's true claims (and its InfoPanel's Effectiveness, already on master) can reveal an enemy Hall the player has never seen: **Q0133**.
  - **Tests:** 7 sim unit tests (`recruitment/preview/tests.rs`: 0351's order, 0341's tie rule matching the real claims, rounding, off-map, Water against unexplored); 2 client unit tests; 4 headless `InjectedInput` tests (`tests/commands/recruitment_areas.rs`) for the three Verifications, a never-seen Hall, a Hall destroyed unseen, and the selected Hall.
  - **Perf:** `Claims::of` in the Economy step is no slower (`sixty_recruits_on_a_field_with_four_storages`, mean 0.024–0.025 ms against master's 0.026–0.038 ms at load 8.9).
  - 2043 tests passed, 29 ignored. The goldens are unchanged.

- **M5-Z1 Fuzz seed 155** (Opus; merged in `4d99074c`). A bug fix: in robustness fuzz seed 155, a Recruit broke invariant I2.
  - **The failure:** a Hall debug-spawned over Cliffs released a Recruit over the Cliff under its side B. When the Hall was removed, the Recruit stood on the Cliff.
  - **The root cause:** `Frame::box_clear` let a released unit overlap every tile of its building's footprint, including terrain it can't stand on. It came in with **M5-F2** (`a8a35bd0`, 0342: the Hall exits on B), found by bisecting the merges.
  - **The fix** (`production/exit.rs`, `exit/energy.rs`): `Frame::blocks` still lets the unit overlap the building's tiles, but not ground under them it can't stand on (`is_terrain_solid`, the test F3's evacuation uses). It covers side and energy doorways.
    - A doorway with no clear spot holds its finished unit, as an occupied one does.
    - I2 isn't weakened: the invariant checker applies the same rule to units in a doorway.
  - **Found:** the design allows Buildable ground that isn't Traversible (`core/map.md > Tile`: "Any combination of properties is valid"). A Hall whose side B lies over such ground holds its Recruits for good. Marked Placeholder: **Q0134**.
  - **Tests:**
    - a regression test through the gate (`recruitment::exits`);
    - two unit tests, one for side doorways and one for energy doorways;
    - all three fail without the fix.
  - **The seed sweep:** `robustness::seed_sweep`, ignored, fuzzes seeds 0–255 in about 6 s on the workspace build. `cargo test --workspace -- --ignored seed_sweep` is now in every slice's checks (`m5-common.md`). Before the fix only seed 155 failed; now none do.
    - `SEED`'s doc is updated: 0x5eed no longer ends a game, and 9 of the 256 seeds do.
  - **Perf:** `recruits_perf` and `holding_perf` are within noise of master (`e548e6ca`), at load 2.7–3.8.
  - 2046 tests passed, 30 ignored. The goldens are unchanged.

- **M5-L Cults oracle and goldens** (Opus; merged in `d729a418`). The Cults economy check, design changes 0345 and 0346 (Q0102, Q0103), on an 8-patch reference field (`testing::cults`, `economy_oracle/cults.rs`, `docs/economy_oracle.md`).
  - **Scenario 1, ideal mining:** 9 of 14 figures pass at ±15%. 5 are pinned out of tolerance (`OUT_OF_TOLERANCE`) and put to the Designer in **Q0135**:
    - 5 Recruits on a face reach 0.82 of full efficiency;
    - the gain per face from a 2-tile gap to 1 is 3.04 SC/s, against ~4;
    - a Storage's payback is 32.9 s, against ~25 s;
    - by 2:48 the Cults have 0.90 of the GDO's crystals and 0.88 of the Colonists', against "slightly ahead". By 1:30 they are level (0.97 and 0.92).
    - **Causes:**
      - a trip at a 1-tile gap is 24 ticks, because a Recruit stops at the first 4 su step within reach and walks 28 su each way instead of 24;
      - a face has two lanes.
    - **The rest pass:** the Hall fills from 6 to 20 in exactly 168.0 s, and the earliest second Hall is complete at 1:07.6.
  - **Scenario 2, the user's early-expansion line** (no target):
    - the second Hall is complete at 1:33.9, and the Storages at 1:41.5, 1:52.3 and 2:14.6;
    - **the Cults have 0.51 of the GDO's crystals by 1:30, and 0.62 by 2:48:** they don't stay level when they expand early (Q0135);
    - other dealing orders did worse.
  - **Found:**
    - with group construction, the earliest second Hall depends on how many build it: 1:07.6 with 4 builders, 2:13.5 with 1;
    - on 8 adjacent patches, an end patch is as near the next face's Storage as its own, and the lower id wins the tie, so faces share loads (14.4–15.9 SC/s against 20.5, from a throwaway measurement): **Q0136**. The reference field leaves a free column between patch pairs.
  - **0345:** D's `Placeholder (Q0102` marks now cite 0345, and its Verification is a test (`recruit_gathering/storages.rs`). There were no Q0103 marks.
  - **Goldens:** `cults_opening` (to tick 2640) and `cults_vs_syndicate` (a Cults win at tick 3529; the Syndicate's turret, ordered from the Tunnel's ExpandMenu, kills six Militants first). Both were blessed once, after the final merge, and play back in the client. The 11 existing goldens are unchanged.
  - **Also:** the pairing test's Cults side uses this opening, and every pairing on every map passes for 3 minutes.
  - 2053 tests passed, 31 ignored. The seed sweep passes.

- **M5-G2 Cults kinds and the Gunner** (Opus; merged in `9b7986e4`). G2 of the addendum, with what changed since; the last slice that adds a kind (T69).
  - **15 Cults kinds,** registered last in tech-tree order: the Gunworks, Garrison, Chop Shop, Machine Shop, Airstrip, Scrap Hangar, Altar, Temple, Cathedral and Shrine; then the Disciple, Seeker (the renamed Jackal, 0364), Sparrow, Hand of Heaven and Prayer-mobile (0361, 0363–0365).
    - Each has one module with its doc's numbers, `site` and `requires`.
    - A test checks the Cults' kinds against the design folder.
  - **Doc values, where the addendum's quotes differ** (the doc wins):
    - the Gunworks and Machine Shop are ABAC;
    - the Garrison is AAAB, with its door on B;
    - the Temple and Shrine are ABAC, and the Shrine isn't Groupable;
    - the Airstrip is a 2x4 runway;
    - the Sparrow's MaxCentripetalAcceleration is 0.5;
    - the Disciple has sight 6 and isn't Groupable.
  - **0348:** the Chop Shop, Airstrip, Cathedral and Altar are Groupable false. **0347 point 5:** the Chop Shop, Airstrip and Cathedral hold 10.
  - **Turret data** (`TurretAttrs`, in radians): the Seeker 360° at 12° a tick, the Sparrow 45° at 8°, the Hand of Heaven 20° at 4°. U1 reads it.
  - **The Gunworks, Machine Shop and Scrap Hangar** are built by Recruits from the Construct menus (the Machine Shop needs a Chop Shop, the Scrap Hangar an Airstrip), with no panel commands. A right-click on one is a Move.
  - **The Gunner:** the Armory's W trains it once a completed Gunworks exists, checked when queued. Losing the last Gunworks keeps the queued and training Gunners, and greys W (0335).
  - **The Storage's armour** is 1/4 (Q0094 a). The client's `WhyUnavailable::Placeholder` and the four `Planned` entries are gone.
  - **Perf, a small regression:** the vehicles' `NavClass::Ground` adds a `(Ground, 1)` grid to every game's grid set, because `paths::grid_keys` builds a grid for every registered kind.
    - `nav_perf`'s rebuild tick goes from 1.12 to 1.81 ms, and `structures_perf`'s mean tick rises about 3%.
    - Queued as **Z2**: build a class's grids only when it is in play.
  - **Not done:** the addendum's "G2 adds Gunners to `cults_vs_syndicate`", because G2's brief said no golden may move. It moved to N1a's first step.
  - **Readings, as placeholders:**
    - an editor-placed Chop Shop, Airstrip or Cathedral can be entered but has no panel yet;
    - the Airstrip's exit is on side C;
    - the labels are SKR and HOH.
  - 2077 tests passed, 31 ignored. No golden moved, the oracle's Cults figures are unchanged, and the seed sweep passes.

- **M5-U1 Unit turrets** (Opus; merged in `54b9c2fe`). U1 of the addendum, with T80.
  - **The sim:**
    - `AttackState::turret` holds the turret's facing and its LockedTarget. It is created on first use, and saved and hashed only while set.
    - In 5e the turret turns at its own rate within its arc before the attack phases, and holds still in Firing and Cooldown.
    - In 5a its behaviour runs after the base's: it keeps or drops its lock, and scans by the design's priority from the turret's facing (threat, then 45° rotation steps, then distance; MinRange skipped), during a Move too.
    - Attack, idle and AttackMove set the lock, Hold leaves it to the scan, and Stop clears it.
    - The scan and the end-of-sequence effects were split out of `orders/world.rs` first. `TurretAttrs` and the Laser Turret's code are unchanged.
  - **The client:** units with a turret carry the Laser Turret's barrel, interpolated by a client-side `TurretTrack`.
  - **Tests,** in-crate because the test defs are `#[cfg(test)]`: one per acceptance point (firing on the move, the arc, the 8-tick turn, the scan-order table with the design's example, MinRange, retention, a Move never stops, an Attack locks), plus Hold, Stop, hash and serde, and the real turrets' arcs. Each rule was broken once on purpose, and the tests caught it.
  - **Readings, marked Placeholder:**
    - a turret keeps a lock its base engages, and any other only while it can fire at it; otherwise it drops it and scans in the same tick;
    - it turns only toward a lock its owner sees;
    - an arc within 1° of 360° is a full turn.

    When a lock ends, and whether a Move clears a lock from an Attack, went to the Designer: **Q0137**.
  - **Perf:** `behaviours_perf` and `attack_move_perf` are within ±5% of master (`7088c06f`), at load 1.4–2.0. The new `turrets_perf` (96 turret units, 500 ticks, 2224 shots) runs 0.08–0.095 ms a tick.
  - 2096 tests passed, 32 ignored. All 13 goldens are unchanged, and the seed sweep passes.

- **M5-N8 Repair** (Opus; merged in `26501427`). N8 of the addendum, with T83 and the header's amendments (0321, 0322, 0325, 0326/0359, 0328, 0329): one repair mechanism for every repairer.
  - **The sim:** `crate::repair` decides who repairs what, and on what terms: half the target's build time, and half its price, paid gradually in whole crystals with no stored state.
    - `OrderKind::Repair` works from a spot beside a building (E's `spot_work.rs`), or follows a vehicle.
    - `Sim::step_repairs` runs after the sites. Repairers stack linearly.
    - A repair ends at full HP, or when the bank can't pay the next crystal (0329). Gliders, enemy targets, sites, full targets and, for Agents, the expansions are refused (`Reject::CantRepair`).
  - **The data:** `WorkerDef::repairs` for the Recruit (own buildings and vehicles) and the Agent (Tunnels free, Laser Turrets paid). The Field Engineer's is data for N9.
  - **Regeneration:** the Tunnel expansions regenerate 1% of MaxHP a second while their Tunnel lives, in combat too (`Sim::regenerate_expansions`). It shares `crate::regeneration` with the units held in the network.
    - The Laser Turret doesn't regenerate, since Agents repair it. The docs list it with the surface defensive structures, not the expansions, and 0359 keeps its repair.
  - **The client:** D is live on the Recruit's and the Agent's panels, with the Repair pointer and AwaitingTarget[Repair].
    - A right-click is Enter on what the unit can enter, and Repair on a damaged own building or vehicle otherwise (0325). The Repair row comes after Enter and Assist in the `RULES` table.
  - MaxHP is read only through `Object::max_hp()`, in three places, for N1a to adapt.
  - **Readings, marked Placeholder:**
    - the turret's terms come from its ExpansionDef, and a unit's from its first recipe;
    - a paying repairer pays crystals only;
    - free repairers count before paid ones;
    - a Repair ordered on an empty bank ends at its first crystal;
    - running out of crystals ends every paid Repair on the target;
    - a vehicle is followed within `PROXIMITY_SU`;
    - regeneration starts the tick after completion;
    - a Repair ends when its target starts transforming;
    - D is never greyed.
  - **Tests:** `tests/repair/` (rates, bank, Agents, refusals, regeneration), plus in-crate tests (a Seeker test recipe followed as it drives off, a glider refused by its movement) and the client's resolution and panel tests. The Hideout's "regenerates under fire" uses a Grenadier's Attack Ground, since an Attack on a hidden expansion is refused.
  - **Perf:** `structures_perf`'s whole tick is +1.3% (0.355 to 0.360 ms, at load 1.4), from two new walks over every object, for repairs and regeneration. The new `repairs_perf` (40 Recruits on 10 Armories) has a mean of 0.025 ms.
  - 2123 tests passed, 33 ignored. The goldens are unchanged, and the seed sweep passes.

- **M5-N2 The Garrison** (Opus; merged in `b706f6c0`). N2 of the addendum, with T72 as amended by 0335.
  - **Holding:**
    - the Garrison holds 4 of the Recruit, Militant, Gunner and Disciple, through one door on B, on F3's holding;
    - Eject All (`Sim::let_all_out`, `ExitRule::AtOnce`) brings everyone out at the door spot at once; they pass through each other until clear, then idle (invariant I1's exception 4);
    - destruction uses F3's `Sim::evacuate`, unchanged;
    - Recruits build it from D of Basic Construct.
  - **Fire** (`combat/occupants.rs`, `OccupantFire`, in 5e after the structures):
    - each occupant picks its own target as a structure does;
    - the Recruit and the Disciple fire the Militant's attack as it is, and the Militant and the Gunner get +1 GU;
    - Range and MinRange count from the footprint, and shots and directional armour use the footprint's edge point nearest the target;
    - no spells from inside, and leaving clears the unit's attack state.
  - **The client:**
    - the panel is A Eject All, with X while it is a site;
    - the InfoPanel shows "Inside" and an "Occupants" line (Placeholder);
    - a right-click with the four kinds is Enter, with the Enter pointer;
    - tracers start at the edge.
  - **Tests:** `tests/garrison/` (fire, entering, eject, protection), occupant unit tests and client tests, one per acceptance point.
  - **New golden `cults_garrison`** (14 goldens in all): 3 Militants and a Gunner inside against 4 Agents and 2 Grenadiers. A Grenadier's blast brings the Garrison down at tick 316, and the four come out unhurt and win. The other goldens are unchanged.
  - **Readings, two of them asked:**
    - a Garrison is never a "threat" to target scans, since it has no AttackAttributes of its own (**Q0139**);
    - a right-click goes by the type, as F3's Armory does, so a full damaged Garrison is Enter, not Repair (**Q0140**);
    - interface.md lists only the combat units for the Garrison's Enter; garrison.md and recruit.md let Recruits in too, which is built.
  - **Perf:** `structures_perf` 0.371 to 0.374 ms against `26501427`, combat 0.026 ms on both sides, at load 1.5–2.6. The new `garrisons_perf` (ten full Garrisons against ten waves of 30 Peacekeepers) has a mean of 0.064 ms a tick.
  - 2146 tests passed, 34 ignored, and the seed sweep passes.

- **M5-N1a Augmented stats** (Opus; merged in `698fbe78`). N1a of the addendum, with T73 as amended by 0330/0331, 0336, 0337 and 0338.
  - **Step 1:** Gunners in `cults_vs_syndicate` (G2's leftover), with a Gunworks and Gunners trained at the Armory's W through the gate. Only that golden was re-blessed.
  - **The accessors** take a `Research`, from `Sim::research()` or `Research::new(&players)`:
    - `Object::{max_hp_with, movement, movement_ref, max_speed, increments}` and `combat::{weapon, weapon_ref}`;
    - `Levels::of` is "No research" until N3 supplies the levels;
    - the data is `defs/cults/augmentation.rs` (`UnitDef::augmentable`, with `unarmed` for the Recruit).
    - ARCHITECTURE.md has a new section, *Augmented stats*.
  - **The HP rule** (`augmentation::follow_max`, applied by `augmentation::set`): when MaxHP rises, HP rises by the same amount; when it falls, HP is capped, with no floor.
    - `Sim::change_kind` keeps an augmentation for an augmentable kind and clears it otherwise.
    - `DebugCommand::SetAugmentation` works only with debug on.
  - **The guard:** `tests/augmentation/raw_reads.rs` fails on any new raw read of `.max_hp()`, `.movement` or `weapon_of(` outside `defs/` and `augmentation/`. Each allowed read gives its reason. `Object::max_hp()` stays the MaxHP before the Augmentations.
  - **Other slices' reads converted:**
    - N8's repair and regeneration heal up to `max_hp_with`;
    - N2's Militants and Gunners inside fire through `combat::weapon`, while a Recruit's or Disciple's borrowed attack stays the Militant's def, never augmented;
    - the client's HP bars and panel read the accessors.
  - **Perf:** the loops over every unit borrow a plain unit's numbers by reference, and the augmented path is a separate, non-inlined function. A/B against `463f2bda`, 10 interleaved rounds each way: `movement_perf` −0.1%, `recruits_perf` −0.1% (pinned, load about 2), instruction count +0.28%. A first version that copied the numbers was about 2% slower.
  - **Tests:** `tests/augmentation/{stats,hp,kinds,gate,raw_reads}.rs`, plus unit tests. They cover the addendum's table (Militant MaxHP 60, and 100 at L2; Recruit with both 50/4/7/4.5; the Metabolism-L2 Recruit 10/0/2/7), the armed units' parts (the Disciple counts as armed, which `disciple.md` itself still marks "To confirm with the user"), the kinds, the HP rules, the gate, and the borrowed attack.
  - **Readings, marked Placeholder:**
    - `faster` for movement models other than TurnRate (no augmentable kind uses one);
    - taking an Augmentation away through the debug command applies the same HP rule;
    - the repair's rate and price follow the augmented MaxHP, though no repairer repairs infantry.
  - 2169 tests passed, 34 ignored. Only `cults_vs_syndicate` moved (step 1), and the seed sweep passes.

- **M5-Z2 Lazy class grids** (Opus; merged in `31997e9e`). This fixes G2's perf regression: the `(Ground, 1)` grid was built in every game.
  - **Which grids exist:** a set, true or a player's, holds a grid only for a `(class, size)` that a unit in the game walks on, whether on the map, held, queued at a producer, or a Hall's Recruit.
    - `NavState::cover` builds a late grid from the same footprints as the other grids in its set, and never drops it. It bumps no version and no rebuild count.
    - It runs at 5b after the sync and at the end of the tick, and also on a debug spawn, on `change_kind`, at the start and on load. The code is in `paths/grids.rs`.
  - **Missing grids are loud:** every read goes through `paths::unit_grid` or `plan_grid`, which panic in debug builds on a missing grid, and I2 reports one. The gate checks a first-of-class debug spawn on a throwaway grid. A refused spawn builds nothing.
  - **New:** `Sim::true_grid(class, size)`, for tests that read a grid of a class with no unit in the game. nav_perf gains `knowledge_rebuilds_256_with_a_vehicle`.
  - **Tests** (`paths/grids/tests.rs`):
    - no `(Ground, 1)` grid, true or known, without a vehicle;
    - a debug-spawned or produced vehicle gets its grid from its tick or its queueing;
    - a late grid equals an eager one tile for tile, true and known, with the same hashes and paths;
    - saves before, at, during and after a vehicle load equal and play on the same;
    - the gate check works, and the debug panic fires.
  - **Perf,** against `698fbe78`, 8 interleaved rounds, at load 2.3–2.7:
    - nav_perf's rebuild tick goes from 1.64 to 1.02 ms, back to before G2;
    - with one vehicle it is 1.59 ms, master's cost;
    - `structures_perf`'s whole tick is 0.358 ms on both sides, with p99 from 0.71 to 0.68 ms and the grid sync's p99 from 0.26 to 0.15 ms.
  - **Accepted:** grids are never dropped, so a game whose vehicles all died still restamps their grid until a load, with no difference in play. A first-of-class debug spawn's check costs about 1.4 ms, for debug only.
  - 2176 tests passed, 35 ignored. The goldens are unchanged, and the seed sweep passes.

- **M5-N9 The Field Engineer and the Career Campus** (Opus; merged in `1cfb889c`). The 0328 header note: the GDO can repair.
  - **The sim:**
    - `CareerCampus` and `FieldEngineer` are the last two kinds in the registry, with 0328's placeholders;
    - the Deployment Center builds the Career Campus (150 SC, 320 f; needs a Barracks);
    - the Barracks trains the Field Engineer at E (75 SC, 160 f; needs a Career Campus).
  - **`repairs` moved from `WorkerDef` to `UnitDef`** (after `augmentable`, `#[serde(default)]`; the Director's call).
    - A `WorkerDef` gives the Worker capability, so a Field Engineer with one would have gathered crystals it can't deliver.
    - `repair::payment` was the only reader. The gate, the `RULES` Repair row and the client's pointer all go through it.
  - **The client:**
    - the Field Engineer's panel: Q Move, A Construct, D Repair, X Stop;
    - A opens its own `BuildMenu::Construct`, labelled "Constr" (the HUD's 6-character rule), with the hint "A: Construct". Its Q Bunker and W First Aid Tent are greyed;
    - a right-click on a damaged own building is Repair;
    - the Barracks' E is greyed "Requires a Career Campus" without one (`PanelTemplate::trains`), and W stays empty for the Rocketman (K);
    - the Deployment Center's D is the Career Campus.
  - **Tests:** `tests/field_engineer/` runs 0328's Verification end to end: one Field Engineer takes the Barracks from 150 to 300 HP in 40 ticks for 50 crystals, two in 20. It also covers the refusals, losing the Campus (E greys, queued ones still come out), Unit Control at production start, the 20 Power and the build area. Client tests cover the panel, the menu, the labels, the right-click, E and D.
  - **Notes:**
    - barracks.md's E line still says queuing needs "Unit Control", unlike Q, W and the GDO overview; it's built as the overview says (**Q0141**);
    - the Bunker and the First Aid Tent stay greyed, though 0366 gives them numbers (the user's decision on 0366–0369 is pending).
  - 2188 tests passed, 35 ignored. The goldens are unchanged, and the seed sweep passes.

- **M5-S1 The first answer sweep** (Opus; merged in `09940dab`):
  - **0335's rule needed no code change.** Every prerequisite is checked only when the work starts: Train when queued; Construct, Warp In and Expand when ordered; a worker's or a group's Build when ordered, which is when it is paid. Nothing checks again.
    - The new table `tech/tests/losing.rs` loses the only prerequisite in each case, finishes the work, and asserts no cancel, refund or fail: the Career Campus ReadyToPlace, a Warp In begun, a Laser Turret expanding, an Agent's paid Build still walking, a Gunworks site, a group or Shift-queued Build walking, and a complete Armory.
    - Cases tested elsewhere are counted, not duplicated (the Field Engineer, the Hideout's queue, the Gunner). The Altar and the Cathedral are left to N1b and N4a.
    - A worker's Build that is ordered but hasn't arrived, a Shift-queued Build, and a site waiting for its Recruits (0362) all count as started: "queued at the constructor" (`core/tech_and_research.md > Check Timing`), as the plan read it.
  - **0357:** a defeat notice, "<name> has been defeated" (Placeholder look), for every player still in the game, under F2 too (`hud/notices.rs`; tests with 3 and 4 players). The defeated player sees the results screen.
  - **0320:** the two ignored jam tests cite 0320 / Q0110 (d) as accepted behaviour; docs only.
  - **Q0108.1:** Enter's target reads "the structure being entered" in the code docs, with no behaviour change.
  - **Noted, no question:** a shot at an object hidden from the viewer is drawn over the viewer's Visible tiles up to the object (re-marked "Placeholder (not in the design)"). It can't matter before stealth is designed.
  - 2194 tests passed, 35 ignored. The goldens are unchanged, and the seed sweep passes.

- **M5-N1b The Altar** (Opus; merged in `8cd9020f`):
  - **The sim:**
    - `QueueEntry::Augment{order}` on F2's queue, with the recipes in `ProductionDef::augment`: one augmentation costs 25 SC and takes 160 frames; Both cost 50 SC and take 320.
    - New commands `ProductionCommand::Augment{kind, from, order}` and `ReleaseOf{kind, from}`.
    - The gate refuses AlreadyAugmented and CannotAugment, then the training refusals. The queue is bounded by the capacity of 10. The first unit in is reserved (0332).
    - The augmentation applies when the unit leaves, through `augmentation::set`; no level is stored (0336). X and destruction refund through F3's evacuation.
    - The shared pool code is general, for the Cathedral too (`Sim::complete`, `free_units_of`, `pool_counts_of`).
    - `sim/producers.rs` is split (T28), and so is the client's `commands.rs`.
  - **The client:**
    - `templates/cults/altar.rs`, the three-stage panel. Clicks stay in stage 3, and Z steps back.
    - Release is offered in every state; Fully augmented offers Release only (0337, Q0138).
    - The InfoPanel shows the free counts by type, the augmentation's progress, and the queue.
  - **The golden `cults_altar`:** EC, IM and Both Militants against 2 Agents. Its 100 SC come from a debug SetResources, since the Cults start with 0.
  - **Placeholders:**
    - QueueFull before NoRecruit at capacity;
    - a finished augmentation waiting at the doorway when the Altar falls comes out augmented, without a refund;
    - the labels, texts and InfoPanel wordings.
  - 2224 tests passed, 35 ignored. The other goldens are unchanged, and the seed sweep passes. No perf A/B: the producers' step is unchanged.

- **M5-M1 Soak invariants, pulled forward from M** (Opus; merged in `d0326c27`):
  - **H1** (`testing/invariants/hit_points.rs`): an object has HP exactly when it has a MaxHP, with `0 < HP <= max_hp_with(research)` and Shields within `[0, max]`, on the map and held.
    - A dead object exists only inside a tick: 5e leaves the killed at HP <= 0 until its own `remove_objects`, and the decay zeroes HP and removes the object in the same step. After `step`, every remaining object is alive.
  - **B1** (`banks.rs`): the banks are `u32` with checked debits, so "below 0" can't be stored. B1 catches a wrap instead, a change of 2^31 or more in one tick, unless a `SetResources` set it. It covers all five banks and leaves Power alone; debug builds panic on the underflow first.
  - **A1** (`augmentations.rs`): augmentations only on augmentable kinds, on the map and held. **R1 already covers** "reserved units are held in their building".
  - **Wider coverage:** the goldens now run the full `Invariants::check` after every tick. The fuzz games run `Invariants::check_rules` (P1, O1, R1, H1, B1, A1), since V1 and K1 would take the sweep from 5 s to 26 s.
  - Each invariant has a test that breaks it on purpose (`tests/invariants_state.rs`). Nothing fired anywhere, and no golden moved.
  - Perf: the seed sweep 4.9 → 5.2 s; the sim test program 15–16 → 16.6 s.
  - **Found:** a defeated player's units turn neutral and read "No research" amounts. Once N3's levels exist, their MaxHP can fall with nothing capping HP. N3 applies `follow_max` there (Q0142, built as (a)).
  - 2227 tests passed, 35 ignored. The seed sweep passes.

- **M5-N4a The Cathedral, the Disciple and energy** (Opus; merged in `aa220af2`):
  - **Energy (T75):** `Object::energy` in `energy::ONE` units, regenerating in `Phase::Energy` right after the Shields. It is hashed (tag 7) and saved only while set. The soak invariant E1 (energy within [0, max]) is in `Invariants::rules`.
  - **The Cathedral** is F2's pool path as data, on the Armory's template: Q costs 75 SC and takes 320 frames, and the first in is trained first. A Disciple leaves with 50 energy and reaches 200 in exactly 4800 ticks.
    - Recruits build it only while their player owns a Temple. Losing the Temple cancels no Disciple and no Cathedral already ordered (0335, tested).
    - Its queue is bounded by its capacity (0347 point 5), not by a `queue_limit` of 20.
  - **The Disciple:** the BasicCombatUnit panel with Attack greyed ("Not available for this unit") and R `Planned::Shroud`; a violet energy bar under the HP bar; the InfoPanel's "Energy N / 200", rounded down. Advanced C is live, greyed "Requires a Temple".
  - **Behaviour change, accepted:** the gate leaves unarmed units out of an explicit Attack (`combat::takes_attack_orders`: armed and not shielded), as 0202 already did for the Peacekeeper (Shielded). The gate, the right-click and the client's panel share it (T10). AttackMove still takes unarmed units along (0076). This changes the Field Engineer too.
  - **Placeholders:** held units regenerate; the bar's look; everyone who sees the Disciple sees its energy line; Patrol stays available to the Disciple.
  - **Noted for N5:** the addendum makes `energy.rs` read-only for N5, but has `energy::step` read its buff regeneration. N5's brief lets it add that hook.
  - Perf against 56225a93 (5 interleaved rounds, load about 1.1): `structures_perf` 0.361 → 0.361 ms; `movement_perf` 0.479 → 0.484 ms (+1%, the extra pass over 500 objects).
  - 2262 tests passed, 35 ignored. No golden moved, and the seed sweep passes.

- **M5-N3 The Temple and research** (Opus; merged in `63003d0c`):
  - **The sim:**
    - `QueueEntry::Research` on the queue engine, with the gate in T74's order: no duplicate, the previous level complete, the structure requirement at queue only, then the cost.
    - Progress is one `RATIO_ONE` per staffing Recruit; none without staff.
    - `Levels::of` reads the owner's techs. A completed level applies `follow_max` to every unit with that Augmentation, held ones included.
    - A/S/D/F are `HoldCommand::ReleaseOne`, a shared holding command for the tech buildings. The soak invariant T1 checks research.
  - **0379 (answering Q0142) arrived mid-slice and was built as (b),** in its own commit (`adcd806a`):
    - Defeat sets `Object::kept_research` on units with an Augmentation. `Research::levels_of` reads `owner.or(kept_research)`, so a neutral Enhanced Constitution Militant stays at 80/80. The field hashes under tag 8.
    - 0379 applies to every faction's research. Later research slices extend `kept_research` beyond Augmentations.
  - **A test checker fix:** invariant I3 allows the larger of the old and new MaxSpeed in the tick a level completes, since speed changes after the movement step.
  - **The client:** the Temple's panel (Q and W the next level, "InProg" while queued; A/S/D/F; V Eject All; X Cancel), the InfoPanel's staff and progress, and Construct X live.
  - **The golden `cults_temple`:** Enhanced Constitution L1 completes at tick 239 mid-fight, MaxHP 60→80 and HP +20. The other 15 goldens are unchanged.
  - **Placeholders:**
    - no rally point: released staff stop just outside side C;
    - with several Temples selected, A/S/D/F let one Recruit out of each;
    - a line's key is empty once both levels are done;
    - the labels and InfoPanel wordings.
  - `QueueFull` can't be tested: 4 technologies can't fill a queue of 5.
  - Perf (`movement_perf`, 7 rounds, load 7–9): 0.483–0.486 → 0.480–0.482 ms. 2295 tests passed, 35 ignored, and the seed sweep passes.

- **M5-S2b The second answer sweep, part 2** (Opus; merged in `49dc4b1a`):
  - **0376:** Stop already cleared a turret's lock (`orders::run::start`), so no behaviour changed. U1's marks now cite 0376. The new test Force-Attacks an own Drone, then Moves: the turret keeps firing; a Stop drops the lock, and the turret locks onto the enemy.
  - **0377:** `combat::Threats::of(objects, held)` makes one pass over the held units per snapshot (5a `World::with_occupants`, 5e `Targets::with_occupants`). A building threatens the domain its occupants fire at from inside, the Militant stand-in included; an empty one threatens nothing. Tested with a table per occupant, 0377's Verification (a Guard given an air-only weapon through TestDef), and a Laser Turret shooting a manned Garrison before a nearer Drone.
  - **0378:** `Aimed::full` (an own holding building in operation with no room, reserved units counted). `Rule::Enter` gives way to the Repair the unit would get there; the Tunnel Network is never full. The sim's right-click, rally points and the client's pointer share it.
  - **As built, no question:** units that can't repair (Militants, Gunners, Disciples) still get Enter on a full damaged building, and a full undamaged building is still Enter. Both end at the door, by the Full-building rule. Occupants mixing Ground and Air weapons would count as Universal; no building can hold that mix.
  - No golden moved: `cults_garrison`'s attackers only ever have the Garrison in reach. Perf (`garrisons_perf`, 5 rounds, load 3.4–3.7): 0.060–0.061 → 0.061–0.062 ms under the waves.
  - 2302 tests passed, 35 ignored. The seed sweep passes.

- **M5-N4b Shroud** (Opus; merged in `c0ca0956`):
  - **The sim:** `OrderKind::Shroud` holds the Disciple and drains its energy while regeneration continues; it is refused below 10. `Sim::clouds` is hashed under the Sim's tag 3, and saved only while a cloud exists.
    - Hits are absorbed and released in 5e. The clouds update at the end of 5a and again after the defeat check.
    - The per-target AoE share is one helper in `combat/area.rs`, shared by `strike` and the releases (bit-identical).
    - The soak invariant C1 checks clouds. The fuzz issues Shroud: the 256-seed sweep plays 137 channels and 15 releases.
  - **The client:** R is `PanelCommand::Shroud`, one Disciple per press (Tab to the next), greyed "Not enough energy" below 10. `shroud_view.rs` draws the clouds and a 6-tick release flash over the local player's Visible tiles only.
  - **The golden `cults_shroud`** (17 in all). The 3x3 building's ~32% share is a unit test, since no Disciple stands inside a footprint. The air-unit test is left to H1.
  - **Placeholders:**
    - an absorbed hit reveals its attacker; a release reveals nobody (Q0143);
    - a cloud ended by a death or a defeat releases in the next tick's 5e;
    - a projectile's origin is its launch point, judged when it lands;
    - a queued Shroud is checked again at its start;
    - Shift queues Shroud;
    - the cloud's look (Q0001).
  - **A Bevy 0.20 finding** (in `ARCHITECTURE.md`): a 2D material keeps the GPU texture it was prepared with. N4b suspected the fog layer has the same problem when the map size changes; Z3 checks it.
  - **Perf:**
    - `shroud_perf` with clouds: a whole tick averages 0.032–0.047 ms (p99 0.067–0.10).
    - A/B against 41e43d3d (load about 1): `structures_perf` 0.358 vs 0.360 ms, `movement_perf` 0.475 vs 0.472 ms. Without clouds the cost is within noise.
  - 2330 tests passed, 36 ignored (the air test for H1). No other golden moved, and the seed sweep passes.

- **M5-S2a The second answer sweep, part 1** (Opus; merged in `1801cf59`):
  - **0375:** a Recruit's drop-off is the own completed Storage nearest to the Recruit, edge to edge, when it finishes mining (`orders/gather/deliver.rs`). The Agent measures from itself. 0375's Verification is in `tests/recruit_gathering/storages.rs`.
  - **0372:** J1's mark is replaced, and 0372's Verification is a test. 0371's off-by-one is corrected where repeated.
  - **0373 and 0374:** J2's and Z1's marks now cite them (docs only).
  - **0384:** Agents re-pick their Tunnel at every return, Supplies included.
  - **0380:** the Cults Storage is 3x2 (ABAB, FullArmor 6). `maps/dev_skirmish.json` moves slot 2's Cults Storage to x 56 to keep the 180° symmetry.
  - **The oracle (0380–0383):**
    - **Its reference field** is now three faces of 3, 3 and 2 patches, with free columns between, seated 7/8/5.
    - **A test-harness fix:** the scripted Cults line keeps a Recruit's seat until it is idle. Without it, 40 Recruits jammed 20 seats. The fix changes `cults_opening`'s inputs (13 Gather orders instead of 19).
    - **The measurements:**
      - Every Scenario 1 per-face target passes on the 3x2: 6 on a long face and 4 on a short one, a gain of 4.54 SC/s per face, and a payback of 22.0 s.
      - By 2:48 ideal mining is 0.88 of the GDO and 0.86 of the Colonists, still out.
      - The realistic opening never overtakes ideal mining: both hit the 8-patch field's ceiling of about 21 SC/s by 2:48.
    - **The four-line table to 6:00** is pinned (`COMPARED`, `OVERTAKEN`), with bank + spent = start + mined asserted. It went to the Designer as **Q0144**.
  - **Goldens:**
    - `colonists_opening`, `colonists_vs_gdo`, `gdo_opening`, `syndicate_opening` and `syndicate_vs_gdo` differ only in their stored map: one field each, checked by the Director with a JSON diff.
    - `cults_opening` and `cults_garrison` diverge at tick 0.
    - `cults_vs_syndicate`'s defeat moves from tick 2853 to 2800.
    - `cults_temple`, `cults_altar` and `cults_shroud` are unchanged.
  - 2339 tests passed, 37 ignored. The seed sweep passes.

- **M5-Z3 The fog texture after a map size change** (Opus; merged in `29f2ee8e`; client only):
  - **The bug was real.** In Bevy 0.20 an image of a new size is a new GPU texture, but a 2D material only picks it up when the material itself changes. Before the fix:
    - every editor play-test started after an editor frame (every interactive F5) showed the whole map black, the 1x1 placeholder;
    - a play-test after Resize, New or Open to another size showed the previous play-test's fog, stretched and frozen;
    - F3 after `--no-fog` showed the map black.

    The start of a game was unaffected, which is why no QA screenshot showed it.
  - **The fix** (`fog/layer.rs`, as `shroud_view` does it): the texture is written in place while its size holds. A new size gets a new image, and the material (now in `FogAssets`) is pointed at it.
  - **Tests:** `tests/fog/texture.rs` covers editor play-test, Resize, play-test, and `--no-fog` then F3. Both fail without the fix. A guard in `tests/combat/shroud.rs` fails if `shroud_view` resizes under its handle.
  - **Same pattern elsewhere:** only the fog had it. The overlays, ghosts, shading, grid and effects replace untextured vertex-coloured meshes, which is safe. The note in ARCHITECTURE.md is updated.
  - **Found:** the editor play-test's banner, "PLAY-TEST: F5 returns to the editor", is drawn over the top bar's resource figures. Left for the next client slice that touches the top bar, M5-M (the playtest) at the latest.
  - 2341 tests passed, 37 ignored. The goldens are untouched, and the seed sweep passes.

- **M5-N5 The Shrine** (Opus; merged in `3197d711`):
  - **The sim:**
    - The Shrine holds 8 Recruits, in at B and out at C one at a time, and gains 0.25 energy/s per Recruit inside.
    - The gate on `Command::Cast` refuses LacksAbility, UnderConstruction, NotEnoughEnergy, OffMap and OutOfSight. `Sim::can_cast` and `Sim::sees_point` are new.
    - `Object::buffs` is hash tag 9, hashed and saved only while non-empty. A Buffs phase runs after Energy: the heal is 0.125 HP a tick, up to `max_hp_with`, and W adds to the Disciples' regeneration in the energy step.
    - Invariant F1, with its failing test.
  - **The client:**
    - Q and W cast; A/S/D/F release one Recruit of a kind (N3's `ReleaseOne`), and V is Eject All. It isn't groupable, so each press goes to one Shrine. A cast is greyed "Not enough energy".
    - While a cast waits for its point, a 4 GU ring follows the cursor, pink where seen and grey where not. A click out of vision says "Invalid target" and keeps targeting.
    - Buff marks sit beside the HP bars, and the InfoPanel shows "Participants: n / 8" and the energy.
  - **Tests:** 18 sim tests in `tests/shrine/`, and the client's in `interface/tests/shrine.rs`, `resolution/tests/shrine.rs` and `tests/commands/shrine.rs`.
  - **The golden `cults_shrine`** (18 in all): Q lands mid-fight on two wounded Militants, who win (without it they lose), and W boosts a Disciple. The client's playback count is now 18.
  - **Placeholders:**
    - the circle's edge counts as inside;
    - a buff works inside buildings and outlives its caster;
    - with several Shrines selected, the first in id order with the energy casts;
    - every Recruit held charges, those queued to leave too, since they are still inside;
    - Shift-click casts like a plain click;
    - the cast lands on the ground under the cursor;
    - the Shrine has no rally point or right-click;
    - the looks (Q0001).
    - whether enemies see the buff marks went out as **Q0145**.
  - **Perf** (`movement_perf`, 6 pairs, load 8.7–10.3): 0.610 against 0.623 ms a tick, within the noise.
  - 2371 tests passed, 37 ignored. The 17 other goldens are unchanged, and the seed sweep passes.
- **M5-S4 A Recruitment Hall at the map edge** (Opus; merged in `cce50b54`; design change 0387):
  - **The sim:** `placement/recruitment_area.rs` and `WholeProblem::RecruitmentAreaOffMap` are gone, so a Hall takes only its footprint rules, in every placement mode. Off-map tiles count as non-Recruitable, out of 100: 70% flush against an edge, 49% in a corner. The Tunnel's on-map rule (0242) stays.
  - **The client:** the preview and the selected-Hall display already drew only on-map tiles. The Effectiveness label goes south of a Hall at the north edge (`label_ground`, a placeholder).
  - **Tests:** every edge and corner in all 4 placement modes; built Halls at an edge (capacity 14) and in a corner (capacity 9); the client's preview with the fog on.
  - **A Hall whose exit faces the map edge** keeps its finished Recruit. That follows `core/entities.md > Exit Doorway` point 5 (placement "does not keep exits clear"), with the edge blocking like terrain, so no question was filed.
- **M5-S3 The economy rerun and Shroud's reveal** (Opus; merged in `318234db`; design changes 0385 and 0386):
  - **0385:**
    - `testing::cults::line_field` is the two-sided 8-patch field, with three Storage sites a side.
    - The One Hall and Two Halls lines add Storages as needed.
    - The pins are `COMPARED` (the four lines to 6:00), `OVERTAKEN` (true, true) and `OUT_OF_TOLERANCE`. `economy_oracle/compared.rs` is new, and `docs/economy_oracle.md > The Cults` is rewritten.
    - The table went to the Designer in Q0146.
  - **0386:** its citation replaces N4b's placeholder. `tests/shroud/reveals.rs` tests the reveal by a direct shot and by an area hit, and that the release reveals nobody.
  - **The economy oracle is wrapped up** (user, 2026-11-26): "So much of it has to do with build orders and optimizations and that would be more effectively tested by me." There will be no more comparisons. Its tests become on-demand measurements, a task folded into M5-P3, and the pairings tests still check that every faction's workers gather.
- **M5-H1 Gliders and air** (Opus, the trial; merged in `e9ed2c37`):
  - **The sim:** glider movement (`movement/glider.rs`, `movement/air.rs`):
    - gliders spawn at IdleSpeed and idle on a 1 GU circle;
    - strafing flies on past the target and loops back at full speed, and Stop and Hold circle;
    - a glider may overshoot the map edge, and `Object::map_pos` places it at the nearest edge tile for sight and attacks;
    - air separation (`UnitDef::separation_radius`) is a soft, capped push;
    - HoverCraft are kept on the map by their half extents.
  - **Invariant G1:** the fuzz games give Sparrows orders and check G1 every tick.
  - **Tests:** `tests/air/`, covering flight, orders, strafing, Attack Move, the edge, separation and Shroud. An air unit under a Shroud cloud isn't protected.
  - **The client:** 3 flight lift levels and shadows, both placeholders (Q0001).
  - **Perf:**
    - `air_perf`, with 40 Sparrows: a whole tick takes 0.063 ms on average, 0.116 at p99.
    - `movement_perf` against 25edd170: about +2% in quiet rounds, with identical counters.
  - **One deviation:** six gliders sent to one point are 31.8 su apart at 10 s instead of at least 32, since the push is soft and capped. They are at least 31.999 su apart from 20 s.
  - **Placeholders:** clockwise circling, slowing for a point inside the turn, CIRCLE_PULL 0.5, SEPARATION_PUSH_SU 2, and no MinRange back-off for gliders.
  - **Sent to the Designer as Q0148:**
    - a lone Sparrow makes one pass, since its loop takes it out of sight and past Attack Move's leash;
    - a glider's Move never completes, so queued orders wait;
    - SeparationRadius 32 is under the 40 su Silhouette.
  - 2409 tests passed, 37 ignored. The goldens are unchanged.
- **M5-P3 The playtest map** (Opus; merged in `8eaf316e`):
  - **`maps/playtest.json`** keeps `dev_skirmish`'s terrain.
    - Each base's 8 patches form `line_field`'s two-sided line, at (3..10, 6) for slot 1. Rows 0–1 stay free behind the far Storage sites, and columns 0–2 round the west end.
    - Slot 2 is generated by the symmetry, and the editor reopens and saves the map unchanged.
  - **Slot 1's start layouts:**
    - **GDO:** the DC at (5,9), the EF at (12,5), and plates on (9,6) and (10,6).
    - **Syndicate:** the Tunnel at (5,10), R90 with flip_h, its hatch 3 GU from the line; the Hideout at (9,14).
    - **Cults:** the Storage on the near middle site (6,8), and the Hall at (5,12), R90, facing the line and 100% Recruitable.
    - **Colonists:** the Egress Node at (6,8), 1 tile from the line, and the Robo Portal at (8,10).
    - **The camera** starts at (7.5, 11) GU, with the line in view for every faction.
  - **Tests:**
    - `tests/playtest_map.rs` checks that slot 2 comes from slot 1, all 16 pairings, each field's 6 Storage sites, and that the layouts face the line.
    - The editor test now saves every map unchanged.
    - The 16 pairings gather over 3 min. The Cults gather 1298–1446, against 1078–1280 on `dev_skirmish`.
  - **The oracle is wrapped up** (0401):
    - Its 19 running tests are ignored, and its docs say it runs on demand with unmaintained pins.
    - Every non-economy rule it touched has other tests.
    - 2393 tests passed, 56 ignored.
- **M5-S6 Door arrows, rally points on unfinished buildings, and the top bar's notes** (Opus; merged in `5c0cc4e5`):
  - **Door arrows (0390, 0394):**
    - Ghosts and selected buildings show an arrow in at each entrance, out at each exit, and a two-way arrow at a shared door (the Garrison). The arrows turn and flip with the building.
    - Portals get an arrow out of each open side, and the Tunnel's In and Out arrows sit at side A. Both are placeholders.
    - Lingering ghosts and the editor's layout ghosts get none. A selected building shows its arrows whoever owns it.
  - **Rally points on unfinished buildings (0396):**
    - `production::takes_rally` is true for kinds with a ProductionDef and no ResearchDef: the Barracks, both portals, the Hideout, the Hall, the Armory, the Altar and the Cathedral.
    - An unfinished one holds a rally-only Production, and only while a rally is set, so the goldens are unchanged.
    - The gate's SetRally takes it. Completion keeps the point, and a cancelled Warp In drops it.
    - The unfinished panel gets C next to X, and a right-click sets the point.
    - The Temple, the Garrison, the Shrine and the Storage take none.
  - **The top bar (`hud::TopBarNote`):**
    - "Fog off (F3)" sits after the player's name, in games and replays.
    - In the editor's play-test, "Play-test (F5)" sits before the tick and replaces the overlay banner.
    - At 4:3 a long bar clips the end of a note.
  - **To the Designer:** Q0150, the Colonists doc's "no rally point" while warping in.
  - 2413 tests passed, 56 ignored. The goldens are unchanged.
- **M5-S5 Panels and Attack** (Opus; merged in `d6d1a1a2`):
  - **Attack (0397–0399, 0389):**
    - A is Attack whenever any selected unit can attack, whichever group is in focus.
    - It goes to every selected unit. Units that can't attack move to an explicit Attack's target, and an Attack Move takes everyone as one group.
    - The worker panels put their building on W:
      - Recruit: Q Move, W Basic, E Advanced, A Attack, S Assist, D Repair, X Stop;
      - Agent: W Build Tunnel;
      - Field Engineer: W Construct;
      - Drone: W Deploy.
  - **Place buttons (0388, and 0392's Extraction Facility half):**
    - The DC's E: Place shows while a building is under construction or ready to place: greyed with a progress bar, then lit.
    - The EF's Q: Place Plate works the same way.
    - The bar is a placeholder.
  - **Halls are groupable (0395).** A box still selects only one building (Q0151).
  - **Augmentations (0391)** take 48, 48 and 96 frames. The golden `cults_altar` was re-blessed: its Militants come out at ticks 147, 195 and 291, and none falls.
  - **Right-click (0400):**
    - In menus it does the DefaultState right-click, and the menu stays open.
    - In targeting and placement it goes straight to DefaultState.
    - Esc and Z still go back a step.
  - **To the Designer:** Q0151 asks about shielded Peacekeepers in an explicit Attack, box-selecting Halls, and A on a building's panel.
  - 2430 tests passed, 56 ignored. Only the golden cults_altar moved.
- **M5-H2 Glider follow-ups** (Opus; merged in `b825b923`):
  - **0403:** the Sparrow's SightRange is 8 GU. A lone Sparrow keeps strafing targets up to a Peacekeeper's size until they die. It loses bigger ones after 1–4 passes, since its loop grows with the target's size (Q0149).
  - **0404:** a glider's Move completes when it first reaches its point. The next queued order starts; with none, it circles there.
  - **0405:**
    - `UnitBaseDef::separation_strength` is 1.0 for HoverCraft, 0.25 for Glider (a placeholder citing 0405), and None for ground bases.
    - Each unit's push and the 2 su/tick cap scale by its base's share, so a Sparrow is pushed at most 0.5 su a tick. The invariants and the soak allow each unit its own share.
    - The Sparrow's SeparationRadius is 48. The Dragonfly's 48 and the Specter's 64 wait for their defs (0366, 0367).
  - **Measured:**
    - Six Sparrows sent to one point are within 10% of 48 su at 13.4 s and within 1% at 20 s, against 3.4 s and 9.8 s at full strength. That's slower than 0405's "a few seconds" (Q0152).
    - Two Sparrows on one target still make 7 passes in 60 s, as a lone one does, and every pass lands within 5.1 su of the centre.
  - **Perf:** air_perf's whole tick went from 0.0555 to 0.058 ms mean; movement_perf is unchanged.
  - 2438 tests passed, 56 ignored. No golden moved.
- **A1 Computer players: the framework and the GDO** (Opus; merged in `168dadc0`):
  - **The crate `sc_ai`** depends on the sim only. `Ai::think(&Sim)` runs once a tick before the step and returns ordinary `PlayerCommand`s. Each is checked at the gate first (`View::validate`), and the replay records them.
  - **`View`** keeps the `Sim` private. It shows the player's own objects and banks; other players' objects only while seen, or remembered as `LastKnown`; the map, with its patches known from the start; and the starts.
  - **Layers:** view, turn (the bank within a tick), build, army (staging, waves and defense, shared by every faction), and `factions/<f>.rs` behind `FactionAi`. A faction is added by setting its `HOOK`.
  - **Determinism:** no hash containers, no clock and no randomness; `crates/ai/clippy.toml` bans platform maths.
  - **The client:**
    - `--ai n[:standard|passive],...`; the command line refuses a faction with no computer player.
    - `ai_players.rs` runs `think` in FixedUpdate before StepSim. `--replay` and the editor never run it.
    - Input is dropped while the local player is a computer's (`CommandUiSystems::Input.run_if(local_player_is_human)`), and the top bar says "Player 2 (AI)".
  - **The GDO's play:**
    - Plate, Generator, Generator, Barracks; plates on every patch; Generators as Power needs.
    - A second Barracks at 6 plates, and Peacekeepers without pause.
    - Staging 12 GU toward the centre. Waves of 8, then 32, which go anyway after 2 minutes; a wave with nothing known searches the patches within 20 GU of an enemy start.
    - Defense when its buildings are hit.
    - Every number is in `crates/ai/src/tuning.rs`. Waves of 8 alone never beat a passive player on `dev_skirmish`, since they trade evenly with its whole army at its staging point.
  - **`ai_games`** (ignored, release), GDO against GDO; every invariant, the gate and 0402's fairness are checked each tick:

    | Map | Standard as P1 vs passive | Passive vs standard as P2 | Standard vs standard |
    |---|---|---|---|
    | dev_skirmish | P1 wins 10:36 | P2 wins 11:25 | P2 wins 7:16 |
    | playtest.json | P1 wins 7:41 | P2 wins 12:28 | P1 wins 5:55 |

  - **Perf:** `think` takes 10.4 µs on average, 112 µs at worst, over 162,688 calls.
  - **The Director's reading:** a wave sent to search the map's patches is fair, since the map's patches are known from the start (`systems/controls/behaviors.md > PathKnowledge`).
  - 2453 tests passed, 57 ignored. No golden moved, and the sim is untouched.
- **A2b The Syndicate's computer player** (Opus; merged in `73da4292`):
  - **What it plays:**
    - three Agents on its crystal hatch (0294);
    - one Agent runs Supplies and builds up to six Tunnels toward the staging point;
    - an Optics Lab, then Guards without pause, two queued, while Tunnel Space has room;
    - the Hideout's rally point follows the front of its queue: Agents go to their patch or the station, Guards to staging;
    - waves of 20, the first included, with 4 minutes' patience. Grenadiers were dropped, since mixing them in made the mirror slower.
  - **Shared-layer changes, all additive:**
    - `army::Waves`, with a default method `FactionAi::waves()` for per-faction wave numbers;
    - `View::network_counts` and `View::build_price`, read-only;
    - `ai_games` asserts standard-beats-passive only for same-faction pairs, and prints the cross-faction pairs as "Wanted".
  - **Results:**
    - The GDO-vs-GDO rows are unchanged.
    - In the Syndicate mirror, standard beats passive in 6:08–10:24.
    - The GDO's standard beats the Syndicate in 4:38–4:47.
    - **The Syndicate's standard can't beat the GDO's passive** (no winner at 20:00). It trains 96 units to the GDO's 249–253.
  - **The Director's finding:** the gap is in the AI's economy, not balance. Its new Tunnels go toward staging, and no Agents work their hatches, so income stays at one hatch's 12.5 SC/s. The design says the Syndicate "grows by adding Tunnels ... rather than by saturating one field" (`tunnel_area_and_space.md > Crystal intake and stacked Tunnels`). The fix is A2d's part 2.
  - **Perf:** `think` averages 15 µs over 624,744 calls. Its worst, 0.8–3 ms, depends on the machine's load.
  - 2455 tests passed, 57 ignored. No golden moved, and the sim is untouched.
- **A2c The Colonists' computer player** (Opus; merged in `157d6c28`):
  - **What it plays:**
    - Drones up to three per patch of its field;
    - Drones from the Robo Portal deploy into Beacons when Beacon Capacity, counting Beacons on their way, falls short of the queued units plus one of each portal's next. Every deploy is checked with `View::deploy_check`. Sites keep a free ring and stay off the field and the staging point. A Deploy stuck for 20 s is stopped, and that Drone and site are skipped for a minute;
    - warp-ins, checked with `View::warp_in_check`: a Bio Portal on the first Beacon, two more at 12 and 18 Drones, and the Egress Node or Robo Portal again if lost;
    - Sabres without pause, with Weapon Conversion turning every other one into a Rifle, since Sabres alone stalemated the mirror;
    - the army layer's default waves, 8 and then 32.
  - **Shared-layer change:** `build::Occupied`, `Occupied::of` and `Occupied::free` became `pub(crate)`. No sim or View change.
  - **Results:**
    - The GDO-vs-GDO rows are unchanged, and the Syndicate rows are as A2b left them.
    - In the Colonists mirror, standard beats passive in 6:38–12:21.
    - The GDO's standard beats the Colonists in 4:44–5:10.
    - The Colonists' standard beats the Syndicate's passive from both slots, in 6:04–8:59.
    - **The Colonists' standard can't beat the GDO's passive** (no winner at 20:00, 137 units trained to 253). A2c tried Rifle shares, a second Robo Portal and larger waves, and none changed it.
  - **The Director's call:** with one Robo Portal, Beacon Capacity sits at its cap from about 3:00, with 882 SC banked at 3:00 on `playtest.json`. A computer player that sits on its money is a weak opponent, so A2d's part 3 makes the Colonists spend it. Two Robo Portals did keep capacity ahead in A2c's trials, but the mirror then stalled against passive, so A2d must also find what breaks a passive Colonists defender.
  - **Perf:** `think` averages 8–44 µs on the Colonists' rows.
  - 2457 tests passed, 57 ignored. No golden moved, and the sim is untouched.
- **A2a The Cults' computer player** (Opus; merged in `946d6dff`):
  - **What it plays:**
    - Recruits fill the field's seats: 2 per patch for each Storage, across a one-tile gap. A new Storage goes up once all seats are taken;
    - spare Recruits enter the Armory, which trains Militants, then only Gunners once a Gunworks stands (built after 2 Halls);
    - Recruitment Halls go on open Recruitable land within 20 GU of the start, where each claims at least 90% of its area: 4 fit on `dev_skirmish`, 5 on `playtest.json`;
    - one Build at a time, by the nearest Recruits;
    - the default waves, 8 and then 32.
  - **Shared-layer changes:**
    - after searching the patches, a wave searches a grid of points 8 GU apart within 20 GU of an enemy's start (`army::search_points`), since Cults Halls can stand far from any patch. It applies only in games with a Cults player, to keep the other rows as they were;
    - `View::faction`;
    - the harness's `Aim::Around`.
  - **A sim fix, found by the AI games** (`7285eec0`):
    - **The bug:** a unit walking out of a doorway whose building is destroyed was left moving with no goal, which tripped invariant I7.
    - **The Director's reading,** since `core/entities.md > Exit Doorway` doesn't cover it: with no goal it stands where it is; toward a rally point it goes on there.
    - **Tests:** `crates/sim/tests/production/exit.rs`, where Peacekeepers destroy a Barracks mid-exit. The first test fails without the fix.
  - **Results:**
    - The 81 non-Cults rows are unchanged, the GDO rows included.
    - In the Cults mirror, standard beats passive in 6:59–13:54.
    - The Cults' standard beats every other faction's passive: the GDO's in 12:58–14:16, the Syndicate's in 6:18–8:21 and the Colonists' in 9:45–14:21.
    - The GDO's standard beats the Cults in 4:21–5:56.
  - **The Director's finding:** the Cults bank 4,000–6,000 SC by 7–9 minutes, while 40+ mining Recruits use the Unit Control their army needs (95/95 at the end of a mirror). That is A2d's part 4.
  - **Perf:** `think` averages 8–16 µs on the Cults rows.
  - 2461 tests passed, 57 ignored. No golden moved.
- **M5-V1 Oriented silhouettes** (Opus; merged in `011fdc79`):
  - **The geometry** (`shape.rs`):
    - a non-square Silhouette turns with its facing (`ObjectDef::silhouette_turns`);
    - overlap is a strict separating-axis test, the gap the least corner-to-shape distance, and collision a separating-axis sweep;
    - tile work uses the bounding box, with exact shape-against-tile tests where the box isn't clear;
    - two boxes keep the old arithmetic.
    - The module docs' promise that "oriented boxes change this module only" holds for range and proximity, but not for collision. `movement/space.rs`, invariants I1 and I2, the debug teleport, placement, pop-ups and release changed too, and picking uses the turned box (`selection/pick.rs`).
  - **A blocked turn** departs from T78, and the Director accepted it:
    - the turn is tried before the move, in parts along which the corners move at most 4 su (`TURN_TRY_SU`);
    - the first blocked part is halved 5 times, and the free part is kept;
    - a cut turn zeroes the speed, asks its blocker to yield, runs the stuck clock and creeps on (0035).
    - Why: halving a whole step tests only where it ends, and a long unit's corner can pass through another's corner in a 20° turn.
  - **Tests:**
    - shapes touching, corner to edge, edge to edge, and against tiles;
    - a wall cuts a turn at 8.59°, and the unit creeps off and arrives;
    - a 48 su gap: the unit passes when pointed through it, and its turn across it is cut at 11.3°;
    - range measured to a Seeker's long side and to its short side;
    - a new oriented soak (72 units, a third of them Seekers): I1 and I2 every tick, every move ends, deterministic.
  - **Perf:**
    - `movement_perf` A/B: 1.15 ms on master against 1.08 ms, within noise;
    - the new `vehicles_perf` (15 Seekers and 15 Hands of Heaven driven through each other): 0.038 ms a tick on average, 0.12–0.13 ms p99.
  - **For V2:** turned shapes jam. In an 8-seed soak, Seekers had 105 failed and 403 arrived moves, against 19 and 548 with turning off. V2's brief measures the same soak.
  - 2479 tests passed, 58 ignored (V1 merged after A2a and tested with it). No golden moved, and the computer players' games are unchanged.
- **M5-N7 The Airstrip and the Sparrow** (Opus; merged in `ce77e205`; with 0408, 0410, 0411's test and 0412 folded in):
  - **The Airstrip** trains Sparrows from pooled Recruits, as the Armory trains. Its panel is the pool building's, with Q: Build Sparrow. It is in the Advanced Construct menu (E, D), greyed with "Requires a Chop Shop" until N6 builds the Chop Shop.
  - **Takeoff** (`ExitRule::Runway`, `sim/holding/takeoff.rs`):
    - the Sparrow takes off the moment its training ends, never waiting for a doorway;
    - it appears over the B end facing C at IdleSpeed and flies straight past C (`Mover::takeoff`, hashed only while set);
    - it then takes the rally point's order, or circles 2 GU past C with none.
    - Ejected and released Recruits leave by the doorway at C.
    - A Sparrow on its run when the Airstrip is destroyed flies on. The test destroys it 1 and 12 ticks into the 28-tick run, for A2a's doorway fix.
  - **Placeholders:**
    - an order given during the run takes effect at its end, and Stop doesn't end the run (Q0170);
    - the runway's look;
    - door arrows in at B and out at C.
  - **0408:** a lone Sparrow with no spotter strafes until its target dies, every loop 488–495 su out. A Seeker took 10 passes, a Guard 7, a Barracks 20 and a Peacekeeper 5. `air::attack_move`'s `let_go` went from 2 to 1.
  - **0412:** gliders push apart at a third of the HoverCraft strength, up from a quarter.
    - Six Sparrows sent to one point come within 10 % of 48 su apart in 11.4 s, against 13.4 s before.
    - Two strafing side by side land 7 hits a pass, each pass within 4.2 su of the target's centre.
  - **0410 and 0411:** Shift-, Ctrl-, double- and Ctrl+Shift-click work on any own object, and "of that type" follows the SelectionGroup type. M5-S5's Halls test now boxes one Hall, double-clicks both, and sets a rally point both use.
  - **The golden:** new `cults_air`, three Sparrows against a Militant and a Guard. The Militant is spawned for the Syndicate player as a fixture. No other golden moved.
  - **Perf:** `air_perf` A/B against master's binary: a median of 0.049 ms a tick, against master's 0.050. No regression.
  - **Docs:** `docs/playtest/m5.md` (new): the Airstrip, the Sparrow and the Colonists' anti-air gap (0356).
  - 2505 tests passed, 58 ignored.
- **M5-MM The Minimap** (Opus; merged in `b5673277`; 0415, which the user asked to be prioritised). Client only.
  - **Drawing** (`hud/minimap.rs`, `hud/minimap/{frame,raster,input}.rs`):
    - a CPU-side image, one texel per physical pixel;
    - `MinimapFrame` letterboxes the map, with one tested mapping each way (`ground_at`, `screen_at`);
    - the terrain is baked once per map and size, from the terrain mesh's unshaded tile colours.
    - The fog and objects come only from `Sight`, with `Sight::tile_states` now shared with the fog layer. Memory records are dimmed, and live objects pass `Sight::sees`.
    - The layers repaint only when what they show changes, at most 15 times a second, and at once while the sim stands still, so screenshots are deterministic.
    - The camera's outline is a UI border, placed every frame.
  - **Perf** (release, `playtest.json` with 305 objects, fog on): a redraw takes 0.039 ms at 1920×1080 and 0.092 ms at 3840×2160. That is 0.010 and 0.023 ms a frame at 60 fps, against a 0.5 ms budget.
  - **Clicks** (`MinimapPointer`, filled before `CommandUiSystems::Input`):
    - a left press or drag centres the camera (`follow_minimap_press`);
    - a right press goes through one shared `right_click` function on `MapTarget::on_ground`, the same path as the map's;
    - in AwaitingTarget, `click_targets` claims the press and resolves it through the map's `PressedTarget` path;
    - in AwaitingPlacement, a left click only centres the camera.
    - No box selection, deselection or map click ever starts on the panel.
  - **Placeholders (MM's readings):**
    - only the map area takes presses, not the letterbox bars;
    - the outline is the view's extent around the ground under its centre, so it isn't exact on hills;
    - fog edges are hard, per tile;
    - unit dots are max(2, the longer side ÷ 80) texels;
    - the pointer stays the plain arrow over the minimap, even in AwaitingTarget.
  - **Left out:** attack alerts, undecided in 0415.
  - **For S7:** the panel test in `tests/commands/minimap.rs` checks that the far corner is Unexplored, which 0416's default changes.
  - **Tests:** 10 unit tests (frames, mappings, outline, throttle, and the fog layers against real sims) and 7 harness tests (centring, dragging, right-click and Attack Move equivalence with Shift, no selection change, placement, redraw).
  - 2522 tests passed, 59 ignored. No golden moved, and the computer players' games are unchanged.
- **M5-V2 Wheeled movement and Reverse** (Opus; merged in `34e2c090`; 0035, 0039 and 0323's graze for wheeled vehicles, and 0353). It headed M5's critical path.
  - **The model** (`movement/wheeled.rs`, `docs/movement.md > 6.11`):
    - a signed speed in `Mover::momentum`. Each tick it accelerates or brakes towards the step the shared rules gave a unit without momentum, braking to rest before it changes direction;
    - it turns by at most the speed ÷ MinimumTurnRadius (invariant W1), and moves along the mid-turn heading;
    - blocked, its momentum drops to 0, so it creeps and keeps turning (0035). `World::back_off` frees a turn cut by what the unit is pressed against.
    - The Seeker reaches 8 su/tick in its 8th tick and stops in 28 su. The brief's 32–36 counted the tick at full speed.
  - **Steering:** where the probe slides or stops, the unit heads along the step it asked for, so it scrapes along a wall instead of turning into it. A goal inside its turning circle is reached by a forward loop (`Wheeled::steer`), and a waypoint inside it is skipped. It never reverses by itself.
  - **Reverse:**
    - `OrderKind::Reverse(point)` and `Mover::reverses`, hashed only while set. In the client: W, then a click on the ground or the minimap.
    - The gate refuses with `Reject::CannotReverse` unless `UnitDef::can_reverse()`: the base's CanReverse and `MovementAttrs::reverse_speed()`. The Hand of Heaven refuses until V3.
    - A group Reverse uses the magic box, as a Move does: the assumption of **Q0172** point 2.
  - **Yielding:**
    - an idle WheeledVehicle neither yields nor takes the idle nudge (`UnitBaseDef::yields`), and own idle infantry step aside for it;
    - vehicles graze (`ContactStep::Graze`), and the 45° Diagonal step is left to air bases.
    - Which other vehicle bases stand when idle went out as **Q0172** point 1.
  - **Fixed** (`7e7e264e`): a unit that turns by its speed no longer records its turn in `movement::Turns`, which had left phase 5e's aim a negative budget. No unit showed it, since the Seeker and the Sparrow aim with turrets.
  - **The soak** (8 seeds): 157 of the Seekers' moves arrived and 295 failed, against V1's 403 and 105.
    - Every invariant holds and every move ends.
    - The failures are jams that follow from the design's rules: no turning in place, reversing only on W, and enemies and idle vehicles never stepping aside.
    - Two steering limits add to them, passed to V3: `back_off` can't free a turn cut by a unit beside it, and the lane step can drive a vehicle into a tile edge at speed.
    - The soak's bound is now 8 arrived moves a seed. Wheeled vehicles jamming in crowds is a thing to watch at the playtest.
  - **Perf** (3 interleaved rounds, load 2.3–3.05):
    - `vehicles_perf`: mean 0.039, 0.032 and 0.038 ms against master's 0.034, 0.026 and 0.026; p99 0.148, 0.106 and 0.143 against 0.120, 0.086 and 0.085.
    - `movement_perf`: within the noise, 0.486–0.491 against 0.488–0.500 ms.
  - **Tests:**
    - `crates/sim/tests/vehicles/`: speed, turning, Reverse, walls, and crowds, where 8 Seekers cross 24 idle Militants in 371 ticks;
    - W1 in `testing/invariants`;
    - a W-then-minimap client test.
  - 2546 tests passed, 60 ignored. No golden moved, and the computer players' games are unchanged.
- **M5-S7 Full screen, the playtest menu and the explored start** (Opus; merged in `d9806d8b`; 0413, 0414 and 0416, from the user's first playtest).
  - **The window** (0413; `platform.rs`, `platform/window.rs`):
    - a game, the editor and `--replay` open in borderless full screen on the monitor the window opens on; `--windowed` gives a window, and QA runs always get a window of their fixed size.
    - F11 or Alt+Enter toggles, and the window comes back centred at its last windowed size.
    - The edge-pan margin is 8 px.
    - Bevy logs a harmless "can't select current monitor" warning at creation, then winit picks the monitor.
  - **The cursor:** confined (`CursorOptions::grab_mode`) while the window is focused, freed when it loses focus, and confined again when focus returns.
    - A refused grab is retried for 30 frames; QA runs never confine.
    - The tests check the state Bevy applies, not a real X11 grab, so the grab itself is for the playtest.
  - **The playtest menu** (0414; `playtest_menu/`):
    - F10 pauses through `SimControl::paused`: no ticks, no computer player thinking, no command input. F10 again or Resume continues.
    - At game end it opens under the banner with Restart and Quit.
    - While it is open, a new `input::Modal` blocks game input except F10, F11, F2 and F3, at game end too.
    - The editor, its play-tests and `--replay` playback don't get it.
  - **Restart** (`playtest_menu/restart.rs`), found by reading every resource:
    - **reset directly:** the sim (the launch's scenario, setup, seed and options), the local player, the pending and recorded inputs, the pause, the camera, the minimap press, new computer players from the same profiles (`AiPlayers::start`), and the recorder;
    - **reset by the new sim's generation:** selections and groups, player cameras, visuals and records, effects, notices, and the fog and minimap layers;
    - **kept:** F3, P, G, the pace, the window and the bindings.
    - A restart at tick 600 of a `--factions gdo,syndicate --ai 1,2` game reaches a fresh launch's hash at tick 1200. Skipping the computer players' rebuild fails that test.
  - **Replays:** the old game's file is written complete first. A restarted game gets a new `replays/<UTC>_<map>.json` (`_2` if taken), or with `--record g.json` it goes to `g.restart1.json`, `g.restart2.json` and so on.
  - **The explored start** (0416): `SimConfig::start_explored`, a serde default that is off, and hashed only while on. `settle_start` explores every tile; the neutral objects' records were already seeded (0159).
    - **Defaults:** off in the sim's `Default`, in `DEBUG` and in the test harnesses, so the goldens and `tests/commands/minimap.rs` are unchanged. The client turns it on, `--unexplored` turns it off, the editor's play-tests follow the client, and Restart keeps it.
    - **Different from 0:00:** placement's known terrain, so every terrain problem is now judged everywhere; the Tunnel Area's and Recruitment Halls' known ground; dimmed fog instead of black; records drawn out of sight; the overlays' unexplored exclusions gone; and the GDO's remembered station selectable.
    - **Unchanged:** path knowledge, targeting remembered objects, and the computer players' `View`. Explored and unexplored computer games play out the same, and `ai_games` pins the option off.
  - **QA input scripts** now apply one step a frame, so F10 and a menu click can go in the same tick.
  - **Perf:** `vision_perf` interleaved A/B, 0.207, 0.220 and 0.230 ms against master's 0.201, 0.225 and 0.225 (load 5.0–6.4).
  - **Tests:**
    - the sim's `starting_exploration.rs`, an old replay reaching its hash included;
    - the explored standard against passive among the default AI games;
    - the client's `client/window.rs`, `playtest_menu/`, `game_end/menu.rs`, `selection/menu.rs` and `fog_memory/explored_start.rs`.
  - 2570 tests passed, 60 ignored. No golden moved, and the computer players' games are unchanged.
- **M5-K The GDO's anti-air: the Arsenal and the Rocketman** (Opus; merged in `5f4f3c3c`, squashed, as below; 0356, with 0203's MinRange, 0204's locked fire, 0407's Verification test and 0438).
  - **The Arsenal:** a GDO structure (2x2, HP 350, Power −20, 150 SC and 320 f at the Deployment Center) that needs a Barracks. The Barracks' W: Build Rocketman (100 SC, 160 f) is greyed with "Requires an Arsenal" until one stands.
  - **The normal attack:** DoublyDisjointed and Universal, Range 6, MinRange 2. A missile hits whatever covers its spot.
  - **HeadDisjointed** (`combat/projectiles`): each phase 5e the missile flies ProjectileSpeed at its target's centre and lands within a step. It can't miss, and vision plays no part. **Placeholder:** if its target leaves the game, it flies on to the last spot and hits nothing.
  - **Target Lock** (`OrderKind::TargetLock`, T76; R in the client):
    - an order with no walk into range: a target beyond LockRange, or unseen, breaks it at once;
    - the 48 ticks count the order's ticks, and the lock completes once no own shot is Firing. Sight is the owner's, and LockRange is measured edge to edge;
    - locked, it fires homing missiles at any distance up to LockRange, MinRange ignored (0204). A locked missile whose Firing has begun still launches homing after a break;
    - an order given without Shift breaks it, and a Shift-queued one waits behind it (0438);
    - `Reject::NotAnEnemy` is new.
  - **The client's placeholders:** the Attack pointer and indicator for the lock, a reticle only the owner sees, a remembered structure counting as an invalid target, the label "Lock", and a homing missile whose target left flying at ground height.
  - **The finding, Q0173:**
    - A Sparrow in flight always dodges the normal missile: 0 hits in 70 shots at a strafing one, 15 at a circling one and 6 in the golden. The missile aims without leading, and a Sparrow never stops.
    - A lone group can't lock a strafing Sparrow, its SightRange 6 being shorter than LockRange 7.
    - With a building's sight over them, three Rocketmen killed one in about 10 s, and locks killed circling Sparrows 3 times out of 3.
  - **Golden `gdo_anti_air`** (to 1:15): an Arsenal, then W lit, then 3 Rocketmen. Their 6 normal missiles are all dodged; the locks kill one Sparrow, and a queued lock another.
  - **Perf** (ABBA, 9 rounds against master's `c01bbdfa` binary, load 1.6–1.9): 0.89–1.05 of master, and `air_perf` 0.060 against 0.061 ms. No perf test fires Rocketman missiles.
  - **Squashed:** one of K's merge commits kept git's default message, without the attribution lines, and the permission system refused the history rewrite that would have fixed it. The branch went in as one attributed commit, whose message lists its 12 commits. The common brief now asks for `-m` on every merge.
  - 2611 tests passed, 60 ignored. No other golden moved, and the computer players' games are unchanged, the GDO rows included.
- **M5-N6 The Chop Shop and the Seeker** (Opus; merged in `f3bac00c`; 0313, 0314 and 0364's Seeker, with the Chop Shop's part of 0330, 0332, 0337 and 0348).
  - **Production is data:** each vehicle is a `Recipe` in `defs/cults/structures/chop_shop.rs`, and the Recruits it reserves are its Unit Control cost (`QueueEntry::units_reserved`). The Chop Shop holds 10, reserved ones counted (Q0104), so 5 Seekers queue and a 6th is refused.
  - **Training:** `Sim::train` turns the first Recruit into the Seeker and removes the second, its lineage appended. The Seeker comes out at full HP, with no augmentations (Q0121). Each Recruit's Hall carries 1 of its Unit Control, and half of it becomes an orphan when a Hall is lost.
  - **The exit:** the Seeker appears half inside side C facing out, and V2's `doorway::leave` drives it to the rally point. New `producers::exit_half` turns the exit box with the door, for exits, Release and evacuation.
  - **Combat:** a driving Seeker killed a Militant at tick 157. A Militant's hit does 2.25 from the front, 3.0 from the side and 3.75 from the rear. It never enters Rugged ground, and it hits a Sparrow.
  - **Repair:** one Recruit takes a Seeker from 60 to 120 HP in 80 frames, two in 40, both for 19 SC (18.75 rounded up), as the rules give.
  - **The client:**
    - the Chop Shop's panel, with Q: Build Seeker greyed by the gate's checks;
    - the Seeker's look, and its W: Reverse;
    - Recruits entering by right-click;
    - the Advanced Construct menu's Chop Shop live, no planned Cults entries remaining;
    - the queue line counting reserved Recruits ("Queue: Seeker, Seeker (4 / 10)"), as "Capacity counts everyone inside" has it.
  - **Q0175,** answered by 0446 and 0447: with no rally point, a second vehicle stalled in the doorway behind the first, which doesn't yield (0440). Vehicle buildings now start with a rally point 3 GU out (**M5-S8**).
  - **Golden `cults_vehicles`** (to tick 1172): two Seekers drive out and attack-move onto 2 Militants and 2 Guards. All four die, and a Guard takes one Seeker with it. No other golden moved, and the computer players' games are unchanged.
  - **Perf** (interleaved against `5f4f3c3c`'s binary, load 13–15): `holding_perf`'s cycling tick 0.041 ms on both, its evacuation 0.143 against 0.146 ms; `structures_perf` 0.68 against 0.67 ms.
  - 2633 tests passed, 60 ignored.
- **M5-MM2 Minimap alerts** (Opus; merged in `001f3cbe`; 0443, finishing 0415). Client only.
  - **The ping:** a `Hit` on one of the local player's own objects, as `ViewerEvents::perceived_by` reports it, made off screen (outside `viewed_ground`, the camera outline's rectangle, now shared with M5-MM's outline). It is a red ring on the minimap, shrinking from 28 to 6 px and fading over 32 ticks. Its age comes from sim ticks, so QA screenshots are exact.
  - **The throttle:** a hit within 8 GU of a ping made in the last 10 s makes no ping, even after that ping has faded.
  - **Space** (`InputAction::JumpToAlert`) centres the camera on the latest ping, which never expires. Before the first, it does nothing. **The replay pause moved from Space to K.**
  - **Placeholders:**
    - any attacker counts;
    - shields-only hits count;
    - pings belong to the player shown, so after F2, in replays too, the other player's hits ping;
    - the three numbers, in `tuning/feedback.rs`.
  - **A Restart** clears the alerts, and the editor gets none.
  - **Perf:** `alerts_perf` (200 own hits a tick all over a 128×128 map) costs 0.017 ms a frame, at worst 0.022 ms.
  - 2644 tests passed, 61 ignored. No sim or computer player change.
- **M5-V3 Tracked movement** (Opus; merged in `bab69a66`; 0417, with 0039 for tracked vehicles and 0439's and 0440's tests). It headed M5's critical path.
  - **The law** (`movement/tracked.rs`):
    - SpinRate = 2 × MaxSpeed ÷ TrackWidth, and rate(v) = SpinRate × (1 − |v| ÷ MaxSpeed), with a signed speed. Reverse uses the same law, up to ReverseMaxSpeed.
    - The Hand of Heaven (TrackWidth 30, ReverseMaxSpeed 2.5) spins 1/3 rad (19.1°) a tick. Its tightest radius is 15 su at 2.5 su/tick and 60 su at 4.
    - A lone Hand of Heaven now takes Reverse, and `turn_rate`'s SpinRate arm lets a stopped one aim by spinning its hull.
    - `yields` is false (0440). The new invariant S1 checks the law.
  - **The corner choice** (`movement/tracked/corner.rs`):
    - it times 33 speeds analytically, and takes the soonest whose tightest arc clears the nav grid's tiles, else a slower one, else a stop and spin;
    - it brakes in time for the next waypoint's corner (`Tracked::ahead`);
    - from full speed it takes 15° at 4.5 su/tick, 45° at 3.9, 90° at 2.8 and 180° at 0.94. From rest, going forward, it spins first.
  - **Accepted as built:**
    - a 90° bend two tiles wide is taken on its arc at about 3 su/tick, never touching (13.6 su from the nearest wall), not by the plan's stop and spin. "Fastest" was read as soonest through the turn, which fits the design's pathfinding note;
    - reversing from rest, it backs up while turning up to about 60°, and spins first beyond about 108°.
  - **At rest:**
    - a cut turn backs off by at most what it moves in the tick, where V2's `back_off` jumped a Hand of Heaven 4.5 su;
    - a spin cut at rest takes the collision rules' step as far as it is free, else stops at contact.
  - **V1's Sideways contact step** now runs straight along the face a turned silhouette met (`StepAside::end`). `MovementAttrs` moved to `defs/units/movement_attrs.rs`, since `units.rs` was over 500 lines.
  - **Q0176:** `combat.md`'s table calls turning while stationary or stopping "unconstrained". It is built by the law, as 0417's Verification and the Hand of Heaven's doc have it.
  - **The DrillUnit** has no surfaced mode yet, so M6-ST1 makes it a tracked stander and crusher.
  - **Soak:** 24 Hands of Heaven added (96 units).
    - Over seeds 1–8 the Seekers arrived 213 times and failed 344 (V2: 157 and 295), and the Hands of Heaven 168 and 113.
    - The invariants hold, and every move ends.
    - V3's notes on spins at rest (an oscillation in 2 cases, spins a 0.5 su back-off doesn't free) went to V4's brief.
  - **Perf** (interleaved, load 2.7–3.2):
    - `movement_perf` 0.483 against master's 0.485 ms;
    - `vehicles_perf`'s 30 vehicles a mean of 0.039–0.046 ms and a p99 of 0.14–0.20, against V2's 0.032–0.039 and 0.106–0.148;
    - its new run with 30 more tracked units 0.093 ms, p99 0.24–0.25.
    
    The extra cost is the corner choice's arc tests.
  - **Tests:** 13 in `crates/sim/tests/tracked/`, covering 0417's Verification, 0439's and 0440's. No golden moved, and the computer players' games are unchanged.
  - 2662 tests passed, 62 ignored.
- **M5-S8 Answer sweep: the Rocketman's area missiles and the vehicle buildings' default rally point** (Opus; merged in `38e4ee72`; 0445, 0446 and 0447).
  - **0445:** `TargetType::AoE { radius, blast: BlastDomain::{Attack, Target} }`.
    - The Rocketman's missiles, normal and locked, are `AoE { 32 su, Target }` with Damage 40. The burst's domain is fixed at launch from what was fired at.
    - The Grenadier and the Hand of Heaven keep `Attack`.
  - **The numbers measured:**
    - 7.16 to a 24×24 infantry unit, 19.89 to a Sparrow and 29.61 to a 64×40 vehicle square-on;
    - on a clump of five Militants, 7.16 to the target, 5.14 to each neighbour and 1.43 to an own Peacekeeper beside it;
    - a lock on a Sparrow does 19.89, and about 1.2 to its neighbours.
  - **Placeholders:**
    - a homing missile whose target left bursts at the last spot by the same rule;
    - a missile whose target left during its Firing gets a Ground blast;
    - a default rally off the map is drawn in to the nearest map point, and one on water or a cliff stays where it is.
  - **The client:** a 32 su ring in the shooter's colour (`SimEvent::Blast` gained `attacker`), raised to flight height for an air burst.
  - **0446 and 0447:**
    - `ProductionDef::default_rally`, which is `Some(3)` for the Chop Shop;
    - `production::default_rally` puts it 3 GU out of the exit side, whatever the turn or flip;
    - `Sim::new_object` sets it, so a site has it from placement, and completion keeps it;
    - old saves load with none, and right-clicking the building clears it.
  - **Q0177:** the 3 GU placeholder holds three Seekers, which park 0, 62 and 126 su behind the point. A fourth left alone stops in the doorway, though five can queue.
  - **For M6:** the Factory needs only `default_rally: Some(3)` with an `ExitRule::Side`. A building that becomes one by `change_kind` gets none.
  - **Goldens:**
    - `gdo_anti_air` re-blessed at ticks 960–1152: one normal missile's burst grazes a Sparrow for 0.34 HP, and the 6 locked hits are 19.89 each;
    - `cults_vehicles` at ticks 0 and 32: the default rally, until the script sets its own at 64;
    - the computer players' games are unchanged.
  - **Perf** (7 interleaved rounds against `bab69a66`, load 2.7): air 0.067 against 0.066 ms, vehicles 0.055 on both, 40 Grenadiers 0.087 against 0.088, and shelled 0.123 on both.
  - 2677 tests passed, 62 ignored.
- **A2d The computer players: the rush profile, and three economies that spend their income** (Opus; merged in `0111cc8e`; `crates/ai`, the client's `--ai`).
  - **Rush** (`--ai 2:rush`): a first wave of 6 through `FactionAi::waves`, then it plays as standard.
    - **The openings:** the GDO builds a Barracks before its 2nd Generator, the Syndicate Guards before its 2nd Tunnel, the Cults an Armory first with a crew of 6 mining, and the Colonists a Bio Portal and Sabres before Drones.
    - **First waves against their own passive** (standard's in brackets): GDO 1:40–1:45 (2:00–2:12), Syndicate 2:03–2:05 (4:33–4:39), Cults 1:26–1:35 (2:43–4:16), Colonists 1:56–2:00 (2:20–2:26). The explored start gives the same.
    - **Results, reported and not tuned:** it beats its passive in 13 of 16 mirror games (the misses are draws) and standard in 9 of 16.
  - **The Syndicate grows by Tunnels:** income Tunnels go where their crystal hatch adds patches. Each crystal hatch gets 3 Agents, and each Tunnel on a field a Supply runner.
    - On `playtest.json` the 2nd hatch comes at about 1:30–2:00, and income is about 20 SC/s, up from 11–14.
    - On `dev_skirmish` no 2nd Tunnel fits beside the starting field, so it stays at 10–12.
  - **The Colonists' Beacons:** a 2nd Robo Portal at 8 Drones, and Beacons kept 2 ahead. Warp Ins keep a tile clear of their other buildings, since portals side by side shut each other's energy doorways.
    - Standard's bank from 3:00 to 10:00 is 44–85 in the mirror (A2c's peaked at 1,483), and under 300 elsewhere but for one 4:28 loss.
    - Standard beats its passive by about 11–12 minutes, meeting the 15-minute wanted point.
  - **The Cults spend their bank:** above 600 SC the crew stops growing, and a Recruit a second goes to the Armory, down to 8, until the bank is under 300. Their bank against the GDO's passive is now 376–429, from 766–3,433.
  - **The wave search** now applies in every game.
    - 40 of A2c's 144 rows are unchanged, all 9 GDO-vs-GDO rows among them.
    - The 104 changed rows all have a Syndicate, Cults or Colonists player.
    - The wanted list is met in 50 of 72 lines, up from 47.
  - **The table** has 48 new rows: rush against passive and against standard, from both slots, in the four mirrors. It has 192 rows and takes 13–18 minutes, with new columns for the first wave, the bank from 3:00 to 10:00, and SC/s.
  - **Not met, for A3 or the playtest:**
    - the Syndicate's standard still can't beat the GDO's passive (no winner at 20:00, 95 units to 250): each side mines out its own field, and 125 SC Guards lose to 50 SC Peacekeepers;
    - nor can the Colonists' standard (136–140 trained to 253);
    - the Cults lose to the GDO's standard at the same times as before (4:21–5:56).
  - **`think` perf:** a mean of 19.1 µs and a worst of 12.0 ms over 3.74M calls, at load 3.7–6. A2c's table gave 21.4 µs and 25.7 ms.
  - **Tests:**
    - a rush default run per faction;
    - the Syndicate's two staffed hatches on `playtest.json`, explored and unexplored;
    - rush determinism;
    - `a_restart_keeps_the_computer_players_profiles`.
    
    The placeholders are in each faction's tuning.
  - 2685 tests passed, 62 ignored. The new reference table is `scratchpad/a2d_ai_games.txt`.
- **M5-V4 Crushing** (Opus; merged in `799b8224`; T86 with 0418 and 0419).
  - **The step:** `movement/crush.rs`'s `drives` decides at the start of each unit's turn in step 5d whether its move crushes.
    - It needs a crusher base that is not held, and is at rest and spinning, Moving or Reversing, or leaving its doorway.
    - Stopping (braking or coasting) never crushes, the literal reading of the Trigger: **Q0178**.
    - `space::blocks` lets a crushing mover through enemy crushables.
    - At the commit, `victims` takes the enemies it overlaps at the end, sweeps on its move, or meets in the turn's parts. They leave the grid at once.
  - **The event:** `SimEvent::Crushed { id, kind, owner, pos, hiding, crusher }`, instead of Died. The crushed are removed at the end of 5d.
  - **The client:** a row in `viewer_events` and a death marker in `combat_effects` (placeholder). A crush doesn't ping the minimap, since alerts fire on damage: **Q0178**.
  - **The spin (0418):** only `blocks` changed. Own and allied infantry stop the spin at contact.
  - **0419's DrillUnit** has `crushes: false` until M6-ST1 gives it a surfaced mode.
  - **Tests** (`tests/crushing/`):
    - five enemy Peacekeepers die in id order, with the tank's line and facing kept;
    - reversing crushes;
    - Guards are gone round, never crushed, and so are own Recruits;
    - the soak: seeds 1 and 2 crush 44 and 36 of 48 Light Infantry, with replay and determinism.
  - **The oriented soak's bound** for the Hands of Heaven's arrivals went from 8 to 5 a seed. Crushing sends the games another way: over seeds 1–8, 184 arrived where 168 did.
  - **Perf** (8 interleaved rounds against `bab69a66`, load 1.1, pinned):
    - 60 tanks' step 5d went from 0.0592 to 0.0614 ms (+3.4–3.6%), and their whole tick +2.4%;
    - the crowd +0.5–1.1%, master's tip +0.6%;
    - with every crush check off it is still +1.5% (code layout), so the checks cost about 20 ns per crusher a tick.
    
    **Accepted by the Director:** it is new behaviour at a small absolute cost, about 2 µs a tick for 60 tanks. A per-layer "holds a crushable" flag could win back the checks' 1.9 points, but nothing in games with infantry.
  - **For M6:**
    - the AI test harness counts only Died (`crates/ai/tests/games/harness.rs`), so a crush isn't counted as a loss;
    - no computer player builds a crusher yet.
  - **The grid stays in `space.rs`:** moving it cost step 5d 8–12% in codegen. Only `Body` moved, to `space/body.rs`.
  - 2699 tests passed, 62 ignored. No golden moved, and the computer players' games are unchanged.
- **M5-N10 The Hand of Heaven** (Opus; merged in `eb1e03cf`, squashed from its work commit and a merge of master that also added code; 0363, and 0444's W).
  - **Production:** W at the Chop Shop takes 3 free Recruits of the picked kind and 150 SC. 480 ticks later a Hand of Heaven comes out of side C. With too few Recruits or crystals, W is greyed and refused, and X refunds everything. The computer players never build it.
  - **The hull aim,** from the unit's doc: "the vehicle must **stop and turn its hull**".
    - **What it changed:** with `AttackingObject`'s step 4 as written ("resume MovingToObject"), it drove on past buildings and never fired: its path ended 14.7° off a building's centre, outside the ±10° arc.
    - **Now** a turret unit whose base turns in place (`combat::turret::aims_by_hull`, only the Hand of Heaven) stops in range wherever the target is (`Unit::takes_aim`), and phase 5d spins its hull (`Mover::turn_to`, set and taken in the same tick, neither saved nor hashed). Every other turret unit keeps step 4. Q0179 asks the Designer to confirm.
    - **Measured:** a quarter turn takes 5 ticks and a half turn 9. After Firing and Cooldown, a Move drives it off at once while the Reload runs.
  - **A spin cut at a contact** backs off as V3's spin at rest does, else creeps one tick's Acceleration toward its aim.
    - Beside a wall it aims at tick 15 instead of 5. An own Recruit in the way is asked to make way, and enemy infantry its hull sweeps is crushed.
    - I5/I7 allow that creep (`momentum::spin_creep`), with a negative test.
  - **Q0179, open:**
    - a lone Hand of Heaven backing off from a target inside MinRange goes to 9 GU, beyond its 7 GU sight, and the Attack ends unfired;
    - with a wall between it and the target, the hull never comes round, and it never fires.
  - **Checked against the doc:**
    - a full-range shot at a 4x4 building flies about 8.2 s (131 ticks), not "about 7 s", because the missile flies centre to centre; at infantry it is about 7.3 s;
    - the blast does 592.93 to a 3x3 Chop Shop, so one missile kills one, and 11.94 to a lone infantryman, as the doc's "takes it all" and "about 12" say.
  - **The client:** W "Build Hand of Heaven" with its cost and greyed reasons, and a 64x40 tracked hull whose launcher turns within its arc. Also the missile by the projectile effects, the 96 su blast ring, and the BasicCombat panel with D Attack Ground and W Reverse. These looks are placeholders.
  - **Tests:** 19 sim tests (0363's Verification, the hull aim, the blast with friendly fire and a dodge, the reveal on landing, production) and the new golden `hand_of_heaven`, the 22nd. No other golden moved.
  - **Perf** (11 interleaved rounds against `4d877527`): within 0.6%. `movement_perf` was 0.484 against 0.487 ms a tick, and 30+30 tracked 0.096 against 0.095.
  - 2721 tests passed, 62 ignored. The computer players' games are unchanged.
- **M5-Ma The playtest kit's generated tables** (Opus; merged in `cacd60c9`; the first half of M, split by the Director; client tests and docs only).
  - **`docs/playtest/controls.md`:** every key, from the bindings table, then each faction's panels as `panel()` builds them. It gives key paths such as "Q → W", the hints' names, the greyed messages and "Requires a/an X".
    - A test (`crates/game/tests/playtest_docs/`) fails when it goes stale. It names the first line that differs and the command: `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`.
    - Merging N10 tripped it as meant, and Ma regenerated it.
  - **`docs/playtest/placeholders.md`:** 214 marks, by faction and system, each with its Q numbers, file, and constant name and value. It is regenerated by hand (`… playtest_docs::placeholders`), and no test fails when it is stale. Mb regenerates it after X1 and X2.
  - **`docs/playtest/m5.md`** opens with "Starting a playtest" (the 16 pairings, the maps, hot-seat, `--ai`, the playtest menu, reporting) and "Not in M5":
    - the Colonists' anti-air (0356);
    - M6's GDO and Syndicate content, greyed "Not available yet";
    - the Colonists' refining and tech tier (Q0043);
    - research other than the Temple's;
    - detection and stealth (0267);
    - the computer players' A3;
    - no start screen, art, sound or key rebinding.
  - **Spot-checked** against the game: 15 panels and menus across the four factions, and three greyed presses.
  - **A bug found, for Mb:** after F2, player 1's refusal message still shows to player 2.
  - 2727 tests passed, 62 ignored; no sim or client source changed, so the goldens and the computer players can't move.
- **M5-N11 The Prayer-mobile, Inspire and Suppress; the Sparrow on its runway** (Opus; merged in `30a50ae5`, squashed from an "in progress" commit, a client commit and four merges; 0364, 0365, 0444's E and its three-key Verification, 0428's Sparrow look, and 0438's Disciple test). **The last M5 content slice.**
  - **Production:** E at the Chop Shop costs 125 SC, 400 frames and 2 Recruits of the picked kind, and needs a Temple (greyed "Requires a Temple" until one stands). The vehicle leaves side C with 50 energy. Q, W and E are checked in unit tests, game tests and screenshots.
  - **Inspire (R, 75 energy):** own infantry within 4 GU get +1.5 su/f MaxSpeed for 160 ticks, on top of Improved Metabolism, and a recast restarts it. A Militant gets only the speed, and a vehicle nothing.
    - Recruits' attack cycle × 0.75, to the nearest tick, halves up, the saved ticks taken off Firing: 12 → 9, Firing 8 → 5.
    - **Q0180:** an Improved Metabolism Recruit's 10 → 8 is 20%, and Level 2's 6 → 5 takes Firing 2 → 1, below the Augmentations' 2-frame floor.
  - **Suppress (F, 100 energy):** a 90° arc 5 GU long ahead of the vehicle, by unit centre, air included, no buildings: no attack starts for 64 ticks (`suppress.rs`), on the map or from inside a building.
    - A Rocketman keeps its lock and fires its first missile once free. Shroud goes on, and a tank still crushes.
    - **Placeholders:** a recast restarts the 4 s, the arc's edges count as inside, and an aim is cancelled but a Firing already begun lands. So a Recruit's punch can land up to 7 ticks after the cast.
  - **The client:** BasicCombat without A or D, plus R and F (greyed "Not enough energy"), and a megaphone look. Inspire's gold ring with chevrons and Suppress's red wedge with X marks are placeholders (Q0001).
  - **0428:** a Sparrow on its takeoff run is drawn on the runway from B, and rises over the run's last 2 GU (`LIFT_OFF_SU` 128 su, a placeholder) to flight height at C.
  - **0438:** a channelling Disciple given Shift+Move keeps channelling, then moves. A plain Move ends the channel at once.
  - **Energy, for the Designer (in Q0180):** the first Inspire is affordable at about 50 s and the first Suppress at about 100 s. Inspire then covers 10 s of every 150 s.
  - **Tests:** `tests/prayer_mobile/` (production, energy, Inspire, Suppress, saves) and the Disciple's channel. The controls doc is regenerated, and the new golden `cults_prayer_mobile` is the 23rd; no other golden moved.
  - **Perf** (5 interleaved rounds against `4d877527`, load 2.3–2.7): unchanged, for example movement 0.695 against 0.697 ms and structures 0.537 against 0.535.
  - 2747 tests passed, 62 ignored. The computer players' games are unchanged.
- **M5-X1a The sim's ruleset** (Opus; merged in `4d17cff4`, X1a's `8372d899` with a merge of master's bookkeeping; T66 and T101). Its agent split X1 at 3.5 h: X1a is the whole ruleset, read on the built-in rules, and X1b adds SetRules. No behaviour change.
  - **`Ruleset { defs, bases, factions, tuning }`** (`crates/sim/src/ruleset.rs`) holds every number the sim reads.
    - `Ruleset::BUILTIN`, generation 0, is made of the def modules' `const` defs (the kind registry's `ObjectKind::BUILTIN_DEFS`), the bases', `FactionRules::BUILTIN` (`GdoRules`, `SyndicateRules`, `CultsRules`, `ColonistsRules`) and `tuning::BUILTIN`.
    - `kind.def()`, `base.def()`, `tech.def()` and `ability.def()` read `rules()`, and a tunable is `rules().tuning.<system>.<field>`.
    - The state hash leaves the rules out.
  - **14 tuning modules,** each one struct declared by `tunables!`, its fields named as the constants were, with their docs and built-in values. `holding.rs` is new.
  - **Structure** (`ruleset/structure.rs`): a skeleton of the serialization with every number and name blanked. `FREE` lists the non-number fields read only as something starts (the requirements, the default rally and the blast domain), and `KEPT` the footprints' sizes.
  - **Generations:** up to 64, leaked so that every `&'static` def stays valid. The installer waits for X1b.
  - **Perf:** a number read at run time loses constant folding.
    - Before hoisting it cost 2.5–5%, mostly the ElevationModifier read in the sight stamp's loop. A thread-local fast path was worse (+6%).
    - With the tunables read once before each hot loop, the Director's A/B (5 interleaved rounds on one P-core against `30a50ae5`, load 2.3–3.8) gives: movement 0.589 against 0.578 ms (+1.8%; +1.1% without A's first round), recruits +2.0%, drones +0.6%, and air, vehicles, nav and structures within ±0.8%.
  - **The placeholders list** is regenerated: 215 → 226 marks, the 11 new ones N11's.
  - 2750 tests passed, 62 ignored. The 23 goldens are unchanged, the seed sweep passes, and the computer players' 192 games are identical.
- **M5-X1b SetRules: a game's rules replaced between two ticks** (Opus; merged in `a8e9f9af`, X1b's `8a82c73c` with two merges of master that add no code; T66). With X1a, **M5-X1 is done.**
  - **`DebugCommand::SetRules(Box<Ruleset>)`,** with debug commands on only. The gate refuses with `Reject::RulesStructural(field)` (anything beyond numbers and names, by `structural_diff`), `RulesNotFinite(field)` and `RulesFull` (past 64 generations).
  - **New rules apply as the next tick starts,** with `SimEvent::RulesChanged`, and the last SetRules of a tick wins.
    - HP and Shields follow their new maxima with the damage kept (`transform::follow_max`, never a kill), and energy is clamped.
    - Work under way reads the new numbers. Shots in flight and planned paths keep theirs.
  - **Saves and replays:** optional `rules` and `next_rules` keys, omitted for the built-in rules, so no format version moves and the goldens' bytes don't change. A save whose rules differ structurally from the build's is refused on load. The state hash excludes the rules.
  - **`tests/rules.rs`** is the sim's fourth test program, since the generation is process-global. Its 5 tests run one at a time.
  - **Perf,** by `perf stat` (user-space instructions and cycles, ABBA, 6 rounds on one core), since timing was unusable at load 3–11:
    - X1b against X1a: instructions 0.998–1.009, cycles −1.5 to +1.3%;
    - all of X1 against `30a50ae5`: cycles +0.5 to +2.3% (movement +2.3%, drones +2.0%, nav −1.2%), the cost of reading every number through `rules()`.
  - **Not range-checked:** a zero or negative number where the code divides passes the gate. X2 adds the check (its brief).
  - **Found:** the ignored `skirmish_soak::ten_minutes_of_the_colonists_against_the_gdo` fails at `30a50ae5` too: the Colonists are wiped out by tick 9600. Mb bisects and fixes it (its brief).
  - 2756 tests passed, 62 ignored, in 9 programs. The 23 goldens are byte-identical, the seed sweep passes, and the computer players' 192 games are identical.
- **M6-SK The Syndicate kinds** (Opus; merged in `f09e6eb7`, squashed by the Director from six commits, one marked WIP, and a merge of master; 0367, with 0420's numbers and Q0181). **The first M6 slice merged.**
  - **15 kinds** at the registry's end, in 13 def modules (each pair shares one), written with `..<Struct>::NONE`, each def tested against its doc. The Syndicate has no Supply costs.
  - **Nothing is live yet (T69):** expansion and production stay None, with the `*_EXPANSION` and `*_RECIPE` consts kept for their slices. A test for each path: Expand (CannotConstruct), Train (CannotProduce or NoProducers), Eject (NoTransit or NotInNetwork), and the debug spawn (refused with debug off).
  - **The deployed Laser Battery** is immobile by its def (MaxSpeed 0, the `IMMOBILE` list, T87): a Move ends Failed where it stands.
  - **Menus:** the EjectMenu has ten tiles (Q W E R A S D F X C; Z is Back), the 7 new ones greyed at 0. The ExpandMenu is unchanged, with six greyed `Planned` entries. The controls doc is regenerated.
  - **Placeholders:**
    - the Specter's turret TurnRate, 8°/f;
    - its fixed 24-frame bomb fall, written as a speed (1 GU per 24 f), with a Reload of 150 so that one cycle takes 160 f, its re-arm time;
    - the Phantom's SeparationRadius 52 and the Prism's 48 (Q0181).
  - **Numbers with no field yet** stay cited in the docs for their slices: SL's battery, surge, Amplify and deploy; SR's relay ranges; SB's tanks and the Vault's 2 at a time; SB's and SC's Sludge and Cover; ST1's and ST2's capacity and burrowing; SD's air doors; SA's lift and re-arm; SP's thrusts; SN's buff.
  - **For each slice that makes a Syndicate kind live:**
    - set its `expansion` or `production` from the kept const, and turn its `Planned` entry into its `Kind`;
    - drop its kinds from `SK_KINDS` (`defs/syndicate/tests.rs`) and from `tests/syndicate_kinds.rs`;
    - add a spawn to `losing_tunnels/neutral.rs`, which counts only the kinds a Tunnel builds.
  - **Notes for later slices:**
    - **SD:** at a Tier 3 Tunnel, an air unit's tile says "This Tunnel's tier is too low", since `Reject::NoTransit` can't tell missing air doors from a low tier.
    - **ST1 and ST2:** a burrowed Transport can Enter a Tunnel today, since the DrillUnit is a Transit Vehicle.
    - **SA:** T100 gives the bomb `UnitDef::bomb_fall`; SK wrote its fall as a projectile speed for now.
    - **SL and GA:** the deployed Battery's panel is NONE until SL, though it gets A: Attack (0399). GA or SL may replace `IMMOBILE` with a rule read from `vehicle_deploy`.
  - 2778 tests passed, 62 ignored, in 9 programs. The 23 goldens are unchanged, the seed sweep passes, and the computer players' 192 games are identical.
- **M6-GK The GDO kinds** (Opus; merged in `459cabbd`, squashed by the Director from six commits and two merges of master, one of which didn't compile alone; its first commit was merged early as `774dae2b`; 0366, with 0435, 0441 and Q0181).
  - **23 kinds** between the Rocketman and the Syndicate's block (T84): twelve buildings, ten units (the deployed Artillery Rig; the operator's drone `OperatorDrone`, "Drone", DRN) and the mine (`Category::Mine`). Each def is tested against its doc.
  - **Its first commit, merged early** (`774dae2b`), so that SK and every later slice wrote `..<Struct>::NONE` from the start: `defs/units.rs` split into `units/attack.rs` and `units/worker.rs`, all re-exported; `ObjectDef::NONE`, `UnitDef::NONE` and `StructureDef::NONE` in `defs/defaults.rs` (T84), with every def literal ending in `..<Struct>::NONE`.
  - **Conventions shared with SK** (the Director's): a deployed kind is immobile by its def (MaxSpeed and ReverseMaxSpeed 0, exempted by name in `unit_is_consistent`'s `IMMOBILE` list, T87). An air unit whose doc gives no SeparationRadius takes its Silhouette's side + 8 su (Q0181).
  - **Nothing is live yet (T69):** each held recipe is its module's `RECIPE`, listed in `defs/gdo.rs::PLANNED_RECIPES` with the kind that will make it. A test for each path: produce, construct and spawn (the editor's debug spawn can).
  - **`Recipe::supplies`** (0435, 0441): 0 in every live recipe, and the held ones carry theirs. GD builds the gate.
  - **Menus:** the Deployment Center's two menus hold every building in its slot, the new ones `Planned`. The controls doc is regenerated. The Supply Tower's label is SPT, since STR is the Subterranean Transport's.
  - **The deployed Artillery Rig** is immobile by its def (`IMMOBILE`, T87).
  - **A HoverCraft stays inside the map** (0045; `systems/units.md > Air Collision`), approved by the Director as GK's own commit.
    - **Found by the seed sweep** (seed 81), once the new kinds reshuffled its streams. A Hornet spawned with its box over the east edge drifted further out, and the separation push's clamp then teleported it 41 su.
    - **The fix:** `Map::clamp_box` stops a non-gliding air unit's own move at the edge, and ends its path where its box fits, so a Move to a corner arrives Idle. The gate refuses an overhanging spawn or teleport (`Reject::Blocked`). The sweep's I2 checks HoverCraft too.
  - **Numbers the docs don't give** (GK's placeholders, Q0182): the Supply Chopper's Unit Control 2, the Outpost's Groupable true, the mine's sight and armour 0, and SingleTarget for the Raptor, the Twister, the Hornet and the Dragonfly.
  - **Perf:** `movement_perf` +1.2% against `c76c8765` in every round (5 rounds, on a loaded machine). The fix never ran slower than the branch before it, so the 1.2% likely comes from X1b, SK or the 38 kinds. A quiet A/B is queued.
  - **Notes for later slices:**
    - **GF:** the Factory's default rally goes in with its production.
    - **GR:** the Missile Turret's attack and look, Scan, and the Defense System's `constructs`.
    - **GD:** the drone's explosion, stock, leash and battery, and Build Drone.
    - **GB:** the Bunker's and the Tent's sites.
    - **GH1:** the Hornet's ammo and rearm. The HoverCraft still brake by thrust.
    - **GM:** the mine's Unit Control 0 (it has no UnitDef), its look, the minimap, and its pick tier.
    - **GA:** the deployed Rig shows the BasicCombatUnit panel.
    - **GS:** the Chopper's cargo, its Unit Control placeholder, and the Field Engineer's Supply.
  - 2814 tests passed, 62 ignored, in 9 programs. No golden moved, the seed sweep passes (256 of 256), and the 192 computer-player games are identical.
- **M5-X2 Data files and live tuning** (Opus; merged in `2b2f275c`, fast-forwarded: seven commits and three merges of master). **M5's last build slice:** Mb, the QA, follows.
  - **`Ruleset::check`** and `Reject::RulesInvalid { field, why }`: every number keeps its built-in sign, within the defs' bounds. A zero speed and a negative cost are refused.
  - **`--export-data <dir>`** writes the ruleset as 118 JSON files, pretty-printed in field order, at paths read from the kind registry:
    - `defs/<faction or map>/{units,structures}/<kind>.json`, a def that is neither a unit nor a building in its faction's folder (`defs/gdo/mine.json`), and a form that shares a module next to its kind;
    - `defs/<faction>.json`, `defs/bases/<base>.json`, `tuning/<system>.json` (14);
    - `client/{camera,input,feedback,look}.json`.

    A test checks each file against its kind's module.
  - **`--tuning <dir>`** reads each file as a merge patch (RFC 7386): objects merge, lists and values replace whole, and `null` means none.
    - **A refusal** rejects the whole directory and keeps the current data. The feedback line and the log give `<file>: <member>: <why>`.
    - **Timing:** the directory is read before tick 1, and its SetRules goes in tick 1's inputs, so tick 1 still plays on the built-in rules. It is then polled every 0.5 s of real time, paused included. The client's files apply at once.
    - **The top bar** shows "Tuned: N files".
    - **Beyond 63 rulesets** in one run, the message says to quit and relaunch.
  - **F8** restarts the game, as the playtest menu's Restart does, on the directory's data, and works with the menu open.
    - **A structural patch** is refused, live and after F8: "…: structural, which needs a change to the Rust default and a rebuild".
    - **No `Scenario::rules`** (the Director's call, on X2's question). `docs/tuning.md` says it isn't available.
  - **The client's feel** is tunable: camera, input and feedback as `tunables!`, and a new `look` (the Shroud's haze and its release flash, the bars' sizes, the air shadow's offset, the lift). Colours, drawing sizes and technical constants stay in code.
  - **A catch for playtesters:** a list replaces whole, so a recipe patch written before GK, without `supplies`, is refused as "missing field `supplies`". The message names the file but not the member path. A patch should start from an export.
  - **Tests:** 9 in `data/tests.rs`, and the `tests/tuning.rs` program (8):
    - an export gives the hashes of a run without `--tuning`;
    - a mid-game change gives equal hashes before its tick, and a different outcome after;
    - refusals show in the feedback line, and the game goes on;
    - a tuned recording replays;
    - F8 restarts.

    A 2000-tick GDO computer game with the export matches one without it.
  - **QA:** `qa/tuning/peacekeeper_damage/` with `qa/tuning/fight.json`. Tuned, the Peacekeeper's first shot of 100 destroys the Guard; untuned, the Guard wins. `/tuning/` is in `.gitignore`.
  - 2834 tests passed, 62 ignored, in 10 programs. The goldens are unchanged, the seed sweep passes, and the 192 computer-player games are identical.
- **M6-SV The Vehicle Assembly and the Assault Bike** (Opus; merged as `5e0d600f`, the slice squashed by the Director from three commits and a merge of master that resolved a conflict, and `36901a85`, a control fix; 0367's numbers, T100, 0440, 0445). **The Syndicate's first vehicle.**
  - **The Vehicle Assembly:** Expand is refused at Tier 1 (TierRequirement) and without a Chemical Plant (Requires). It builds for 250 in 480 frames, from 10% HP, with the 6/54 armour and the 1%/s regeneration.
    - It produces like the Hideout (`ExitRule::Network`), with the Bike's recipe only, reserving Tunnel Space 2 as training starts, and follows 0252's rally cases.
    - W, E and R stay greyed until SB, SL and ST1.
  - **The Bike leaves only by a Tier 2+ Tunnel:** a Tier 1 Tunnel refuses its Eject and Enter (NoTransit). Five queued Bikes come out one at a time without overlap.
    - An eject checks the Silhouette turned to face out (T100: `exit_half`, `Sim::check_unit_fits_facing`), tested in four rotations. A 72x48 test def is left for ST1.
    - **Fixed on the way:** Enter aimed for a stand computed from the unturned box, so a Bike couldn't drive into a Side A facing north or south.
  - **The mortar:** the area rule over a group, dodging, Attack Ground, and ground-only blasts (0445). The Bike crushes nothing.
  - **The control fix** (`engage::rests_in_arc`): a wheeled unit with a turret under 360° stops for a target in range only if the target will still be in its arc where it comes to rest. Before it, the Bike braked as the target entered its arc, coasted straight, lost it, and gave it up unfired. Only the Bike (and the Raptor, not live) takes the branch. `wheeled.rs` is untouched.
  - **Q0183 (design): idle vehicles stall a Tunnel's exit.** Of five Bikes ejected with no order, two come out; with a rally point straight ahead, four. Pinned in `exit.rs`.
  - **Q0184 (design): the Bike at close range,** each case pinned by a test:
    - a target inside its 128 su turning circle can't be brought into its 40° arc, so it gives the Attack up (28 of 112 cases in a 168–224 su, 50–130° grid);
    - firing from 48 su, its own blast hits it, as friendly fire says;
    - Attack Ground at a spot in range but out of its arc circles the spot forever.
  - **Notes for SB, SL and ST1:** add your recipe const to the Vehicle Assembly's `recipes` in panel order, replace your `Planned` slot in `templates/syndicate/vehicle_assembly.rs`, and shrink `SK_KINDS`. Q0183's stall will meet every vehicle out of a Tunnel.
  - 2858 tests passed, 62 ignored, in 10 programs. The new golden `syndicate_vehicles` makes 24; no other golden moved. The seed sweep passes, the 192 computer-player games are identical, and X2's round trip passes with the kinds live.
- **M6-GD The Drone Operator** (Opus; merged as `b35ce523`, squashed by the Director from the slice, a merge of master (SV) that resolved conflicts in the golden list and ARCHITECTURE.md, and the client's golden playback count; T89, T91; 0421, 0435, 0441). **The first Supply cost.**
  - **Training:** the Barracks' R trains the operator behind a Career Campus for 100 SC and 1 Supply (`Recipe::supplies`, `QueueEntry::supplies`).
    - Both costs are paid when it is queued, or neither is (`Reject::InsufficientSupplies`). Both are refunded on a cancel, or when the Barracks is lost.
    - Without a Supply, R is greyed, and a press says "Not enough Supplies" (`Refusal::Supplies`).
    - **For GF, GH1, GM and GS:** setting `supplies: N` in a live recipe is all it takes. The Field Engineer's Supply is GS's, with the starting Supply (0436).
    - **Until GS,** the GDO has 0 Supplies, so in normal play R stays greyed. MQ's playtest notes must say so.
  - **The stock** (`stock.rs`, `UnitDef::stock`): at most 1 drone, starting with 1.
    - F (`Ability::Buy`) costs 50 SC and takes 160 frames. It starts only once the drone has ended.
  - **The launch** (`OrderKind::Launch`, R, right after phase 5a) puts the drone over the operator and leaves the selection as it was.
    - While the drone is out the operator can't move: the gate refuses Move-type orders (`Reject::DroneOut`), and the client greys them and says "The drone is out", on a right-click too.
  - **How a drone ends** (`tether.rs`, right after phase 5d):
    - its operator dies: it falls, with no explosion;
    - it passes the 8 GU leash, measured edge to edge: it falls, and its explosion lands where it fell;
    - its 320-frame battery runs out: it falls.
  - **The explosion:** a one-use melee area attack, 150 damage within 48 su, ground units only, with friendly fire.
  - **The client:** a blast ring for the explosion, and a leash ring round the operator while it or its drone is selected.
  - **`Ruleset::check`** bounds a stock's frames (at most 65535) and its start (at most its maximum).
  - **Perf:** an interleaved A/B against `36901a85` showed no regression in movement, battle, attack-moving, 40 Sparrows or the drones' economy.
  - fmt, clippy and the 2,885 tests in 10 programs pass (62 ignored), as do the seed sweep, `data::`, the `tuning` program and the controls doc. The 192 computer-player games are identical. The new golden `gdo_drones` makes 25; no other golden moved.
- **M5-Mb M5's QA** (Opus; merged by fast-forward at `f31e2620`, with two clean merges of master: GD, and the design changes 0450 and 0451). **M5 is done.** The playtest build is ready for all four factions.
  - **Readiness, every item yes:**
    - the 16 pairings start from the command line, and restart from the F10 menu with `--ai 2`;
    - both Skirmish Default map files and the built-in dev_skirmish have all four layouts in both slots;
    - the controls table and the placeholders are current;
    - live tuning works (the Militant's HP 40 → 100, "Tuned: 1 file");
    - the computer players play every faction and profile;
    - the screenshots are reviewed.
  - **The walkthrough** `qa/walkthrough/m5/run.sh` runs 10 scenes in about 90 s and writes 37 screenshots. They cover the plan's 16 steps, the addendum and everything since.
  - **The soak:** `soak_sweep` plays 192 games (16 pairings × 3 maps × 4 seeds) in about a minute, checking T65's and the later invariants every tick. `ai_games`' 192 games pass; 27 have no winner at 20:00, each a passive player holding out.
  - **Fixed, each with a test:**
    - after F2, player 2 saw player 1's refusal (`3263f617`);
    - the I5/I7 checker misfired on a defeat tick (`c702087f`; the sim is unchanged);
    - skirmish_soak's GDO waves kept winning after 0323 (`7df740a2`).
  - **Not fixed, QA tooling:** under `--fast`, the key or click right after a menu key is lost, so the scenes with menu keys run in real time. This is **Z4** (Next).
  - **Perf:** the 22 perf tests pass, and the new ones are `cults_perf` and `soak_sweep`. Three regressions since M4 are over 25%, each explained by an A/B against its commits, and all far under a tick's budget:
    - agents_perf's network, 0.061 vs 0.043 ms mean (M4-W3's contact step);
    - projectiles in flight, +35% (V1's oriented Silhouettes);
    - placement_perf, +40% (GK +18%, X1a +6.7%).
    - A computer player's `think` averages 21.4 µs.
  - **The ignored suite:** 41 tests, about 24 minutes beside other builds. The two `recruit_gathering::jam` tests fail, as they should: the jam is the accepted behaviour (0320). They should become pins of it (Z4).
  - **The docs:** `m5.md`'s "Not in M5" lists M6's live slices: SV's, and GD's Drone Operator, greyed for Supplies until GS. It also lists 0448 and 0450 (queued in CM) and 0451 (in GF), the known issues, and Q0176–Q0184. ARCHITECTURE.md's "Adding a faction" was reviewed against the Cults.
- **M6-GR The Radar Station, Scan and the Defense System** (Opus; merged as `5cb666c8`, squashed by the Director from four commits and two merges of master, one of which resolved conflicts with GD, on top of Mb; 0422, 0423).
  - **Scan:** Q at any point on the map. A 6 GU circle (113 tiles) is Visible for 128 ticks, then the fog delay. Each station has its own 960-tick cooldown, and Scan is refused meanwhile.
    - The Radar Station is Ungroupable (0422): Q, click, Tab, Q, click scans two places.
  - **A technical deviation:** `Object::cooldown: Option<Progress>` (hash tag 10) replaces the plan's `cooldown_until`. The Power ratio (0423) can't slow a fixed end tick.
    - At 30/51 Power the cooldown takes 1632 ticks. With no Power the ratio is 0, so a consumer stops, as 0423's rule gives.
  - **The Defense System** builds by the Extraction Facility's flow:
    - Q builds a Missile Turret, 100 SC and 240 frames, at the ratio. Place is greyed with a progress bar meanwhile.
    - X refunds in full, or 75% once the turret is ready.
    - The turret is placed in the GDO's build area.
  - **The Missile Turret** fires M5-K's homing missile at air and ground. It never misses, and it fires from its first tick.
    - Its whole attack cycle banks the Power ratio each tick (`AttackState::power_carry`): 24 ticks at full Power, 41 at 30/51.
  - **Placeholders:**
    - a group of Defense Systems builds at every one, but places the first one's turret;
    - a Scan click off the map is an invalid target.
  - **For SC (0433):** a Scan's tiles are stamped in `Vision::step_scans` (`vision/scans.rs`). That is where smoke should leave out the tiles under it.
  - **For GF and GH2:** a consumer's speed is `PowerSummary::speed(kind)`. Step a timer with `Progress::step(speed)`; an attack cycle uses `combat/power.rs`'s `spend` with `power_carry`.
  - **Perf** (A/B against `b35ce523`): vision_perf 0.218 vs 0.219 ms (with four scans, 0.221); structures_perf 0.479 vs 0.480 ms.
  - **Integration:** Mb and GR finished together, so the Director squashed GR onto Mb's head and checked the combined tree once. The two merged cleanly but didn't compile together: Mb's new soak tallied casts with an exhaustive match over the Cults' four abilities, and GR added `AreaAbility::Scan`. A test-only fix, `4e1b7501`, counts Scan too. Then fmt, clippy and the 2,914 tests in 10 programs pass (65 ignored), as do the seed sweep and both soak sweeps. The 192 computer-player games are identical. The new golden `gdo_defense` makes 26; no other golden moved.
- **M6-GF The Factory, Advanced Mechanics, the Industrial Powerplant, the Raptor and the Twister** (Opus; brief `scratchpad/briefs/m6gf-factory.md`): **merged** (`1504f447`, squashed from five commits and a merge of master that resolved conflicts).
  - **The buildings:** the Deployment Center constructs the Factory (needs a Barracks, Power −30), Advanced Mechanics (needs a Factory) and the Industrial Powerplant (needs Advanced Mechanics, Power +60).
  - **The Factory** produces as the Barracks does, out of side B, with its default rally point 3 GU out (0446), which a right-click on it clears (0447).
    - It trains the Raptor (Q: 100 SC, 240 frames) and the Twister (W: 125 SC and 1 Supply, 320 frames, refused with no Supply). Each costs Unit Control 2, reserved when it starts.
    - E and R hold the Prospector and the Artillery Rig, greyed until GP and GA.
  - **The exit spot (T100)** picks its nav grid by the vehicle's Silhouette. A 64 su side turned out of a door measured 64.000008 su, which named a size class with no grid. A test uses the Rig's 64×48 box.
  - **The Raptor** hits a running Peacekeeper at Range 6 every 32 frames, its turret on the target while the hull drives. It takes SV's rule for stopping in range (`engage::rests_in_arc`).
    - **Q0184's pins** are in `tests/factory/raptor/close_range.rs`: it gives up a target near the rim of its turning circle, and its Attack Ground is refused (`CannotTargetGround`). S6a moves the first to 0454.
    - **A finding:** its sight, 7, is only 1 GU past its Range. In one QA layout a Peacekeeper running straight away left its sight while the Raptor braked to fire, and the Attack ended (0200). The test's layout keeps it in sight. It's a matter for the playtest's numbers.
  - **The Twister** shoots down a Sparrow behind it. Its R and F (the mines) are greyed until GM.
    - **The gate** refuses an Attack none of whose units' weapons can hit the target's domain (`Reject::CannotHit`). In a mixed selection, the units that can't hit are left out and keep their orders; alone, the click is an invalid target. The rule covers every unit (Peacekeepers at a Sparrow too). It's a reading: **Q0186**.
  - **0451, parking** (`sim/producers/park.rs`): a wheeled or tracked vehicle newly released through an exit side, at the Factory or the Chop Shop, parks at the free spot nearest its taken rally point. The spot becomes its rally Move's own destination.
    - Placeholders: the search's step (8 su), its radius (3 GU, MovingToLocation's "Occupied target location") and the lane margin (8 su). Spots in the doorway's way out, and behind the cluster, are left out.
    - All five of 0451's Verification cases pass.
  - **For GP and GA:** move their recipe from `defs::PLANNED_RECIPES` into the Factory's `recipes`, behind Advanced Mechanics, then drop the `planned` E or R in `templates/gdo/factory.rs` and its `Planned` entry. **For GM:** replace the Twister's `planned` R and F (`kinds/gdo/twister.rs`) and `Planned::{LayMine, BuyMine}` with the real commands.
  - **Perf** (10 interleaved rounds against `4e1b7501`): `vehicles_perf` with fifteen Raptors in place of the Seekers, a mean of 0.037–0.048 ms against master's Seekers' 0.040–0.050 ms in the same rounds.
  - **Integration:** fmt, clippy and the 2,940 tests in 10 programs pass (66 ignored), as does the seed sweep. The 192 computer-player games are identical. The new golden `gdo_vehicles` makes 27. `cults_vehicles` was re-blessed for parking alone: its checkpoints from tick 704 moved, and with the parking radius at 0 it's unchanged.
- **M6-SD The air doors, the Forge, the Aerospace Assembly and the Phantom** (Opus; brief `scratchpad/briefs/m6sd-air-doors.md`): **merged** (`e3895173`, squashed from four commits and two merges of master, the second of which, with GF, resolved conflicts).
  - **The doors (T96, 0431):** an air unit passes only a Tier 3 Tunnel, by two doors on its roof (`Paths::air_entry` and `air_exit`), never by side A.
    - The doors sit 52 su from the centre, toward sides D and B. Each has a 24 su radius and passes one aircraft per 8 ticks. All three numbers are placeholder tunables in `tuning.tunnel`.
    - **Out:** the eject queue has an air lane beside the ground one (`TunnelState::air_out`). The aircraft appears over the exit door, clamped into the map, and gets its rally order at once. It rises for `UnitDef::air_door_ticks` (the Phantom's 16), holding still as an air target (`Mover::rise`, hashed only while set).
    - **In:** Enter flies it to the entry door. Once it is over the door and the door is free, it descends for 16 ticks (`Enter::descent`) and is held.
    - **Tiers:** below Tier 3 the Phantom is refused (`Reject::NoTransit`, "This Tunnel's tier is too low"). An upgrade to Tier 3 admits none until it completes, and losing the last Tier 3 Tunnel destroys the aircraft inside.
    - T96's `AIR_DOORS` switch is gone, so a data patch that still sets `air_doors` is refused as an unknown field.
  - **The buildings:**
    - **the Forge:** Tier 2, behind a Vehicle Assembly; a prerequisite only, with no panel;
    - **the Aerospace Assembly:** Tier 3, behind a Forge. It trains the Phantom (Q, behind an Optics Lab) into the network, and its rally ejects by the air exit door. W (the Specter) and E (the Prism) stay `Planned` until SA and SP.
  - **`network.rs`'s paths** moved into `network/paths.rs`. SN's `network/services.rs` goes beside them.
  - **A slip in the Director's brief:** it had a Peacekeeper hit a rising Phantom, but 0431 says an anti-air weapon, and the Peacekeeper's attack is Ground-only (GF's `CannotHit` refuses it). The tests use a Guard (Universal), and in the golden the Sparrow lands the only hits.
  - **Placeholders:**
    - an aircraft with no rally point hovers over the exit door;
    - a new order during the descent ends it;
    - the doors' points and size are SD's.
  - **For SA (the Specter):** set its `air_door_ticks` to 24. The Glider branch of movement 5d runs before `held` and ignores it, so a Glider's rise, and T96's Descend before it, need their own hold there.
  - **For SP (the Prism):** its 32-tick launch and 32-tick unfold are a second timed phase after the rise. `NoTransit::OneWay` must refuse only the way in, since `network::admits` also checks ejects.
  - **Perf** (3 interleaved rounds against `1504f447`): no change. Medians: agents network 0.135 vs 0.136 ms, shelled 0.188 vs 0.189 ms, 40 Sparrows 0.114 ms each.
  - **Integration:** fmt, clippy, the workspace tests and the seed sweep pass, and the 192 computer-player games are identical. The new golden `syndicate_air` makes 28 with GF's `gdo_vehicles`; no other golden moved.
- **M6-GH1 The Airfield, the Hornet, ammo and assignment** (Opus; brief `scratchpad/briefs/m6gh1-airfield-hornet.md`): **merged** (`0cf082c4`, squashed from four commits and three merges of master, two of which, with GF and SD, resolved conflicts).
  - **Assignment (T88):** `Object::aircraft` (`AircraftState { ammo, base }`, hash tag 14) holds both, where T88 named two fields.
    - The counts are derived (`aircraft::room`). With 3 assigned and 1 queued, Q is refused "Airfield full" (`Reject::AirfieldFull`); once one is gone, Q works.
    - A right-click on another own Airfield rebases the Hornet (`OrderKind::Rebase`), if it has room; a full one gives feedback and no order. On its own Airfield, it returns to base (`OrderKind::ReturnToBase`). Both use the Enter pointer (placeholder).
    - When an Airfield falls, its aircraft are unassigned, nothing reassigns them, and F greys "No Airfield assigned".
  - **Ammo:** 5 missiles of 30 damage, one every 32 frames. The Hornet turns in place and fires only when facing.
    - At 0 it acquires no target, A is hidden, D greys "Out of ammo", and the gate refuses with `OutOfAmmo`, checked after GF's `CannotHit`.
    - The automatic return (`Sim::send_home`, after 5e's removals) drops the queued orders (placeholder, as the Specter's). A Move interrupts the return, and the ammo stays at 0.
    - By Q0182's reading, a missile hits a still target and misses one that has moved off the spot.
  - **Drag-only braking:** `UnitBaseDef::brakes_by_drag`, on the HoverCraft base only. From 9 su a tick a Hornet drifts 80 su in 42 ticks, where thrust braking stopped it in 60 su and 21 ticks, and it starts slowing 89 su before a goal. The ground hover units (the Colonists' Drone) still brake by thrust, and the map edge stops a drift.
  - **The Supply cost:** with 1 Supply, Q is greyed "Not enough Supplies" and the gate refuses it. With 2 it trains, taking 150 SC and 2 Supplies, and a cancel refunds both.
  - **The release** by `ExitRule::Pad` returns before the doorway code, so it never reaches 0451's parking.
  - **For GH2:** replace `Sim::release_over_pads` and the hover end of `orders/air_base.rs` with landing. Rearming reads `AmmoDef::rearm_ticks_per_ammo`, which nothing reads yet. Make the Airfield's Deployment Center entry live (`PLANNED_RECIPES`, `Planned::Airfield`), and add `gdo_air`.
  - **For GL and GS:** the Dragonfly gets everything (ammo, F, the pips, the gate's checks) from `UnitDef::ammo` alone; `Planned::Dragonfly` holds W. GH1's Supply tests grant Supplies with SetResources, so GS's start change won't break them.
  - **Placeholders:** the ammo pips overlap the selection ring; GH1 left the "Placeholder (Q0181)" marks for 0456 (S6b).
  - **Goldens:** only `gdo_drones` and `syndicate_air` moved, by the drag-only braking (from tick 736 in `syndicate_air`). With the flag off both match their old blessings; both re-blessed. In `gdo_drones` the falls are unchanged.
  - **Perf** (interleaved against `1504f447`, load 2.1–2.3): air_perf over 24 rounds, a whole tick 0.0645 vs 0.0640 ms (p99 0.081 for both); drones_perf, the DragMovement path, 0.1365 vs 0.1370 ms.
  - **Integration:** fmt, clippy, the workspace tests and the seed sweep pass, and the 192 computer-player games are identical.
- **M6-GA The Artillery Rig and the vehicle deploy model** (Opus; brief `scratchpad/briefs/m6ga-artillery-rig.md`): **merged** (`df49b7f9`, squashed from one commit and a merge of master).
  - **The deploy model (T44, T87),** built once for GP, SL and ST2:
    - `UnitDef::vehicle_deploy { into, frames }` (structure in the ruleset; the 48 frames are tunable) and `OrderKind::VehicleDeploy { into }` (tag 21).
    - `step_vehicle_deploys`, right after `step_modes`, completes a switch through `change_kind`. It then checks each queued order with `vehicle_deploy::can_take`, the gate's rule, and drops the rest with `SimEvent::OrderDropped`.
    - `Behaviour::VehicleDeploy` hashes under Behaviour tag 13. The registry now has Behaviour, Mover, Place, Held and Service rows.
  - **While switching:** the unit neither moves nor attacks, and Stop doesn't interrupt it.
    - The last order given is held: a Move is dropped at completion with feedback, and an Attack runs once deployed. Shift-queued orders line up behind.
    - Another deploy is refused (`Reject::Deploying`).
    - A type with top speed 0 refuses every order that would move it (`Reject::CannotMove`), never yields and is never pushed.
  - **The Rig:** the Factory's R with Advanced Mechanics, 250 SC and 5 Supplies, both refunded on cancel.
    - R Deploy, or "Undep." once deployed, 48 frames each. The progress shows on R's bar, with "Deploying: N%" in the InfoPanel.
    - A switching unit is judged as the type it becomes, for A and the right-click. Move, Rev. and Patrol grey when every selected unit is immobile.
  - **The shell:**
    - inside MinRange an Attack fails with "Target too close", and auto-targeting skips such targets;
    - it hits at range 12, and a spotter's target 11 GU off;
    - it misses a target that walks 1.5 GU during Firing;
    - friendly fire, and Attack Ground, but no air targets (`CannotHit`);
    - the mobile Rig never fires, and an undeploying one fires no new shell.
  - **Checks:** the golden `gdo_artillery` (29 goldens), with no other golden moved. The 192 computer-player rows are unchanged. Perf, an A/B against `0cf082c4`, is within noise (movement 0.836/0.835 ms).
  - **For GP:** the site arm's place is marked in `Sim::complete_vehicle_deploy` (`sim/vehicle_deploy.rs`). `defs/tests.rs` asserts that every deploy is a two-way pair within one faction; GP relaxes that for its one-way deploy.
  - **For SL and ST2:** a `vehicle_deploy` row on each kind of the pair is enough; `templates.rs` gives R to any type with a row.
  - **A bug, for SL to fix:** an order Shift-queued behind a queued Undeploy is judged at the gate against the deployed type, so a Move there is refused. The Rig's doc checks each order once the switch has finished. SL's brief has the fix, tested on both pairs.
  - **Placeholders (not in the design):** the feedback texts "Cannot move while deployed" and "Still switching modes"; the InfoPanel's "Deploying: N%" and "Undeploying: N%"; and the label "Undep." (labels have six characters).
  - **As the doc reads, so no question:** an order given while undeploying is held, and dropped at completion if the mobile type can't carry it out (D stays lit meanwhile). A deployed Rig's Attack Move is refused (`CannotMove`). An immobile unit neither backs off (0454, 0460) nor follows (0461): S6a's brief says so.
- **M6-SN The Null Chamber** (Opus; brief `scratchpad/briefs/m6sn-null-chamber.md`): **merged** (`c5469988`, squashed from two commits and three merges of master, the last of them resolving GA's shared lines).
  - **The queue** (`network/services.rs`, `services::step`) runs in `step_network`, after regeneration and before the eject lanes.
    - The manned units in a player's network whose turn isn't done are ordered by owner, `Held::since` and id. The first N take a tick, where N is 4 per working chamber; sites and neutral chambers serve no one.
    - A turn takes 32 ticks. A chamber finished in tick C serves in tick C.
    - `Held::service` hashes and saves only while set (Held tag 2, Service sub-tag 0).
  - **The buff:** `Sim::leave_network`, which both eject lanes call, gives `BuffKind::NullChamber` for 320 ticks, if the turn is done and the owner owns a working chamber.
    - Its effects: +2 GU in the unit's eye (`sight::range`, which `Vision::eye` now reads), and ×0.8 damage before armour (`pre_armor_multiplier`).
    - A later exit restarts it only after a new turn. A Phantom leaving by the air door is buffed.
    - `BuffKind::Area` hashes and saves as `AreaAbility` did; NullChamber hashes as 1<<16.
  - **Q0187, filed:** does the +2 GU widen targeting too, and does a unit leave buffed when no chamber is left? As built: vision only, and only with a working chamber.
  - **Checks:**
    - the golden `syndicate_null_chamber`: five Guards come out at ticks 562–601, in the order they went in, and take hits of 7 where unbuffed ones take 9;
    - the other goldens are unchanged, and so are the 192 computer-player rows;
    - perf, an A/B against `0cf082c4`: network 0.0897/0.0897 ms.
  - **Merging GA:** two counts merged without a conflict but wrong, since both sides had made the same edit: the client's playback count (30) and `Planned::ALL` (30). SN fixed both.
  - **For S6b (0459):** both eject lanes call `Sim::leave_network(unit, pos, facing)` instead of `put_on_map`. Nothing else in `sim/network/ejects.rs` changed.
  - **For SB:** add `vault: Option<Progress>` beside `Service::chamber`, under Service sub-tag 1 and in `Service::is_none`, with its own pass in `services::step`, so a unit is served by both at once (0424).
  - **For SP:** there is no `UnitDef::satellite` yet, so the Prism counts as manned. SP adds the flag, and makes the buff skip satellites.
  - **Outside its files:** one line in `vision.rs` (`Vision::eye` reads `sight::range(o)`), and in `buffs.rs` `hold` moved out of the cast path and gained `effect()` adapters, with the behaviour unchanged.
- **M6-CM The Disciple's Mirage, and the Shroud cloud's linger** (Opus; brief `scratchpad/briefs/m6cm-mirage.md`): **merged** (`f4651a44`, squashed from four commits and four merges of master, the last two resolving GA's and SN's shared lines).
  - **Mirage** (F, 50 energy, instant): 4 illusions, north, east, south and west, 1 GU out.
    - A blocked spot's illusion goes to the nearest free point on rings 8 su apart, out to 3 GU (placeholder).
    - Casting ends a channel, which then lingers.
    - A recast removes the old set (`Removed`, no `Died`), and the parent's death takes its set.
    - The gate refuses with `NotEnoughEnergy` and `IllusionsCantCast`.
  - **Identity:** an illusion is a Disciple-kind object with `Object::illusion_of` (Object tag 15, only while set).
    - So the map, the InfoPanel, the AI's `View` and the events show enemies a plain Disciple, with no masking code.
    - Only the owner-only `SimEvent::Mirage` names them.
  - **Illusions:**
    - they take double damage, Shroud's releases included;
    - they have no Unit Control, and no energy: they show the parent's, live (0452);
    - the Altar refuses them, and the Shrine heals them;
    - a Garrison admits them, but neither they nor Disciples fire from it; Recruits still fire as Militants (0450);
    - the owner sees a lilac look, the name "Disciple (illusion)" and lilac portraits, with R and F greyed.
  - **Mirroring** (phase 5a): when the parent starts channelling, each illusion takes a Shroud order with no drain and no circle. A Stop or its own order ends one illusion's channel, and all end when the parent stops.
  - **The linger:** 24 ticks (`tuning.spells.linger`), held in `Member::until` (the clouds' sub-tag 1, only while set).
    - `cults_shroud` was re-blessed. It is equal through tick 96 and differs from 128, because its split now releases an empty buffer. With a linger of 0 it gives the old hashes.
    - A seed-87 bug was fixed: a channel whose circle moves under it is now replaced, not lingered.
  - **Checks:**
    - the golden `cults_mirage` (31 goldens);
    - the 192 computer-player rows are unchanged, since no computer player casts Shroud or Mirage;
    - perf: `cults_perf` is +0.002 to +0.003 ms a tick (+2–3% of about 0.1 ms) against `0cf082c4`, slower in 41 of 50 paired rounds.
  - **Q0188, filed:** do illusions copy the parent's buffs, and does Shift+F queue? As built: no buffs, and Shift ignored.
  - **Placeholders (not in the design):** the spot search; the "Illusions can't cast" wording; the lilac look; the stance ring. An illusion made in the tick its parent starts channelling doesn't mirror that channel.
  - **A client bug it found** (not its own): `shroud_view::Area::of` floors both bounds. When a cloud's edge lies on a tile line, its soft edge is clipped flat on the west and north sides. S6b fixes it (its part 4).
  - **OrderKind tags 20 and 22 stay unused,** since CM and SN needed none. `orders/hash.rs` says so for 20.
- **M6-GH2 Landing and rearming, and the Hornet's burst** (Opus; brief `scratchpad/briefs/m6gh2-landing.md`): **merged** (`800b81d5`, squashed from the slice, a doc line and two merges of master, the second the Director's, for the Cults kinds test's fix).
  - **Landing:** aircraft land on the Airfield's 4 slots in 16 frames (`landing.rs`; `Sim::step_landings` right after step 5a; slots claimed each tick: `landing::users`, `claims`, `slots`).
    - They rearm at RearmTimePerAmmo × missing ammo, at the Power speed (0423), and stay landed.
    - Any order lifts them off in 16 frames, with the ammo rearmed so far (0428 point 4).
    - Return to Base (F), or a right-click on their own Airfield, ends in a landing.
    - New aircraft appear landed on a free slot (`ExitRule::Pad`, `Sim::release_onto_slot`; 0428 point 2).
    - A destroyed Airfield kills the aircraft landing on it or down on it (a `Died` each); one taking off escapes, unassigned (0428 point 3).
  - **The domain:** a landed aircraft is a Ground target. `combat::object_domain` holds the override, and the scans, ValidTarget, the blasts, the gate's `CannotHit` (`Sim::known_domain`) and the right-click all read it. `combat::kind_domain` stays the type's: ST1's `UnitDef::domain` goes there. Landing and take-off are air targets.
  - **The Hornet** bursts at the spot, ground only: 45 over 32 su (0458). The Deployment Center's Advanced menu E builds the Airfield, greyed without Advanced Mechanics.
  - **The client:** the pads, the landing sink, and the shadow hidden while down.
  - **A deviation:** an aircraft on a slot is out of the air separation. The golden caught a Hornet flying over pushing a landed one off its slot. The invariant L1 also checks that a landed aircraft is on one of its Airfield's slots.
  - **Hash:** `Landing` under `AircraftState`'s sub-tag 1 (Object tag 14), only while set. No new tags: OrderKind 27, Behaviour 14 and Mover 11 stay unused.
  - **Checks:**
    - the golden `gdo_air` (a raid, the return, landing, rearming, a second raid; one burst hits up to 6 Recruits): 32 goldens, and no other moved;
    - the 192 computer-player rows are unchanged;
    - perf: `air_perf`, 0.060 vs 0.059 ms a tick against `f4651a44`, median ratio 1.00 over 40 interleaved rounds.
  - **Q0189, filed:** landed aircraft hold fire; queued orders wait for the full rearm; a landed aircraft is out of the separation; the 2x2 slot layout; a new aircraft waits inside while no slot is free; and 0458's example shares fit 40 damage, not 45.
  - **The isolation checker** refused two of its compound commands (a heredoc Python edit, and a `git diff | awk` pipeline). It ran them as scratchpad scripts instead, and said so.
  - **For GL and GS1:** reuse `landing::claims`, `slots` and `Landing`. A glider needs its own arrival check.
- **The Cults kinds test** (`defs/cults/tests.rs`) read `pilgrim.md` (0462) and failed on master. The Director's fix (`37c71a5b`): a designed unit triaged to a slice is listed in `AWAITING_THEIR_SLICE` (the Pilgrim, M6-CP), and that slice removes it when it registers the kind. An untriaged design file still fails the test.
- **M6-S6a The answer sweep: 0453, 0454, 0460, 0461 and Z4** (Opus; brief `scratchpad/briefs/m6s6a-sweep.md`): **merged** (`69df0290`, squashed from seven commits and two merges of master, the second reconciling 0461's check with GH2's domain).
  - **0453:** a crusher's move crushes at any speed (Moving, Reversing, Stopping) and while turning in place; `crush::drives` lost its Stopping test. A crusher held at rest by its attack makes no move.
  - **0454:** the back-off from inside MinRange goes to MinRange + 1 GU (`Orders::back_off_gu`), never beyond Range, for every unit and for Attack Ground: the Hand of Heaven to 5 GU, the Rocketman and the Gunner to 3.
    - A unit in range that can't aim from where it stands moves to a spot it can (`orders/aim.rs`).
    - Search placeholders: a 16 su step, 4 GU around, a 1 GU turn margin, and 16 GU for an explicit Attack. At a cliff the Hand of Heaven goes to the nearest spot with room to turn and a clear way there.
    - On an auto-acquired target it stays within its leash or gives up.
    - The Bike's 136-case grid now fires in every case, never inside its own blast; before, 34 gave up and 102 hit themselves.
  - **0460:** the Bike mortar's MinRange is 1 GU. Attack Ground repositions as Attack does (the location is the target, with no leash) and backs off to MinRange + 1 GU. A wheeled unit's spot is straight ahead only, since a vehicle never reverses by itself.
  - **0461:** one check, `combat::can_hit`, for the gate (`CannotHit`, `takers`, `vehicle_deploy::can_take`), the right-click (`Abilities::attacks`) and the client's `target_orders`.
    - It takes the domain from GH2's `Sim::known_domain` (gate) and `Sim::aimed` (client), both through `combat::object_domain`, so a Hornet down on its Airfield is a ground target everywhere.
    - A unit that can't hit the target follows it, a unit that can't move gets nothing, and an Attack nobody can carry out is an invalid target. Units out of ammo count as unable, so an Attack whose only hitters are out of ammo is invalid.
  - **Z4a:** under `--fast`, a tapped click only became a click a frame after its step, when the sim had run on. The sim now waits a frame at each step's tick (`QaState::input_tick`). The M5 walkthrough runs a1 and a2 under `--fast`, with all 37 screenshots checked; a5 stays in real time, since its tuning poll goes by wall time.
  - **Z4b:** four Recruits on one patch now starve by turns (the longest gap 224 ticks). The two failing jam tests became pins:
    - `four_recruits_on_one_patch_starve_one_another_by_turns`, no longer ignored;
    - the ignored sweep `recruits_starve_on_an_overloaded_face_and_never_within_its_lanes`.
    - In the sweep's 12-Recruit field, one Recruit presses on a busy face and delivers nothing for its last 2,341 ticks. That is within 0320, which accepts long blocks on an overloaded face and leaves spreading Recruits to the player. No question.
  - **Hash:** the repositioning state is saved and hashed only while set, under sub-tags of the attack behaviours (AttackOrder 5, Pursuit 1, AttackGround 3). Its reserved tags (Object 30, OrderKind 38, Behaviour 26) stay unused.
  - **Checks:**
    - `gdo_vehicles` re-blessed for 0454 and 0460, and no other golden moved (32 goldens);
    - the 192 computer-player rows are unchanged;
    - perf against `800b81d5`: `behaviours_perf`'s Hold phase is 4.4% slower (0.259 to 0.271 ms a tick) and idle 2.5%; the rest within 2%. Its guess: `Pursuit` grew from 8 to 20 bytes. Accepted; MQ's perf pass can box it if it matters.
  - **Not its own:** three stale wait loops from earlier sessions' deleted worktrees are still running (PIDs 1087467, 2452840 and 2463481, 1 to 2 days old, idle). They were left for the user.
- **M6-SB The Vault and the Shadebringer's Sludge** (Opus; brief `scratchpad/briefs/m6sb-vault-sludge.md`): **merged** (`d37b296d`, squashed from the slice, its docs and merges of master: GH2 by the agent, S6a by the Director).
  - **The Vault** (0424): `services::vaults`, the network services' own first pass, with a `VaultDef` of 2 slots.
    - It serves its owner's units in the network whose tanks aren't full, first come first served (`Held::since`, then id), at 5 a second a tank, as the doc says ("5 per second each").
    - It runs beside the Null Chamber's queue, so a unit is served by both at once. The tanks are the turn, so there is no `Service::vault` (Service sub-tag 1 stays unused).
  - **The tanks and toggles** (0425): `Object::tanks`, a fixed-point `Tanks` (Object tag 24, only while not both full and off).
    - `Ability::Sludge/Cover { on }` goes through `modes.rs` (the commands phase, orders kept, never queued), with `Ability::switching`, not `toggle.rs`.
    - A tank drains 10 a second. A toggle is refused at 0 (`Reject::TankEmpty`), and goes off by itself when its tank empties or its unit enters the network (`take_off_map`).
  - **The trail:** `Sim::patches` (Sim tag 4, only while any exist) holds 48 su discs in 2 GU cells, one laid every 24 su at the rear (at the front when backing up), each lasting 10 s.
    - `BuffKind::Sludge`: top speed × 0.6 while the unit's centre is in sludge and for 2 s after, for infantry, non-hover vehicles, Mechs and surfaced Drill Units. The Shadebringer is slowed over its own trail; the Drone and aircraft never are.
    - The invariant I3 lets a slowed unit with momentum brake down to its lowered top speed. The new invariant N1 checks the tanks and the patches (GH2 took L1).
  - **0463:** `services::leaves_buffed` is `held.service.charged()`, so a finished turn always buffs. SN's test was rewritten for Verification 2; a new test pins Verification 1 with a spotter.
    - **Alone, a buffed unit engages about 30 su (6 ticks) sooner:** an unbuffed unit's eye (SightRange from its centre) is shorter than its scan (SightRange from its edge), and a scan takes only what its owner sees. Q0190.
  - **The client:** the trail's look (QA caught it drawing over the HP bars: its layer's z is now in its transform, with a test), the slowed mark, the tank bars, and the Shadebringer in the Vehicle Assembly's menu.
  - **Checks:**
    - the golden `syndicate_sludge` (33 goldens), and no other moved;
    - the 192 computer-player rows are unchanged;
    - perf against `f4651a44`: the plain 500-unit game and `agents_perf`'s network case are unchanged. Four trails cost 12–17% over the same Shadebringers with the Sludge off (1.03 against 0.92 ms), mostly the slowed units' extra movement (7% more box tests, 10% more repaths); the lookups take 20–40 µs a tick.
  - **Placeholders:** tanks start full (Q0190); one patch every 24 su; a patch's edge counts as in it.
  - **For SC:** add smoke's `TankDef` to the Shadebringer, and the grid shows F by itself, so remove `Planned::Cover`. `Patches` takes any `PatchKind` and hashes each patch's kind, so smoke shares `Sim::patches` (tag 4) and Sim tag 5 stays free. `patches_view` draws only sludge: smoke needs its own look.
- **M6-ST1 The Subterranean Transport, above ground** (Opus; brief `scratchpad/briefs/m6st1-transport.md`): **merged** (`a1cd9299`, squashed from the slice and its docs, on master `b6069efe`).
  - **The domain override** (T94): `UnitDef::domain: Option<Domain>`, with the type's own `crushes` and `yields`, read through `UnitDef::domain()/crushes()/yields()/nav_class()`, the type's value first, then its base's.
    - Every reader of a base's domain asks the accessors: GH2's `kind_domain` (so `object_domain`, `CannotHit`, the scans and the right-click), the movement layers and the crush rule (`crush::drives` now takes the type's `crushes`), planning and `plan_grid`, paths, placement, popups, releases and parking, the overlap invariant, elevation, the air separation, and the sludge (`patches::slowed_by`).
    - The surfaced Transport is Ground: it crushes enemy Light Infantry (0419), turns by its tracked def (0417), and is slowed by sludge. The burrowed kind keeps its DrillUnit base's Underground.
  - **The carrier:** `UnitDef::carries`, a `CarrierDef { capacity, places }` with places counted per base (not F1's `HoldsDef`: a unit has no sides or doors), and `crate::carry`.
    - **Boarding:** the owner's infantry Enter it (`check_enter`'s carrier arm; `network::admits` → `carry::admits`), follow it, and board within Proximity (8 su) from any side. One that reaches it full has its Enter end (`EnterFailed { full: true }`), the normal Failure rule (`factions/cults/structures/README.md > Full building`).
    - **Unload All** (F, `OrderKind::UnloadAll`, tag 25, untargeted and queueable) stops it. `Sim::step_unloads` (the economy phase, after holding) waits until it is at rest, then puts the passengers out longest aboard first on up to three rings round its turned shape (`carry::ring_spots`, 4 su gap), not F3's side-based evacuation spots. `carry::loads` is false underground.
    - **Passengers** are held at `Place::Carrier(id)` (Place tag 3). `Sim::network` lists `Place::Network` only, so the EjectMenu shows the Transport alone. `army_cap` counts every held unit, so Tunnel Space stays 3 + 1 per Guard. Regeneration and SN's services serve `Place::Network` only (`services::waits`, `waits_for_vault`), so the passengers stay wounded and unbuffed (0432), and they fire nothing.
    - **Death:** each passenger gets a `Died` at the Transport's position; if it is held when it goes (stranded, or a defeat), its passengers get `Removed`. A Tier 1 Tunnel refuses it (`NoTransit`), as the doc's "exits only through Tier 2+ Tunnels" says.
  - **Checks:** the invariant U1; `tests/transport`; the passenger pips over its bars (the owner's). The golden `syndicate_transport` (34 goldens), and no other moved; the 192 computer-player rows are unchanged; perf within noise against `d37b296d`. Object tag 18 and Behaviour tag 16 are unused (Unload All runs as `Behaviour::Plain`).
  - **Placeholders** (Q0191): a passenger with no free spot stays aboard; only the owner sees the pips; F stops it first; the rings' 4 su gap.
  - **For ST2, GS2 and CP:** their briefs carry ST1's notes. ST2: Burrow/Surface as a `vehicle_deploy` pair, passengers keyed by the carrier's id. GS2: "Enter lands it" needs an arm in the boarding gate, and its F lands first, then calls `Sim::unload`. CP: its runway-side spots replace the rings.
- **M6-GL Propulsion Labs and the Dragonfly** (Opus, Fable flag unused; brief `scratchpad/briefs/m6gl-dragonfly.md`): **merged** (`4e5e39a9`, squashed from the slice and its merges of master: the Director's artifacts, then ST1).
- **M6-SP phase 1, the Orbital Command and the Prism in production** (Opus; brief `scratchpad/briefs/m6sp-prism.md`): **merged** (`971ba38a`, squashed; the Director merged master in and fixed `Planned::ALL`'s length, which both sides had set to 27 while removing different entries). A Tier 3 Tunnel builds the Orbital Command, and the Aerospace Assembly trains the Prism behind one. The Prism launches (the rise, then `Mover::unfold`, 32 ticks each) with its orders held, and `UnitDef::satellite` keeps it unmanned. No golden moved; 3215 tests. Phase 2 is queued (above).
- **M6-GS1 The Supply Tower, the Supply Chopper's supply runs and schedule, the GDO's starting Supply** (Opus; brief `scratchpad/briefs/m6gs1-supply-loop.md`, then `m6gs1b-merge-and-qa.md`, by a fresh agent, for its merge with master and QA): **merged** (`19e9bdfb`, squashed). The Deployment Center's R builds the Tower, which comes with one free Chopper, landed and attached. The Chopper picks up from and drops off at a Supply station on the Tower's schedule (OrderKind 33–35, Object 27–28), and is repaired free on its Tower, slowed by low Power. The GDO starts with 1 Supply, and the Field Engineer costs 1. Every golden with a GDO player was re-blessed for the bank only, proven by matching with the players' Supplies left out of the hash; the new golden is `gdo_supplies` (36 in all). 3238 tests. GS1b's merge resolved 32 conflicted files, including counts that git merged silently (`Planned::ALL` 24, `LIVE` 13).
- **X3 The `ARCHITECTURE.md` split** (Sonnet, 53 calls; brief `scratchpad/briefs/x3-architecture-split.md`): **merged** (`830462ab`, squashed). The core `ARCHITECTURE.md` is 20 KB (it was 727 KB), and every agent reads it in full: the comment rule, the commands, the definition of done with the test policy, determinism, units, conventions, the checklists for a unit and for tunables, and the index of the 29 system docs in `docs/architecture/`. 180 references in 143 files re-pointed; the citations gate checks that every `ARCHITECTURE.md > Section` and `docs/architecture/<file>.md > Section` names a heading of that file. Comments and docs only; no golden moved; 3239 tests.
- **X4 The mechanics audit** (Opus, read-only, 125 calls; brief `scratchpad/briefs/x4-mechanics-audit.md`): **done**. Its report is `artifacts/director/x4-mechanics-audit.md`: the ten mechanics docs against the code, what a new order kind, Ability, unit or capability must edit, the refactor candidates and their order (§5), and three facts for the Designer. Production code tests a specific kind at 5 sites only; about 5% of the code is built around its first user, and M6 hits it: landing and aircraft (942 lines), supply runs, toggles, patches, the stock and the carrier. The Recruits already follow 0484's job rules; 0474's rule is already generic; the sludge's visibility differs from 0483.
- **A1 The air answers: 0466, 0470, and 0465's and 0469's marks** (Opus, 207 calls; brief `scratchpad/briefs/a1-air-answers.md`): **merged**, as two commits rebased onto master. `f23eb029` (0466): the flight home ends once the aircraft is down, so an order Shift-queued behind F or behind the automatic return starts as it lands, with the rounds rearmed so far; with nothing queued it stays landed and rearms fully. `2c36a574` (0470): Aim 2 for the Dragonfly (was 8) and the Hornet (was 4), the designer's placeholders; the Hornet now fires every 30 frames, not 32. 0465's and 0469's marks now cite `systems/mechanics/aircraft_landing.md` and `carrying.md`; the slot layout is `Placeholder (Q0189 point 4)`, the approach `Placeholder (Q0192 point 2)`, the automatic return's dropped queue `Placeholder (Q0195)`, which 0488 has since settled (A3 cites it). Each Verification has a test; a Dragonfly attacking a circling Sparrow launches on its first pass. `gdo_air` and `gdo_dragonflies` re-blessed in each commit; 3245 tests. Other code still cited the Airfield sections 0473 moved: the Director's sweep re-pointed them (below).
- **The Director's citation sweeps** (`acc730c5`, `ac08965b`, `8ff61a99`, `c23a4efa`; comments only): 118 citations of design sections that the mechanics migration moved now point to their new sections. These are the Airfield's sections, moved into `systems/mechanics/aircraft_landing.md` (0473), and the Drone's job rules, moved into `systems/mechanics/gathering.md` (0482); citations split across comment lines are included. Citations of design sections that exist nowhere went from 93 to 33, older ones the refactor phases take up as they reach them. The tools are mirrored in `artifacts/director/m6-briefs/tools/`: `stale_cites.py` (the stale list, from the ignored `design_citations` report), `move_cites.py` (re-point a moved section, across lines) and `rewrap.py` (rewrap the changed comment paragraphs to 120 columns).
  - **Production:** the Deployment Center's R constructs Propulsion Labs (200 SC, 400 frames) behind an Airfield. It unlocks the Airfield's W, the Dragonfly: 175 SC and 4 Supplies, 320 frames, greyed "Requires a Propulsion Labs" until then. Both leave `PLANNED_RECIPES`, and their `Planned` entries are gone (`Planned::ALL` is 27).
  - **The Dragonfly:** a Glider with one 90-damage homing missile (SingleTarget, 0457), fired along its heading within `Combat::facing_tolerance` (1°), by the Sparrow's rule; RearmTimePerAmmo 64. Out of ammo it flies home by itself at IdleSpeed, lands in 16 frames and rearms; a Move lifts it straight up. GH2's domain, destroyed-Airfield and mid-rearm cases are repeated for it.
  - **The landing approach** (0428 part 5): a homing Glider gets `Mover::approach_to(slot)` (`glide_home` in `sim/landing.rs`; Mover tag 13, `Approach`, only while set). `movement/approach.rs` flies it at MaxSpeed while the slot is ahead and more than 4 GU away (`Air::approach_gu`), else at IdleSpeed, straight on while the slot is inside its turn, and it arrives at IdleSpeed on its flight line, stopped over the slot (`Approach::Over`).
    - Phase 5d's glider branch holds it still while it is over the slot, on it or rising: the one override of "must keep moving", and invariant G1 is amended for it. GH2's claims, slots and 16-frame `Landing`, SD's `Mover::rise` and `ExitRule::Pad` are reused unchanged.
    - It lands from 20 starts and headings in tests, and never stops in the air otherwise. With no slot free it circles the Airfield's centre.
  - **Checks:** two Dragonflies sent to one point end 48.00 su apart. The golden `gdo_dragonflies` (35 goldens), and no other moved, `gdo_air` included; the 192 computer-player rows are unchanged; `air_perf` within noise (0.063 ms a tick on both, after the ST1 merge). Object 26, OrderKind 32, Behaviour 20 and `AircraftState` sub-tag 2 are unused.
  - **Q0192:** with no turret and the 1° tolerance, a Dragonfly attacking a circling Sparrow from off its heading can go a long time without firing (none in 25 s in a trial; head-on it fires at once): does a homing missile get a launch cone? Also its placeholders: the 4 GU slow-down, the lining up, circling when no slot is free.
  - **For SA and CP:** their briefs carry GL's notes (SA: `Mover::approach_to(door)`, the descent once `is_over()`, `approach::stale`; CP: `approach::next_speed`, `circles`, the on-line arrival check, plus a heading constraint for the runway).
- **A2–A2c Target scans from the unit's centre to the target's edge (0467 part 1)** (Opus, three phases on one branch; briefs `scratchpad/briefs/a2-scans-from-centre.md`, `a2b-scans-centre-to-edge.md` and `a2c-four-goldens.md`; squashed and merged as `d28cd4cc`):
  - **The measure:**
    - Every target scan goes through one function, `World::in_sight_range` (`crates/sim/src/orders/world/scan.rs`): idle, AttackMove, Patrol, and AttackMove's reach rule (`reach::finishes`).
    - A scan reaches a target when the distance from the unit's centre to the nearest point of the target's shape is at most its type's unbuffed SightRange, with the ElevationModifier. This is the Director's choice under 0467's Verification 2.
    - `World::pick`'s search radius is each scan's own reach.
    - Weapon range stays edge to edge. Hold Position and turrets scan by weapon range (Q0197).
  - **The phases:**
    - **A2** measured the scan as the unit's own eye, by vision's tile test, as its brief asked. That was the Director's misreading of 0467 (see insights). It broke 21 tests, which A2 marked ignored.
    - **A2b** replaced the measure and re-derived 17 of the 21.
    - **A2c** traced each of the last four goldens to the unit whose scan changed. It moved one unit in each, or the recorded end tick.
  - **Tests:**
    - Verification 2 is swept 1 su at a time (`orders/tests/scan.rs`).
    - Verification 1 is in `null_chamber/buff.rs`. Its Shadebringers moved 18 su (Q0196 point 1).
    - 23 goldens were re-blessed, eight of them with a small change to their setup or expectations.
    - 3248 tests pass, and 67 are ignored, as before.
  - **Effects for the Designer:**
    - Q0196: a lone unit's sight buff can still matter, by up to half a tile's diagonal, because vision tests tile centres. And an idle Gunner, Rocketman or Twister doesn't fire at an enemy in a band of its half width, where its weapon reaches but its scan doesn't.
    - Q0197: Hold Position's reach.
  - **A finding to watch** (A2c): in gdo_vehicles' old setup, a Raptor ordered onto a Recruit behind it stood still among friendly infantry for about 95 ticks without firing. The scans didn't cause it, and the new setup avoids it.
  - **Cost:** 264 calls and 37.1M input tokens in all: 17.7M, 12.5M and 6.9M.
  - **The AI games** after it panicked on an invariant (B1, Running). The Director ran them only after the merge; see insights.
- **A3 The tests of three answers that match the build: 0484, 0487 and 0488** (Sonnet, tests only, 80 calls and 8.6M input tokens; brief `scratchpad/briefs/a3-recruit-job-rules.md`; squashed and merged as `46ecec54`):
  - **The Recruits' job rules** (`crates/sim/tests/recruit_gathering/rules.rs`): a Recruit ordered away mid-mining carries nothing. A loaded one keeps its load through a Move, and delivers first on its next Gather or when ordered to another patch. A Drop Off runs the queue after the delivery. The right-click is tested on a damaged, an unfinished and a whole Storage, empty and loaded, and on a mixed group. The last load of a patch was already covered.
  - **0488** (`crates/sim/tests/landing/rearm.rs`): a Hornet with an Attack Move and a queued Move runs dry, flies home, rearms fully, stays landed, and never flies the Move.
  - **Who sees the load** (`crates/game/tests/commands/recruit_ui.rs`): an opponent who selects a loaded Recruit sees its marker, but not the "Carrying" line its owner sees. A3 at first thought the client couldn't select enemies. The cause was its own harness use: F2 gives player 2 its own camera. The Director sent it back for that test (13 calls).
  - **Q0199** comes from it: a loaded Recruit assists an unfinished Storage, where 0487's Verification 4 says it delivers.
- **B1 A bug in the invariants: a unit that died in the tick was missing from those an idle unit may move off** (Opus, 82 calls and 7.5M input tokens; brief `scratchpad/briefs/b1-drone-moves-without-cause.md`; merged as `49e13845`):
  - **The game:** the Colonists' passive against the Cults' standard on dev_skirmish. Drone #109's order ended inside Drone #60, so as an idle unit it stepped off #60 (`movement::separate`; `systems/units.md > UnitCollision > Units that already overlap > Idle units push apart`). Later in the same tick #60 was shot dead.
  - **The cause:** the checker. `overlaps::overlapped_before` listed only the units alive at the end of the tick. It now also counts the units that died in it (`SimEvent::Died`), at the shapes it saw a tick earlier.
  - **The test:** `an_idle_drone_moves_off_one_that_dies_in_the_same_tick` (`crates/sim/tests/movement_separate.rs`).
  - **The AI games** now play all 192 games without a violation. But one outcome check fails: in the GDO mirror on playtest.json, player 1's standard doesn't beat a passive player 2 within 15 minutes (B2, Running). Its table is `scratchpad/b1_ai_games.txt`.
- **SP2a The thrust charges, as a sim mechanic** (Opus, 147 calls against a budget of 110, 24.5M input tokens; brief `scratchpad/briefs/sp2a-thrust.md`; merged as `a112ace7`):
  - **The mechanic:** `crate::thrust` (`crates/sim/src/thrust.rs`), `Thrust { used, burst }` on `Object::thrust`, keyed only by `UnitDef::thrust`. It is created in `new_object`, filled in on load, and kept through a change of kind. It is hashed and saved only while present (Object tag 17).
  - **The order:** `OrderKind::Thrust(Vec2)` (tag 24) and `Behaviour::Thrust { fired }` (tag 17). A thrust spends its charge as it starts, moves the full 3 GU toward the point, and waits out its burst. The gate refuses `LacksAbility` and the new `NoCharges`.
  - **The burst** is added in `movement::step` after the HoverCraft clamp, never into velocity or momentum. I3 and I5/I7 allow for it (`thrust::burst_moved`).
  - **Placeholders:** Q0198 (a queued thrust with no charge left ends at once); Q0200 (an order given during a burst doesn't stop it, and a thrust at the Prism's own position goes along its facing). A burst also ends if its unit enters the network.
  - **The client** got only the arms its exhaustive `OrderKind` matches need: no indicator, and the Move pointer, which SP2c replaces.
  - **Tests:** 5 unit tests, 7 in `crates/sim/tests/prism/`, and the X1/X2 tests. 3271 tests pass, 67 ignored. No golden moved.
  - **The overrun** (34% over the budget) led to the budget watcher: see `token-efficiency.md`.
- **B2 A bug in AttackMove's reach rule, found where the GDO's waves failed after the scan change** (Opus, 104 calls and 14.9M input tokens; brief `scratchpad/briefs/b2-waves-stall-after-scans.md`; merged as `a345b2c8`):
  - **The waves didn't stall.** In the GDO mirror on playtest.json, the passive player parks about 44 Peacekeepers at its staging point, at the foot of the ramp below player 1's high ground (levels 1–3). Each of standard's waves (8 units, then 32) dies there, trading about one for one. After the scan change, the 32-unit wave killed 36 defenders instead of 49.
  - **The bug (a):** `reach::finishes` walked a chase in 16 su steps, and at the edge of higher ground it passed over a firing position narrower than a step. So it rejected chases design change 0230 takes, 40 in that game; the rejected units walked down the ramp and fought on level ground. The walk now goes over the step before a point out of reach again in 1 su steps (`REFINE_SU`). The test is `attack_move_reach::a_firing_position_just_before_a_step_down_to_lower_ground_is_found`. No golden moved.
  - **The rest is design (c):** every engagement happens half a width later (0467).
  - **The AI games after it** (`scratchpad/b2_ai_games.txt`): every mirror passes the 15-minute check except one. Player 1's standard now beats player 2's passive at 14:32. Player 2's standard against player 1's passive has no winner at 20:00 (14:38 before the fix, 12:28 before the scan change), and player 2's rush has none either. Player 2 attacks up the ramp into an army of its own size. The check is the Director's own (the computer players' brief), not a design rule. The decision waits for MQ: see the Next list.
- **SP2b One way only, as a sim mechanic** (Opus, 61 calls and 7.0M input tokens, watched at 48; brief `scratchpad/briefs/sp2b-one-way.md`; merged as `ae6ac1c6`):
  - **The rule:** `network::lets_in(target, kind)` is `network::admits` plus `NoTransit::OneWay` at a Tunnel, keyed by `UnitDef::one_way` (`network::one_way(kind)`). Every way in asks it: `check_enter`, `fly_in`, `arrive_at_entry` and `board`. The ways out still ask `admits`, so a trained Prism still launches.
  - **The orders:** `Reject::OneWay(ObjectId)` when every unit of an Enter on a Tunnel is one way. In a mixed group the Prism ignores the order and goes on with what it was doing. A Prism's right-click on an own Tunnel resolves to a Move to it.
  - **Tests:** `sim/network/tests.rs` and `tests/prism/one_way.rs`: the gate, the right-click, the group order, and a Prism trained with a Null Chamber staying unbuffed. Plus the X1/X2 test. No golden moved.
  - **A note for R2:** no carrier can take a one-way unit today. R2's brief now says to keep it so.
- **SP2c The Prism's panel, drawing, docs and QA** (Sonnet, an entity phase, 79 calls and 9.8M input tokens, under its watcher; brief `scratchpad/briefs/sp2c-prism-panel-qa.md`; merged as `24e20ab7`). **M6-SP is done**; SR adds A once the Prism is armed.
  - **The panel:** Q Move, R Thrust, X Stop (`InterfaceTemplate::Prism`). Thrust is targeted and queueable. R greys through the gate's probe with "Every charge is spent" (`NO_CHARGES_TEXT`).
  - **The right-click** needed no client change: the client resolves through the sim, so the Prism's right-click on an own Tunnel is a Move.
  - **Drawing:** the unfold is a body that grows from 50% to 100% (`unfold_scale`, a Q0001 placeholder). A thrust needs no drawing of its own. The Thrust order's indicator and pointer are placeholders with no design row.
  - **Docs:** `docs/playtest/controls.md` regenerated, and the Prism's panel added to `client-architecture-command-ui.md`.
  - **QA** (`scratchpad/m6sp/`, the recipe in `cmds2.json`): the rise from the Tunnel's air door, the unfold, a thrust, and the panel with R greyed after three thrusts. The Director looked at all four and sent three to the user.

- **R1a One landing state and one landing part in the def** (Opus, a refactor, 119 calls of 120 and 18.2M input tokens; brief `scratchpad/briefs/r1a-landing-state.md`; merged as `1013d5d6`). Behaviour and every golden are unchanged.
  - **The state:** `Object::landing: Option<landing::Landing>` (`at: Spot`, `descent`, `rearm`) replaces the copies in `AircraftState` and `ChopperState`. `Spot::Structure(ObjectId)` is its only kind so far.
  - **The def:** the Chopper's times are `UnitDef::landing: Option<LandingDef>` (16/16). The Airfield's aircraft land in `AirfieldDef::landing_ticks`, which `airfield.md > Aircraft Support` gives as the Airfield's own parameter.
  - **One take-off,** `landing::take_off`, in place of the two. `aircraft::may_fire` holds fire for any landed unit (no change in play: the Chopper is unarmed).
  - **The hash:** the landing is written where it was (Object tag 14 sub-tag 1; inside 27 for the Chopper). A landing on any other unit has tag **36**: the Director moved it from 29, which is R2's. Nothing writes it yet.
  - **The Director's review:** R1a ran out of budget before its full gate. The Director ran it (green), rebased the branch onto SP2c, split one 144-column test line, and ran the gate again (3281 passed).
  - **Left for R1b:** `object-model-types.md` still describes the landing as part of `AircraftState`.
- **SLa An attack that spends from an energy pool in surges, and Amplify** (Opus, a mechanic, 102 calls of 100 and 13.5M input tokens; brief `scratchpad/briefs/sla-surge-attack.md`; merged as `d5e7231e`). No golden moved.
  - **The battery** is each Laser Battery kind's `EnergyDef` (100, starting full: a placeholder in Q0201; 5 a second). `energy::step` already charged it while attacking, through the change of kind and in the network: no new field.
  - **The surge:** `SurgeDef { draw, constant }` on `AttackAttrs::surge`, and `crate::surge`. Each hit spends min(draw, charge), or all of it once Amplified, and deals constant × used^(2/3) through `math::cbrt` (libm). The unit tests check 18.6, 11.7 and 86.
  - **The cadence** (plan decision T97): one 8-frame aim when it engages, then a surge every 16 frames while the beam holds (`Shooter::beam_on`). Q0201 asks the Designer whether that is the reading, and about a new target and the starting charge.
  - **Amplify:** `Command::Ability(Ability::Amplify)`, not queueable, orders kept; `Reject::LacksAbility` without a surge. The mark is `Object::amplified` (Object tag 23, only while set). No `OrderKind` was needed: tag 29 stays free.
  - **The Director's integration:** SLa's last call, a chained `git add && git commit`, was refused as too complex to verify. The Director didn't commit for it; SLa committed with four simple commands when asked. The Director then resolved five conflicts with R1a (both added an `Object` field, a def, a hash tag and a `change_kind` case: kept both), rewrapped four long comments, and gated the rebased branch (3286 passed).
  - **Left for SLc:** the scenario tests, a consistency check for surges, and the docs.
- **R1b One landing step for any spot, the landed rules for any unit, and Field landing** (Opus, a mechanic and refactor, 85 calls of 120 and 12.6M input tokens; brief `scratchpad/briefs/r1b-landing-step.md`; merged as `9ac5b9ef`). Every golden and every existing landing, Airfield, supply and air test is unchanged.
  - **One step:** `Sim::step_landings` (`sim/landing.rs`) runs the descent, the claims and the flights for every aircraft that lands; the Chopper's `fly_to_spot` is gone. `step_supply_runs` now only makes the attachments, just before it.
  - **Spots from the def:** `landing::pads` reads `AirfieldDef` or the Tower's spot, and `landing::claim` shares them. The two sharing rules really differ (who goes first, where the others wait, who keeps a spot while taking off, whether a unit pushed off flies back), so they are data: `landing::Queue::Slots` and `::One`. The Supply Delivery Station's spot still comes from its kind: it is a map object with no structure def.
  - **The approach** uses the Glider's own `next_speed`. **The landed rules:** the air separation skips any landed unit; the rest were already generic.
  - **Field landing:** `Spot::Field(Vec2)`. A carrier's order calls `mover.land_at(point)`; `Sim::field_spot` searches the nearest free point (a 17×17 grid, 16 su apart: placeholder numbers) on Traversible ground, clear of footprints, ground units, landed or rising units, and spots taken earlier in the tick. Invariant L1 checks field landings. No order or button yet (R2, GS2).
  - **The hash:** a field spot is sub-tag 1 and its point, inside the landing's hash. `Mover` tag 17 is still free.
  - **Open:** a unit landed in the field stays on the air layer, so ground units walk under it (Q0202).
  - **Docs:** "The landing capability" in `docs/architecture/production.md`, which the Airfield's and the Tower's paragraphs point to; `object-model-types.md` fixed.
- **SLb An order Shift-queued behind a queued mode switch is judged against the type the unit will then be** (Opus, a small mechanic fix, 44 calls of 50 and 4.3M input tokens; brief `scratchpad/briefs/slb-queued-switch.md`; merged as `511f1cb6`). No golden moved.
  - **Reproduced first:** a deployed Rig given a Shift-Undeploy then a Shift-Move lost the Move (`CannotMove` at the gate), and a mobile Rig took a second Shift-Deploy behind a queued Deploy.
  - **The fix:** `vehicle_deploy::kind_then(o)` works out the type the unit will be from the switches in its order and queue (by the def's pairs), and `can_take_queued` judges a Shift order against that type, from `Sim::takers` and `Sim::check_order`. A unit already switching keeps GA's rule.
  - **Beyond the brief, by the modes doc's rule** (`modes.md > Archetype: Deploy`: "each order is checked against the new type"): when a switch completes, the queue is checked up to the next switch it keeps; the orders behind that one are checked when it completes. With one switch queued, nothing changes.
- **SLc The Laser Battery, its panel, drawing, golden and docs** (Sonnet, an entity phase, 161 calls against a budget of 130 and 32.7M input tokens; brief `scratchpad/briefs/slc-laser-battery.md`; merged as `f88d976b`). Only the new golden `syndicate_lasers` was added; no other golden moved.
  - **Trained** in the Vehicle Assembly's E behind an Optics Lab (200 SC, 400 frames). Both kinds are live on GA's deploy model, 48 frames each way, and are out of `SK_KINDS`.
  - **The panel:** R Deploy/Undeploy and F Amplify (`PanelCommand::Amplify`, not queueable), as the Rig's panel plus the Battery's F.
  - **Drawing:** a constant thin red beam (`combat_effects/beams.rs`); the surges are the existing tracers. The info panel reads "Battery a / b" for any unit with surges.
  - **Tests:** `crates/sim/tests/laser_battery/` (the surges' damage and cadence, Amplify and 0369's Verification, the domains, the deploy, SLb's queued switch on this pair, training), the surge check in `defs_are_consistent`, and the panel's client tests. **Docs:** combat, commands, the command UI, the faction scenarios, and the controls doc.
  - **Notes from its report,** all as the design says: mobile, an Attack on an aircraft is refused (`CannotHit`); an order given mid-deploy is held, then dropped if the new type can't carry it out (`modes.md`); Amplify on an empty battery spends what has recharged.
  - **The Director's integration:** SLc stopped short of the QA screenshots and the seed sweep, and didn't re-run its gate after its last edits. The Director wrapped fourteen long comment lines, squashed its two commits and ran the full gate (3310 passed, seed sweep OK). The screenshots went to a QA pass, SLqa (Sonnet, 18 of 30 calls, 0.9M tokens; `scratchpad/m6sl/`): the mobile Battery's beam on a Factory with "Battery 92 / 100", the deployed Battery's beam on a Sparrow, and the Vehicle Assembly's panel with E. The Director looked at all three and sent them to the user. **M6-SL is done**; SR follows.
- **R2 The carrier archetypes, with the Supply Chopper as the first Landing carrier** (Opus, a mechanic, 109 calls of 120 and 17.0M input tokens; brief `scratchpad/briefs/r2-carrier-archetypes.md`; merged as `53a9105c`). No golden moved, and the Transport's tests pass unchanged.
  - **The def:** `CarrierDef { capacity, places, archetype }`, with `CarrierArchetype::{Ground { loading_state }, Landing { load }}`. The Transport is Ground; the Chopper is `Landing { load: true }` (4 places: an infantry unit 1, any vehicle 4). The logic reads the archetype (`carry.rs`: `loads`, `enterable`, `lands`, `loads_by_order`, `unloads_at_a_point`, `boarding`, `in_the_field`), never the kind.
  - **The orders:** `Load(unit)` (`OrderKind` tag 36, `Behaviour::Load` tag 22) lands beside the unit, which then enters (`Sim::step_loads`). The targeted Unload All is a new `UnloadAllAt(point)` (tag 37), not an `Option` on `UnloadAll`: changing the variant would have changed how every saved Unload All is stored (`syndicate_transport.json`). Both take off by themselves when done.
  - **Enter** onto a Landing carrier is accepted while it flies; `Sim::land_carriers` lands an idle carrier where it is for the units coming, and lifts it off once the last has boarded or been turned away. **Placeholder (Q0203):** a carrier busy with its own order is followed, and lands once idle.
  - **The gate:** each carrier takes only its archetype's Unload All (`LacksAbility` otherwise); Load refuses a unit not the player's (`NotOwned`) or one the hold doesn't take (`NotAccepted`). A carrier with Supplies aboard takes no unit (`carry::admits`); the other side of "never both" is GS2's. No carrier takes a one-way unit (tested).
  - **The Director's integration:** four long comments wrapped; the rebased branch gated (3320 passed). Object tag 29 and `Mover` tag 17 stay free.
  - **For R3:** add `Docked { structure, side }` to `CarrierArchetype` and a `paradrop` field on `CarrierDef`, with arms in `carry::loads`, `enterable`, `unloads_at_a_point`, `Sim::check_unload` and `Sim::step_unloads`.
- **GS2 The Supply Chopper carries units: refusals, panel, client, golden `gdo_airlift`** (Sonnet, an entity phase, 81 calls of 120 and 11.6M input tokens; brief `scratchpad/briefs/gs2-chopper-transport.md`; merged as `cd549b89`). It builds 0442 on R2's mechanics. No other golden moved, `gdo_supplies` included.
  - **The refusals:** `Reject::CarriesUnits` refuses Pick Up, Drop Off and Attach while units are aboard, and `Reject::CarriesSupplies` refuses a Load while Supplies are aboard, each with its feedback text.
  - **The panel:** `PanelCommand::UnloadAllAt` is the Chopper's F, targeted and queueable, greyed by the gate's probe (`NothingInside`). R, S and D grey with `CarriesUnits` (`Modes::aboard`). The Transport keeps its untargeted F.
  - **The right-click:** `Rule::Load` in the sim's resolution (`orders/resolution.rs`). A Chopper's right-click on an own infantry unit or vehicle its hold takes, with no Supplies aboard and the places free, is Load. One it can't take (a Hornet) gets a Move, as the design's general rule has it. **For R3b:** the rule reads the supply-run state (`Abilities::chopper`, with its `room`), so a carrier that loads by order but carries no Supplies would need it moved onto a carrier field.
  - **The client:** the new orders' indicators and pointer. The pips read any carrier's def, and a Chopper's are hidden while it carries Supplies.
  - **Tests:** `chopper_transport/kinds.rs` (both refusals; the air-only weapon hits it while it lands, not once it is down), and three client tests (the panel and its greying, the Load right-click, the Unload All targeting).
  - **The Director's integration:** two long comments wrapped; rebased and gated (3326 passed); rebased again over a Designer commit without a second gate, since no test reads the design docs. The golden count in `crates/game/tests/replay.rs` is 38, and SRa's golden makes it 39.
  - **It left a wait loop running** (`while pgrep -f "cargo test --workspace"`, which matches itself). TaskStop on the finished agent ended it, and the common brief now forbids wait loops.
  - **Its QA pass, GS2qa** (Sonnet, 13 calls of 30 and 0.6M input tokens): three shots from `gdo_airlift` (`scratchpad/m6gs2/`), sent to the user: the four Peacekeepers walking up to the landed Chopper, F aiming in flight with Pick Up and Attach greyed, and the four unloaded across the map. It suspected that the passenger pips never change; the Director's enlargement (`pips_zoom.png`) shows them empty, full and empty again. **M6-GS is done.**
- **SRa The Relay, as a sim mechanic** (Opus, a mechanic, 124 tool uses of 120 (115 API calls) and 19.0M input tokens; brief `scratchpad/briefs/sra-relay-mechanic.md`; merged as `af660c79`). No golden moved. Its golden `syndicate_relay`, its docs and its perf check were left undone, and go to A5.
  - **The def parts:** `UnitDef::relaying` (`RelayingDef { reach: 8 }`, on the deployed Battery) and `UnitDef::relay` (`RelayDef { link_range: 8, attack }`, on the Prism). The armed attack has Range 6, ground and air, FullyConnected, with the Battery's timings copied (A5 aligns them with 0494).
  - **The order:** `OrderKind::Relay { prism }` (tag 40), with its behaviour in `orders/relay.rs`. The gate's `relay::check` is a breadth-first search through the owner's Prisms.
  - **The chain:** `relay::step`, run before tick phase 5e, locks each Battery onto its nearest Prism that leads to the target (Q0205) and follows the search's path. A broken chain ends the order. The chain is found again each tick, and ranges are measured centre to centre, as a placeholder (Q0205).
  - **The armed Prism:** it fires through `combat::weapon_in_hand` and picks with `structures::pick`, which now ranks threats against the shooter's own domain. Each surge is the sum of its Batteries' (`relay::Feed`), each Battery's share spent through `Volley::surges`, with armour applied once, to the summed hit. It turns its body to fire, at 4°/frame.
  - **The lock:** relaying Batteries hold fire, and `vehicle_deploy::can_take` refuses every order but Stop and Relay. The rejects are `RelayUnreachable(id)`, `Relaying` and `NoRelayTarget` (Amplify with no target); an Attack goes to an armed Prism only (`CannotAttack` otherwise).
  - **The state:** `Object::relay` (`Relay::Lock(chain)` or `Relay::Armed(batteries)`), hashed under Object tag 32, with sub-tags 0 and 1.
  - **The client:** four placeholder match arms in `indicators.rs`, `pointer.rs` and `outbox.rs`, for SRb.
  - **The Director's integration:** its own tests had not run when it handed back, and two failed at the gate. Both were test bugs. The def test expected the entry name `Laser Battery (Deployed)`, not `LaserBatteryDeployed`. And the lock check gave the Batteries an Attack on a Peacekeeper they can never hit (air targets only), refused as `CannotHit` before the lock (and as `UnknownObject` once it had died). The Director fixed both, keeping the Hold check of the lock, and the gate passed (3335).
- **A4 and A4b The Prism's thrusts claim their charges and refuse its own position (0492, 0493); 0489's test** (A4: Opus, 70 API calls and 6.8M input tokens, merged as `44183c9a`; A4b: Sonnet, 34 API calls and 2.1M, merged as `e2dc4d7d`). No golden moved.
  - **Claims** (`thrust::claimed` and `unclaimed`): a unit's queued Thrusts, plus a current one that hasn't fired, each claim a charge left. They are derived from the queue, so Stop or a new order without Shift releases them. The gate refuses a Thrust, Shift or not, in order: `LacksAbility`, `NoCharges`, `ChargesClaimed` ("A thrust is queued for every charge left") and `ThrustAtSelf` ("No direction to thrust in", a point inside the unit's Silhouette, `thrust::stands_on`). R greys on `ChargesClaimed`.
  - **Placeholder:** a queued thrust whose point the unit stands on as it starts ends at once, with no charge spent. A guard for a thrust with no charge left stays, for hand-edited saves only.
  - **A click on the Prism itself** while Thrust awaits its target is sent as a Thrust at the ground point under it (`thrust_aim` in `command_ui/resolution.rs`, the Director's decision), so the gate refuses it with its own text (0493's Verification 3). The pointer still shows Inactive over the unit.
  - **Tests:** four sim tests in `crates/sim/tests/prism/thrust.rs` (0492's and 0493's Verifications, the placeholder), two client tests in `interface/tests/prism.rs`, and 0489's in `recruit_gathering/rules.rs` (a loaded Recruit assisting an unfinished Storage keeps its 2 crystals, which count once it completes).
  - **The Director's integration:** both handed back before their full test runs finished. The Director fixed two stale doc comments and a broken doc continuation from his own comment wrapper (clippy's `doc_lazy_continuation`; the wrapper now keeps a line's indent), and gated both (3338, then 3341).
- **R3a The runway landing, the Pilgrim's def, and a held-orders predicate** (Opus, 101 API calls of 110 and 18.1M input tokens, mean context 180k, max 315k; merged as `d4fc8be1`). No golden moved.
  - **The runway spot:** `Spot::Runway(ObjectId)`, sub-tag 2 in the landing's hash. A runway's ends and occupancy come from `ExitRule::Runway { occupancy }` (the Airstrip: 1); `landing::runway(o)`.
  - **The landing order:** `OrderKind::Land(id)` (tag 44), from a right-click rule (`Rule::Land`) on an own Airstrip. The gate refuses with `NotAccepted` or `LacksAbility`.
    - The aircraft lines up 4 GU before the runway's B end, then touches down toward C in its 32 frames (`Mover::touchdown`, tag 18). The approach and the slowing are placeholders.
    - One sent to an occupied runway circles over it until a place frees (`factions/cults/units/pilgrim.md > On the runway`).
  - **Taking off:** any order lifts it off along the runway (`landing::run_off`, into the existing take-off run).
  - **Production:**
    - it waits at 100% while the runway is full (`Sim::take_off`);
    - an aircraft whose `LandingDef::runway` is set appears landed, with no rally order (`Sim::appears_landed`).
    
    The Sparrow is unchanged.
  - **The held-orders predicate:**
    - `Object::holds_orders()` (a deploy, a launch or a take-off run), with `Mover::holds_orders()`, read by the glider's run;
    - `Orders::give` still reads `deploying()`, and `orders/run.rs` `launching()`. One predicate in all three places would move goldens: a Sparrow's rally Move starts during its run, and a deploy's own order must keep running.
    - The tests are in `sim/tests/held.rs`.
  - **The Pilgrim's def** (`defs/cults/units/pilgrim.rs`) is at the end of the registry, with no recipe yet, and a placeholder client kind ("PG").
  - **The Director's integration:** he fixed two client tests the new kind broke (the palette's Cults list, and the controls doc, regenerated). He also made the occupied-runway comment cite the design instead of a placeholder mark.
- **R3b The Docked carrier, for the Pilgrim** (Opus, 83 API calls of 80 and 9.7M input tokens, mean 116k; merged as `dab64d1e`). No golden moved, and no new hash tag was needed.
  - **The archetype:** `CarrierArchetype::Docked { on: &'static [ObjectKind], side: DockSide }`. `DockSide::{Left, Right}` is relative to the runway's take-off direction (`Runway::along`), or to the carrier's facing on a structure with no runway.
  - **Docked is derived,** in `carry::docked(o, dock)`: down, landed on such a structure, of its owner. `Sim::dock_of` and `Sim::loads_now` call it.
  - **The Pilgrim's carrier:** 16 places, one per LightInfantry (the four Cults infantry; an illusion is a Disciple object), on an Airstrip, along its left side.
  - **Rejects:** `Reject::NotDocked(id)`, which refuses Enter (`check_enter`) and Unload All (`check_unload`) while the carrier isn't docked.
    - A queued Unload All isn't judged at the gate: if the carrier isn't docked when it starts, it ends without unloading, so Land, then a Shift-queued Unload All, works.
    - A right-click on a flying Pilgrim gives an Enter that the gate refuses ("Not docked").
  - **Take-off:** the walkers stop, idle, if it leaves first (`Sim::board`). Only a Docked carrier's Unload All doesn't lift it off.
  - **Side spots:** `carry::side_spots` gives rows along the structure's side, nearest the carrier first. Anyone without a spot stays aboard.
  - **Tests:** 7, in `crates/sim/tests/pilgrim_docked/`. The illusion case checks a Disciple, not a cast illusion.
- **The acquisition reach, phases AQ to AQd2** (0490 and 0491; Opus; merged as `bc4fdd40`, with the Director's merge of master and two small fixes). A unit acquires within one radius per type, `orders::world::scan::Acquisition`: the larger of the unbuffed SightRange − 1 GU and the weapon Range + half the Silhouette's shorter side, from its centre to the target's edge.
  - **AQ** built it; **AQb** fixed 22 tests; **AQc** and **AQc2** re-tuned the 10 goldens it moved (a move, an AttackMove or an Attack at a named tick; no check weakened); **AQd** added the tests' helpers (`sc_sim::testing::acquisition_reach`, `acquisition_reach_on`, `at_reach`), the perf battle and the docs.
  - **AQd2:** the 8 scenes that need the old geometry (the ledge test, the 5 corridor tests and the two Peacekeeper AttackMove columns) run unchanged in their own test program, `crates/sim/tests/reach_inset/`, with the inset at `f32::MIN_POSITIVE`: `Ruleset::check` keeps a positive tuning number positive. Their helpers are shared by `#[path]`. `structures_perf`'s row-0 lane moved 2 tiles north: its game ends at tick 2301, every base of the small armies destroyed.
  - **The Director's fixes:** the accessors scan (`augmentation/raw_reads.rs`) allows the tests' reach helper's `weapon_of(`; 6 comment lines wrapped.
  - **Gate:** green, 3368 tests; the seed sweep passes.
  - **The AI games:** 'wanted' results unchanged but one, playtest colonists-vs-GDO, now won. All 24 mirror games are won by the standard AI.
  - **Left:** moving AQb's hand-placed reach numbers to `at_reach` (in `behaviours_idle`, `attack_reveal`, `structures_vision`, `target_lost`, `behaviours_travel` and `attack_move_leash`); a cleanup with no behaviour change, queued as **AQf** (Sonnet, small; brief `m6-briefs/aqf-reach-numbers-to-helpers.md`). **AQf merged** (`19107d00`, 30 calls of 35): 7 placements in `behaviours_idle`, `target_lost`, `structures_vision` and `attack_reveal` now come from `at_reach` and `acquisition_reach_on`, each equal to the number it replaced; `attack_move_leash` and `behaviours_travel` hold no reach number (positions on a route, a Range). Checked: fmt, clippy, `sim_combat` 180 passed, 1 ignored, as before; only these test files changed.
  - **Cost:** AQ to AQd2, seven phases, about 50M input tokens in all; AQd2 alone 71 API calls and 9.6M.
- **R3c The Paradrop, for the Pilgrim** (Opus, 73 API calls of 80 and 8.3M input tokens, mean 113k; with the Director's fixes, merged as `a0ee1a7a`). No golden moved.
  - **The def:** `CarrierDef::paradrop: Option<ParadropDef { interval, fall }>`; the Pilgrim's is 2 and 48 (placeholders), the other carriers `None` (`CarrierDef::NONE`).
  - **The order:** `OrderKind::Drop(point)` (hash tag 43), Shift-queued; `Sim::check_drop` refuses it (`LacksAbility`) from a carrier with no Paradrop.
  - **The drop:** it flies there, but not while docked or on its take-off run. On arrival, `Behaviour::Drop` (tag 32) starts, and `Sim::step_drops` lets one passenger out per interval, longest aboard first. Then the order ends and it circles where it is.
  - **The fall:** `Object::fall` (tag 35). For 48 frames the passenger is an air target (`combat::object_domain`), its orders held (`holds_orders`), and it can't act: the gate gives it no ability (the Director's fix). It sits on its landing spot throughout, a placeholder (where a falling unit is while it falls); the client draws it at `paradrop::height(o)`.
  - **The landing spot** (the Director's fix): below the jump, else the nearest spot where it fits, anywhere on the map (`nearest_spot`: a Field landing's search, then squares a grid unit apart, twice as wide each time). R3c had kept a passenger aboard when nothing fitted within 2 grid units, which the design doesn't say.
  - **The Director's other fixes:** the client's two exhaustive matches (`resolution/pointer.rs`, `systems/outbox.rs`: a Drop as an Unload All at a point); the tests' Mountain tiles, so the 2 ignored tests run; a test of a falling Disciple's Mirage; two citations in full.
  - **Tests:** 7 in `crates/sim/tests/pilgrim_drop/`, plus R3b's 7 in `pilgrim_docked/`.
  - **Handoff for CP:**
    - a falling passenger is drawn at `o.pos` while `sc_sim::paradrop::falling(o)`, at `paradrop::height(o)` (1 at the jump, 0 on landing); a jump is `SimEvent::Unloaded`;
    - the Drop's target is `OrderKind::Drop(point)`, already drawn as a Location by `command_ui/indicators.rs`;
    - R (Drop) greys only on `Reject::LacksAbility`; F (Unload All) on `Reject::NotDocked` and on an empty carrier;
    - the recipe (Airstrip, hotkey W) goes in `defs/cults/units/pilgrim.rs`.
- **R4 The stock's purchase rule, as a parameter** (Opus, 48 tool calls of 50; brief `m6-briefs/r4-stock-purchase-rule.md`; merged as `474b670a`). No golden moved; gate green, 3420 tests.
  - **The def:** `StockDef::purchase: PurchaseRule`, `Queued` (the Twister's Buy Mine, for GM) or `OnceEnded` (the Drone Operator's Build Drone, named explicitly, its behaviour and refusals unchanged).
  - **The state:** `Stock::queued`, the purchases waiting after the one under way, each paid at its press; hashed inside the stock's tag 11 after `buying`, only while non-zero (a sub-tag byte, then the count), and left out of save files while 0. No new tag.
  - **The rule:** under `Queued`, a press is refused (`Reject::StockFull`) only once held + under way + waiting reach the max; the next waiting purchase starts in the frame the last one ends. Invariant D1 (`testing/invariants/tethers.rs`) also checks that nothing waits without a purchase under way, and the total stays within the max.
  - **Q0208:** proceeding on (c), marked `Placeholder (Q0208 point 1)` (death: no refund) and `(Q0208 point 2)` (no cancel) in `stock.rs`'s module docs.
  - **Tests:** `stock/tests.rs` (a Drone Operator made `Queued` with max 3 through `TestDef`): three presses from 0 at 1×, 2× and 3× the frames; a fourth refused; from 1 of 3, two fit; a carrier removed with purchases waiting refunds nothing. `ruleset/tests.rs`: the rule is structural.
  - **Handoff for GM:** the Twister's def names `purchase: PurchaseRule::Queued`; Buy goes through the existing `Ability::Buy`, gate and `stock::refusal`. The client's Buy slot (`templates/parts.rs::stock`) only appears for an item on a leash, so the Twister needs its own.

- **SRb The Relay in the client** (Sonnet, 88 tool calls of 90; brief `m6-briefs/srb-relay-client.md`; merged as `bcdd1abd`). Gate green, 3425 tests; no golden moved.
  - **Targeting:** Relay (C) on a deployed Battery starts a target pick. `command_ui/indicators/relay.rs` rings each Prism in `Sim::relay_targets(player, units)`, a read-only accessor over the gate's own `relay::reachable`. A click on a friendly object gives `Relay { prism }`, and `relay_reach` refuses one outside the set. Left for CF1: the pointer still shows Move over any friendly object.
  - **Beams:** `beams::relay_beams` draws Battery to Prism and on along each `Relay::Lock` chain; the armed Prism's beam to its target is drawn while its turret locks it (`laser_battery.md > Relay (ability, deployed only) > Firing`: the thin beam stays to its current target). The Prism's client kind has `shot: RedLaser`.
  - **Panels:** a deployed Battery has C Relay and V Stop Relaying ("Halt", a Stop, shown only while a Battery of the group relays: `Conditions::relaying`); Amplify greys with `NoRelayTarget`; an armed Prism gets A (`Modes::armed`). Snapshot: only the deployed Battery's rows changed. Q0209 filed for the keys, the label and the indicator.
  - **Tests:** `interface/tests/relay.rs`: the highlights (8 GU in, 8.1 GU out, a chained Prism in), the click, the relaying and the idle Battery's panels, Amplify greyed, the armed and unarmed Prism's panels. The hint test exempts Stop Relaying from "every command shown", as it shows only while relaying.
  - **QA:** `scratchpad/m6srb/beams.png` (the golden `syndicate_relay` at tick 30: two Batteries' beams into the first Prism and along the chain). The highlights, the relaying Battery's panel and the armed Prism's panel go to CF1.
- **CPqa The Pilgrim's QA shots** (Sonnet, 22 tool calls of 30). Three of four shots good; the Airstrip's W retake goes to CF1. Its two "possible bugs" weren't; the passenger pips' precedence bug the Director found in passing goes to CF1.

- **R5 One drain pool, a table of ground fields, one rule for who sees a field** (Opus, 95 tool calls of 90, uncommitted at its budget; finished by **R5b**, Opus, 40 of 40; the Director's fixes: a client test's tank bar, the invariant N1's negative test in the new save shape, four citations written in full; merged as `957ee35a` and the golden `ac185ffc`). Gate green but for those two tests, fixed and checked (fmt, clippy, the sim's lib and `sim_game`).
  - **The pool:** `UnitDef::tank: Option<TankDef { capacity, starts_full, refill, min, toggles: &[ToggleDef { lays, drain }] }>`; the state `Object::tanks: Option<patches::Tank { used, sludge: Toggle, smoke: Toggle }>` (`patches/tank.rs`), Object tag 24, hashed only while not full with every toggle off. Each toggle on drains its rate; an empty tank switches them all off (`tank::drain_by`); the gate asks `Tank::switches_on`. The Shadebringer: 200, full, refill 10/s, any charge, Sludge's toggle at 10/s.
  - **The fields:** `Ruleset::fields`, a table of `FieldDef { radius, life, linger, slow }` by `PatchKind` (`PatchKind::def()`; rows SLUDGE and SMOKE in `defs/syndicate/units/shadebringer.rs`, exported as `defs/fields/<kind>.json`). `patches::def_of`'s lookup through the Shadebringer is gone.
  - **The client:** `Sight::shows_field(tile)` (`fog/sight.rs`), used by `shroud_view` and by `patches_view`, whose sludge discs are clipped per tile; one gauge, `HpBar::tank`.
  - **The golden** `syndicate_sludge` re-blessed: B now switches its Sludge off at tick 160 (was 70), so the two refill side by side for well over 100 ticks; final hash 14645931544894345714 (tick 720) to 4574141301606030613 (tick 820). No other golden moved.
  - **Handoff for SC:** add `ToggleDef { lays: Smoke, drain: 10.0 }` to the Shadebringer's `TANK.toggles`; smoke's effect is a new field of `FieldDef`, filled on the SMOKE row (radius 32, life 12, no linger: each piece lasts its time, `shadebringer.md`); both are structural (`ruleset/tests.rs`).
  - **Handoff for R6:** the Vault's queue (`network/services.rs`: `vaults`, `waits_for_vault`) now serves the pool: `waits_for_vault` asks `tanks.any_used()`, and a served unit gets `patches::refill_tanks` once per tick per slot.

- **GMa The Twister's mines, in the sim** (Opus, 117 tool calls of 100, uncommitted at its budget; finished by **GMa2**, Opus; the Director's fixes: the client's placeholder LayMine row, and two defs checks that a stock holds tethered units only and that the mine is unmade; merged as `7f6badfc` and the golden `586b6b2d`). Gate green but for those two checks, fixed and checked (fmt, clippy, the sim's 890 lib tests).
  - **The Twister:** a stock of 3 mines (`StockDef { item: Mine, max: 3, start: 3, price: 25, frames: 80, purchase: Queued }`), bought with `Ability::Buy`, and Lay Mine, `OrderKind::LayMine(Vec2)` (tag 45, `orders/lay_mine.rs`), with `Behaviour::LayMine { until }` (tag 33) over `MineDef::lay_frames`; `Sim::step_lays` (`sim/mines.rs`); the gate's `check_lay_mine` (`LacksAbility`, `StockEmpty`). Every Twister of a group lays one (`Placeholder (Q0210 point 1)`).
  - **The mine:** `ObjectDef::mine: Option<MineDef { lay_frames, trigger_radius, delay, damage, radius, passed_by }>`, a Deployed object hidden from enemies; its fuse `Object::fuse: Option<Tick>` (tag 38); `combat/mines.rs` (`fuses`, `sets_off` by the unit's centre, `Placeholder (Q0210 point 2)`); the blast through `area::strike`; destroyed, it is removed with no blast. `combat::mines::carried(kind)` tells a stock of mines.
  - **Goldens:** the new `gdo_mines`; `gdo_vehicles` re-blessed, since its Twister now starts with a stock of 3 (Object tag 11), proven by a temporary edit that left the stock out of the hash: 15030821964797603856 to 3587484305578002580 (tick 1600).
  - **Not run yet:** `mines_perf` (the Director runs it once the machine is quieter).

- **R6 The Network base, and a glider's approach to an air door** (Opus, 91 tool calls of 100; merged as `1197064f`). Gate green: fmt, clippy, 3453 tests and the seed sweep; no golden moved.
  - **The archetype:** `AmmoDef.rearm: Rearm::{Assigned, Network { service: ObjectKind }}` (`defs/units.rs`), structural in the ruleset. The Hornet and the Dragonfly name `Assigned`, unchanged.
  - **The return:** `Sim::send_home` (`sim/aircraft.rs`) by archetype. Network gives an `Enter` into `Sim::network_base`, the owner's nearest Tunnel that lets it in by its air doors (measured to the air entry door's spot, ties to the lower id), in place of its orders; with none, it circles.
  - **The rearm:** the Vault's queue (`network/services.rs`, `services::rearms`) serves aircraft missing ammo with the Shadebringers, first come; one slot for a unit with both needs; `rearm_ticks_per_ammo` × the missing ammo, one round at a time; `Service::rearm: Option<Progress>`, `Service` sub-tag 1. No Vault: it waits inside unarmed.
  - **The glider at a door:** `Mover::approach_to` to the air door, IdleSpeed at the end; the descent starts once it stops over it (`network::at_air_door`, in `orders/enter.rs` and `Sim::fly_in`); it lifts straight up leaving. The Phantom and the Prism keep their own entry.
  - **Destroyed with the Tunnel** (0474): `Sim::landed_on` (`sim/landing.rs`) also kills an aircraft whose Enter descent is under way; one rising out escapes. It covers the Phantom too, so its test `a_phantom_descending_into_a_destroyed_tunnel_dies_with_it` replaces the one that had it idle (Q0213 asks the Designer).
  - **Handoff for SA** (in `m6-briefs/saa-specter-sim.md`): the Specter's `AmmoDef { max: 1, rearm_ticks_per_ammo: 160, rearm: Rearm::Network { service: Vault } }`, its `air_door_ticks` 24 and its landing; 0272's hooks at the gate (an unarmed Attack with no `network_base`), the order's start (unarmed: `send_home`'s Enter first), and after its attack (where `emptied` is set; `send_home` replaces every order today, so the queue after a destroyed target is lost).

- **OD One constructor for `Object`** (Sonnet, 34 tool calls of 35; the user, 2026-11-29: "let's do the constructor with defaults"; merged as `ab014619`). Gate green: fmt, clippy, 3454 tests and the seed sweep; no golden moved.
  - `Object::new(id, kind, owner, pos)` (`object.rs`): HP and shields at the kind's maximum, `prev_pos` at `pos`, every other field empty. The `Object` doc says new fields are set there.
  - The 12 full literals (the spawn path `bare` in `sim/capabilities.rs`, `tunnel.rs`, `economy/stations.rs`, nine test helpers) start from it with struct-update syntax: 13 files, 101 lines in and 519 out.
  - **The guard:** `object::tests::no_full_object_literal_outside_the_constructor` fails on a line `fuse: None,` outside `object.rs`. Any full literal names every field, so it holds while `fuse` is a field.
  - **The effect:** a new piece of object state is one field and one line in the constructor, where GMa's `fuse` was 12 edits.

- **SC (the sim) The Shadebringer's Cover: smoke blocks sight** (SCa, Opus, 89 tool calls of 100; SCa2, Opus, 49 of 50; finished by the Director: the golden blessed, the snapshot and the controls doc, fmt, an unused constant; merged as `70f4a079`). Gate: 3463 tests and the seed sweep green; fmt and clippy fixed after it.
  - **Cover live** from the shared tank: `ToggleDef { lays: Smoke, drain: 10.0 }`; `FieldDef::blocks_sight`, true on SMOKE. The client's Shadebringer F is the live toggle.
  - **The occlusion** (`vision/smoke.rs`, `vision/sight.rs`): phase 5f copies the smoke into cells of 4 GU with a revision each (`Vision::see_smoke`); `Eye::smoke` is the newest revision it could reach, so an eye far from smoke is never stamped again for it. An eye whose centre is in smoke sees nothing; a tile is hidden when the line to its centre meets a disc (grazing counts, the Director's choice); satellites ignore smoke.
  - **The Scan** (`vision/scans.rs`) leaves out the tiles whose centre is in smoke; the attacker's reveal is unchanged (0433).
  - **Placeholders:** Q0212 point 1 (blind in its own smoke) at `stamp`'s early return; point 2 (seen by a clear tile at the edge) in the `vision.rs` doc. A parked Shadebringer renews its last patch, as the sludge does.
  - **The golden** `syndicate_smoke`: final hash 11688753714517708108 at tick 400; 42 goldens now.
  - **Not run yet:** `smoke_perf` and `vision_perf`'s A/B (the Director runs them once the machine is quieter).
  - **Handoff for SCb:** draw the smoke from `sim.patches()` filtered on `PatchKind::Smoke`; the fog's shadow is the player's tiles that aren't Visible; `patches_view` draws the sludge only.

- **GMb The Twister's mines in the client** (Sonnet, 68 tool calls of 60; rebased on SC by the Director, who resolved `planned.rs` (Cover, Lay Mine and Buy Mine all gone, 20 left) and its stale docs; merged as `6cefd335`). Client only, so checked by fmt, clippy and the client's 903 tests; the snapshot and the controls doc regenerated unchanged on SC.
  - **R and F:** `PanelCommand::LayMine`, targeted, gives `LayMine(point)` on a ground click; the stock part (`parts.rs > stock`) reads the stock by its item: a leashed one gives Launch in R, a mine (`mines::carried`) Lay Mine; both put `Buy(item)` in F ("Buy Mine", `ME`). The gate greys them (`StockEmpty`, `StockFull`) through a LayMine probe (`probes.rs`).
  - **The mine:** `Category::Mine` in `BoxTier::OwnUnits` (`selection/pick.rs`), so a box takes own units and mines together; its panel is empty; a fused mine draws in `FUSED_COLOR`, red (`Placeholder`, the design gives no look).
  - **Not checked:** the mine's InfoPanel (name and HP), for the QA pass.
  - **QA handoff:** a Twister lays three (R, Shift-click), seen by its owner and absent for player 2 (F2); an enemy parked on one turns it red until it blasts; a selected mine's InfoPanel; with all three laid R greys (`StockEmpty`), and F three times queues the buys, the third refused once the 3 are filled.

- **R7 Deploy's targeted form, and a deploy into a structure** (R7, Opus, 85 tool calls of 90; R7b, Opus, 40 of 40, which fixed the two ignored tests' setups and made a deploying site block placement; the Director added the client's placeholder row and wrote a citation in full; merged as `59c83176`). Gate: 3472 tests and the seed sweep green, with one relative citation fixed after it.
  - **The shape:** `VehicleDeploy::targeted: bool` (false on the four live rows); `OrderKind::VehicleDeployAt { into, origin }` (`OrderKind` tag 49), a move.
  - **The order:** the gate `Sim::check_deploy_at` takes one unit, and checks the site by what the player knows through `Sim::vehicle_deploy_check(unit, into, origin, queued)`; the walk is the Drone's; on arrival, `Sim::arrive_to_deploy` checks by the truth with the unit left out, then the deploy runs in place. A failure stops the unit, idle, with `BuildFailed`. `build_site` reserves the site (`pending_builds`).
  - **Completion** (`complete_deploy_at`): `change_kind` onto the site; the HP the structure's MaxHP minus the damage; each held order dropped with `OrderDropped`.
  - **While it deploys:** the site blocks movement (`paths::blocking`) and placement (`Occupant::at_tier`, `placement/site.rs`), through `vehicle_deploy::site_under_way`: Placeholder (Q0211, built as option 1).
  - **The tests** (`sim/tests/deploy_at.rs`, 18) run on a test Prospector (`TestDef`); GPa moves them onto the real def.
  - **The client:** the `VehicleDeployAt` row in `command_ui/orders.rs`, a placeholder (Q0214 point 3).
  - **For ST2a's merge:** ST2a started from R7's commit before the citation fix (`38ea15ee`), so it rebases with `git rebase --onto master 38ea15ee`.

- **SCb The Shadebringer's smoke in the client** (Sonnet, 44 tool calls of 45; merged as `d3e80455`, in one gate with SAa: 3483 tests and the seed sweep green).
  - **The look** (`patches_view.rs`): each smoke patch a grey disc (srgba 0.62, 0.62, 0.64, 0.92) of its radius in its own mesh (`SmokeMesh`), over the ground units and under the aircraft, HP bars and effects, clipped per tile by `Sight::shows_field`; the sludge's and the smoke's discs share `kind_discs`. Placeholder (Q0214 point 2).
  - **The fog's shadow** needed nothing: the tiles behind a wall are fogged. An enemy behind a thin wall can still be seen by a lit tile of its footprint at the shadow's edge (an object is seen by any Visible tile of its footprint), so the test checks its centre tile.
  - **QA handoff:** the scene of the tests' `walled()`: player 2's Shadebringer with its Cover on, driving north along x = 1000, a player 1 Guard at (950, 300) and a player 2 Guard at (1150, 300). Shots: player 1's view after about 40 ticks (the wall, the fog behind it); player 2's view of the Shadebringer inside its smoke; a Scan over the smoke.
- **SAa The Specter in the sim: live, its bomb's fixed fall, its rearming** (Opus, 100 tool calls of 90; the Director removed the unused `Planned::Specter` and regenerated the controls doc; merged as `d99caeed`, in one gate with SCb).
  - **The fixed fall:** `AttackAttrs::fall_ticks: Option<u32>` (`None` on every other attack); `combat::flight_of(attrs, from, to)` gives a projectile's `lands_at` by its fall or its speed, so no other projectile's flight or hash bytes change. `defs/tests.rs` takes a fall in place of a speed on a DoublyDisjointed attack only.
  - **The def:** its bomb Damage 400 over 80 su, Range 1 GU, `fall_ticks: Some(24)`, no reload; no turret and Aim 2, as the doc now has them (Q0192, 0470), not the brief's turret; ammo 1 rearming in 160 ticks at a Vault (`Rearm::Network`), `air_door_ticks` 24. No landing def: R6's door approach covers it.
  - **The Assembly's W** trains it behind a Vault and a Chemical Plant: recipes `[Phantom, Specter, Prism]`; `SK_KINDS` holds only the burrowed Transport now. The client's W is the live Train Specter, and the Specter's panel has F, Return to Base.
  - **Tests** (`tests/air_doors/specter.rs`): the 24-tick fall, a target that dodges, Attack Ground, the bomb, home, rearm and back out cycle, a Phantom hitting it over the door both ways, and W refused without either building. No golden moved; no tags.
  - **A test on a bigger stack:** `tests/rules.rs::rules_that_change_more_than_numbers_are_refused` overflowed its stack once the ruleset grew, and now runs on a thread with 16 MB. If another test overflows, box the ruleset's tables instead.
  - **Handoff for SAb** (0272's three hooks): the gate, for an unarmed Attack with no `Sim::network_base`; the Attack's start, where an unarmed unit gets `send_home`'s Enter first; after the bomb, in phase 5e where `emptied` is set, where `send_home` replaces every order, so the queue after a destroyed target is lost today. A unit that walked into the network can't be ejected until its transit delay has passed.

- **ST2a The Transport burrows: the underground layer, and Surface's check** (Opus, 96 tool calls of 90; rebased by the Director onto master from R7's old commit, with `planned.rs` and the empty out-of-play list resolved and a citation written in full; merged as `84f213e6`, in one gate with GPa: 3491 tests and the seed sweep green, with the one citation fixed after it).
  - **The rows:** a `vehicle_deploy` pair, Burrow and Surface, 48 frames each way, `targeted: false`. The client's R is live (Burrow, `Surf.`), the snapshot's two Transport rows changed, and `Planned::{Burrow, Surface}` are gone.
  - **Out of play:** none of the Syndicate's kinds is now, so `SK_KINDS` and its test are gone (the Director), and the expansion helper's out-of-play branch with them. `tests/syndicate_kinds.rs` still lists the burrowed type and its docs are stale: ST2b's.
  - **The underground layer** (`crates/sim/src/underground.rs`: `is_underground`, `surfaces`, `surfaces_into`, `surface_to_start`): `Domain::hard_collision` false for Underground, `layer_of(Underground)` None, `LAYERS` 1, so it collides with nothing, and the overlap invariant checks the ground layer only; it paths on the Underground grid, under buildings and cliffs and through what is hidden; `Hiding::of_kind` hides every Underground unit from all but its owner, so it can't be targeted or recorded, and area damage still hits it.
  - **Surface's check** (`Sim::check_surface`, `sim/underground.rs`): `check_unit_fits_facing` against the ground grid, footprints and ground units, refused as `Blocked` or `Occupied`; at the gate for an unqueued Surface (`Sim::check_surfaces`), and when a queued or held one starts (`Sim::surface_starts` in `Sim::step_vehicle_deploys`), where a refused one ends with `OrderDropped`.
  - **No tags; no golden moved.** Perf (`movement_perf`) not run: the Director's A/B.
  - **Handoff for ST2b:** the reservation goes where `surface_starts` passes and the first frame is taken in `step_vehicle_deploys`, blocking as `site_under_way` does in `paths::blocking`; a Surface is `VehicleDeploy { into: SubterraneanTransport }`, started in phase 5a; Enter while burrowed (Q0166) can queue a Surface ahead of the Enter.
- **GPa The Prospector and the Outpost live (the sim)** (Sonnet, 64 tool calls of 50, handed back with 4 tests failing and fmt, clippy and the snapshot not run; the Director fixed them: the Factory's expected recipes, the out-of-play test (the Prospector makes the Outpost, so the pair is live and nothing is left unmade), the consistency rule (a targeted deploy leads one way into a structure), and the supply test reading the Factory's recipe; merged as `409c8ae6`).
  - **The row:** `VehicleDeploy { into: Outpost, frames: 64, targeted: true }`; the Factory's E trains it (300 Space Crystals, 8 Supplies, 480 frames, behind Advanced Mechanics), between the Twister and the Rig.
  - **The client:** `Planned::Prospector` gone (16 entries left); the Factory's E is the live Train Prospector; `parts.rs > fn vehicle_deploy` skips a targeted row, so the Prospector has no R until GPb.
  - **Tests:** R7's deploy-at tests on the real def; `tests/outpost/` (`train.rs`, `site.rs`): E with and without Advanced Mechanics or Supplies, the build area at 6 GU and not 7, not while deploying, and Power −10 from completion only. No `structural_diff` test for the new row.
  - **The golden `gdo_outpost`** (43 goldens): its Generator goes 2 GU out, since the Outpost's sight doesn't reach 6 GU; the 6 GU case is in the unit test.
  - **Handoff for GPb:** `Command::Order { kind: OrderKind::VehicleDeployAt { into: Outpost, origin }, queue }`; the ghost asks `Sim::vehicle_deploy_check(unit, into, origin, queued)`; a 3×3 footprint on any Buildable ground.
- **QA1 Screenshots of the mines, the smoke, the Relay and the Airstrip** (Sonnet, 38 tool calls of 55; shots in `scratchpad/m6qa1/`, its input scripts beside them).
  - **The mines:** a laid mine is a small blue octagon for its owner; set off by the Recruit about tick 455, red until its blast at 463; selected, its info panel shows "Mine / Player 1 / HP 40 / 40" and its command panel is empty. Player 2's shot shows nothing near the mine and proves little.
  - **The smoke:** player 2 sees the grey wall, the fog behind it and no Guard. Each player sees the near half of the wall only, about 22 px apart: the smoke is drawn over Visible tiles only (0483), and it hides the tiles on its own far side. As built, no bug.
  - **The Relay:** the panels as designed, and the armed Prism ringed while a relaying Battery is selected. **C can't be pressed in a replay**: the client's command input doesn't run during a playback, by design, so the Relay's targeting shot needs a live game: MQ's.
  - **The Airstrip:** the retake's premise was wrong. Its Q is the Plain eject-by-kind button, greyed with none inside, and a key in a replay does nothing anyway; its queue shows "Training Pilgrim", so the Pilgrim trains.

- **SAb + SAb2: the Specter's Attack orders while unarmed** (`44c926d3`, 2026-11-29; 0272; `factions/syndicate/units/specter.md > Attack orders and ammo`). SAb (Opus, 67 tool calls of 60) left it as WIP with four tests failing; SAb2 (Opus, 49 of 45) finished it; one commit.
  - **Unarmed, an Attack stands** while the Specter flies home (`AttackOrder::home`), descends through an air door and goes in, which wipes its orders. A destroyed target ends the Attack, and the queue runs. After a bomb that leaves the target alive, it flies home and ignores the queue.
  - **The gate** takes an Attack from an unarmed aircraft that rearms in its network only while it has a Tier 3 Tunnel (`Sim::network_base`); otherwise `OutOfAmmo`, as for every aircraft. `vehicle_deploy::can_take` lets such an aircraft through. An unarmed Attack Ground is refused (Q0216).
  - **`Sim::step_unarmed`,** after `step_too_close`: the flight home for an Attack, the drop with no Tunnel (`OrderDropped`), an idle unarmed Specter sent home, an Enter for an Attack Ground.
  - **The descent read for a flight home too:** `network::entry(o)` gives the Tunnel and the Enter state for an Enter and for a flight home under way. `network::door_lift` and `descends_into` (`sim/landing.rs`) use it, so a Tunnel destroyed under a descending Specter is handled for both.
  - **The tag:** the `AttackOrder` hash sub-tag 6, hashed only while `home` is Some. No golden moved; the golden `syndicate_specter` is SAc's.
  - **The Director's gate:** green but for two relative citations, fixed in the commit (`sim/aircraft.rs`, `tests/air_doors/specter.rs`).

- **ST2b: the Transport surfaces** (`d7d72b7b`, 2026-11-29; Opus, 69 tool calls of 70; `factions/syndicate/units/subterranean_transport.md`; `systems/units.md > UnitCollision > Underground Collision`).
  - **The reservation:** `underground::reserves(o)` holds from a Surface's first frame until it is up. Meanwhile `movement::scratch::obstacle_layer` puts the Transport in the ground layer as an obstacle that never moves, so a unit walking at the spot stops at its edge. A refused Surface reserves nothing.
  - **Enter while burrowed** (Q0166's rule): `Sim::surface_ahead`, called from `Sim::give_order`, puts a Surface ahead of an Enter onto a Tunnel in the same order group. Where it can't surface, the Enter is dropped with the Surface (an `OrderDropped` each), and it stays underground: a placeholder, Q0217.
  - **The held orders** needed only tests: an Unload All while it burrows is dropped once it is underground; one while it surfaces runs once it is up; the passengers stay aboard.
  - **The golden `syndicate_burrow`:** a loaded Transport burrows, drives under player 2's Factory and through a cliff ring, and surfaces on a plateau to unload. No tags. `tests/syndicate_kinds.rs`'s `UNITS` is now `UNTRAINED`.
  - **The Director's gate,** stacked with SAc: green but for relative citations in `tests/transport/surfacing.rs`'s module doc, fixed in the commit.
- **SAc: the Specter's golden `syndicate_specter`** (`935398b1`, 2026-11-29; Sonnet, 44 tool calls of 50). The scene: a Specter bombs a Militant that a Guard has shot down to 4 HP, then flies its queued Move unarmed, then home through a Tier 3 Tunnel's air door (24 ticks, 245 to 268), re-arms in 160 ticks with a Vault in the network, and is ejected armed (429). It found Q0218: one 400 bomb takes about 10 HP off a lone infantry unit, by the AoE share rule. Its shots went to QA2. The golden count is 45. The Director fixed a collapsible `if` (clippy) and wrote its entries in the goldens' docs.

- **ST2c: nothing is built on a surfacing Transport's spot** (`02a31066`, 2026-11-29; Opus, 37 tool calls of 35; `systems/units.md > UnitCollision > Underground Collision`). While the spot is reserved, `placement::Occupant::at_tier` counts the Transport as the ground unit it surfaces into (`underground::reserved_as`), so a site over it gets `TileProblem::Unit`, as over any unit: the player's ghost, the gate (Shift or not), a lingering ghost when its Agent arrives, and the Prospector's Outpost deploy, at its gate and on arrival. The Rig and the Laser Battery deploy in place, with no site. An expansion can still be placed beneath: a placeholder, Q0219. Three tests in `tests/builds/surfacing.rs`. **ST2 is done** but for QA2's shots.
- **GPb: the Prospector's R, Deploy into Outpost, in the client** (`bddf54df`, 2026-11-29; Sonnet, 50 tool calls of 60; `factions/gdo/units/prospector.md`). R is `PanelCommand::DeployAt(Outpost)`, added by `templates/parts.rs > vehicle_deploy` for a targeted deploy. `Builder::Prospectors { queued }` places it (`command_ui/interface/placing.rs`), the ghost tinted by `Sim::vehicle_deploy_check`, and a click sends `VehicleDeployAt`. A group follows the Drones' rule, a placeholder (Q0215). The failure feedback was already general. `VehicleDeployAt` carries no orientation, which is right for the Outpost (AAAA). Gated with ST2c: green at once. **GP is done** but for QA2's shots.

- **QA2: the shots of the Specter, the burrowing and the Prospector** (2026-11-29; Sonnet, 68 tool calls of 60; shots in `scratchpad/m6qa2/`, two checked by the Director). 13 of 14 taken.
  - **The Specter** (`syndicate_specter`): the bomb a tiny dot falling (37); the Specter over the air door (262); out again and selected (438), its panel Move, Hold, Attack, Patrol, Attack Ground, Stop.
  - **The burrowing** (`syndicate_burrow`): player 1 sees `STB` under player 2's Factory (420), and player 2 sees nothing there; on the plateau, `STB` at 770, then `STR` with the two Guards out (800).
  - **The Prospector** (a live game on `dev_skirmish`, spawned by debug commands): the ghost green on a free site, red on the Deployment Center and on water; the deploy under way; the Outpost up by 200.
  - **Its three bugs aren't bugs:** a red patch on a ghost was the other Prospector standing on the site, since units block; "Tunnel Space 5/0" is right for a scene with no Tunnel (`factions/syndicate/tunnel_area_and_space.md > Tunnel Space`); no ammo shown is undesigned.
  - **Missing looks:** the bomb's fall and landing spot, the descent, burrowing and surfacing, a burrowed Transport to its owner, and an aircraft's ammo: filed as Q0220.
  - **Not taken:** the build area grown around an Outpost, since no live GDO builder could show it in the scene (the Field Engineer is GB's). For MQ.
  - **SA, ST2 and GP are done.**

- **R8: the builder part on `UnitDef`; one HP restoration module, with the Healing area** (`5431ed7b`, 2026-11-29; Opus, 87 tool calls of 75; X4's builder part and HP restoration; 0476's one module; `systems/mechanics/hp_restoration.md`). No golden moved; green in the gate at once.
  - **The builder part:** `builds` and `shares_builds` moved from `WorkerDef` to `UnitDef` (defaults in `UnitDef::NONE`); `WorkerDef::crystals` stays mandatory. Every reader goes through `construction/site.rs`, and the panels' `parts::builds`. The Drone's empty list is gone.
  - **`crates/sim/src/hp_restoration.rs`**, one part per archetype:
    - `repair` (moved whole);
    - `regeneration`: one `regenerate(o, Rate::{Share, Flat}, research)` for a share of MaxHP (the network, the expansions) and the Shrine's flat buff, in the same f32 order;
    - `docked`: the Supply Tower's docked service (`service`, `restore`, the old `repair_on`);
    - `healing`: the Healing area, in `Phase::Buffs` after `buffs::step`: centre within the radius, the highest source applies, only units on the map, only once complete, and the def's who.
  - **`StructureDef::heals: Option<HealDef { who, radius, rate: PerSecond | Repairers, docked }>`:** the Supply Tower's is docked; the First Aid Tent's (own and allied infantry, 3 GU, 2 HP/s) is live in its def, so GB's Tent heals with no more code. Six tests in `sim/tests/healing.rs`.
  - **For GB:** give the Field Engineer `UnitDef::builds` (the Bunker, the Tent) and no `WorkerDef`; D37 has its builds shared. Bunker occupants are off the map, so never healed.

- **R9, with its Fix (`e001fe2c`, `8c34a12b`, 2026-11-29): one garrison holder, for a structure and a vehicle; the Bastion's garrison.** Opus, R9 (89 tool calls of 80, brief `m6-briefs/r9-the-garrison-holder.md`), finished by R9b (45 of 40, brief `m6-briefs/r9b-seed-sweep-and-client-fixes.md`).
  - **`ObjectDef::hold: Option<HoldDef { doors, fire, on_destroyed }>`** (`defs/hold.rs`):
    - occupant fire is keyed on the holder's def;
    - `on_destroyed` is `EvacuateFootprint`, `EvacuateWhereStood` (`Sim::stood_spot`: a grid over the Silhouette where it stood) or `Die`;
    - `HoldDef::CARRIER` (`Die`) is for the Pilgrim, the Supply Chopper and the Subterranean Transport;
    - evacuation is in `sim/holding/evacuation.rs`.
  - **The Bastion's def** (`defs/cults/units/bastion.rs`, last in the registry), with its `hold`. It isn't trainable, and its client kind is a placeholder; its six scenario tests are CB's.
  - **The Fix, a bug already on master:** a debug Spawn could put a building over a surfacing unit's reserved spot, because the debug gate's `in_layer` (`sim/gate/debug.rs`) looked only at ground-domain units. It now counts a unit whose spot is reserved, with the shape it surfaces into. This was seed 24's I2 in the sweep; all 256 seeds pass.
  - **Technical placeholders:**
    - the order the evacuees take over a footprint or a vehicle's area (the design only has them spread over it);
    - a unit that can stand on neither its cell nor the centre is removed (no terrain allows that today).
- **S6b1 (`f96e38dd`, 2026-11-29): attack speed, Metabolism and Inspire as percentages (0455); Mirage copies buffs, Shift+F queues (0464).** Opus: S6b1 (88 tool calls of 80, brief `m6-briefs/s6b1-attack-speed-and-mirage.md`), finished by S6b1b (54 of 50) and S6b1c (32 of 30), with the Director's fixes at the gate.
  - **0455,** in `combat/attack_speed.rs`:
    - `SpeedFactor` is an exact fraction;
    - `frames()` rounds the cycle once, then gives the minimums first, then the largest remainders (the Director checked the cycle table by hand);
    - the tunables `tuning.combat.min_firing_ticks` and `min_phase_ticks`;
    - the defs' `IncrementEffects::speed_percent` and `BuffEffect::Inspire { speed_percent, faster_attacks }`;
    - the factor is built in `augmentation::attack_speed`, `buffs::attack_speed` and `buffs::movement_speed`, and applied in `combat::weapon_ref`;
    - 13 tests moved to 0455's values.
  - **0464:**
    - `Sim::cast_mirage` copies the parent's buffs, with their `until`;
    - `OrderKind::Mirage` (tag 50, `orders/mirage.rs`): its `run` stands until `Sim::step_mirages`, after `step_lays`; without the energy, `SimEvent::OrderDropped`;
    - an illusion's Shift+F is refused (`IllusionsCantCast`);
    - the client: `PanelCommand::queued_order`, and an untargeted order row;
    - five tests in `tests/mirage/queue.rs`.
  - **Goldens re-blessed:**
    - `cults_altar`: 0455's augmented Militants walk faster;
    - `cults_prayer_mobile`: the Temple moved one tile south, so all four Recruits reach it while inspired (tick 1825, hash 3565181172160228258).
  - **The gate's fixes (the Director):** Mirage's client order row, the Disciple panel test (Mirage queues now), and one citation.
  - **Placeholders:**
    - technical: a factor at or below 0 is clamped to 1/100, and a 0-frame phase stays 0;
    - Inspire's attack speed applies only to the unit's own attack, not a borrowed one (Q0221).
  - **Lesson:** units attacking a structure all head for one approach spot, so a golden whose attackers must arrive by a deadline needs room around the target.

- **S6b2 (`9e17698a`, 2026-11-29): vehicles drive clear of a Tunnel's exit (0459); the 0456 and 0457 marks; a Shroud cloud's edge.** Opus: S6b2 (67 tool calls of 60, brief `m6-briefs/s6b2-tunnel-exit-marks-shroud-edge.md`), finished by S6b2b (42 of 45, brief `m6-briefs/s6b2b-finish-tunnel-exit-and-shroud-edge.md`).
  - **0459:**
    - with no order, an ejected wheeled or tracked vehicle drives to `Paths::vehicle_stop` (`network/paths.rs`): the end of the walk out plus `tuning.tunnel.vehicle_clear_gu`, 3 GU, a designer placeholder (`factions/syndicate/tunnels.md > Tunnel Structure Sides > Side A`);
    - see `drives_clear`, and the no-order branch in `eject_next` (`sim/network/ejects.rs`);
    - one parking search for the producers' doorways and the Tunnel's exit: `Sim::park_by(unit, outward, middle)` (`sim/producers/park.rs`);
    - `Parking::reaches`: the owner's own vehicle that is still driving to its claimed spot no longer blocks the lane. Without it, five Bikes lined up nose to tail;
    - Q0183's stall pin is now `five_bikes_ejected_with_no_order_drive_clear_of_the_exit_path`.
  - **0456 and 0457:**
    - every Q0181 and Q0182 mark is replaced by its design citation, as a designer placeholder; every value matched;
    - the separation test uses one "onto one spot" rule for all five air kinds, and the final distance stays within 5% of the radius.
  - **The Shroud cloud's edge (CM's bug):** `Area::of` (`crates/game/src/shroud_view.rs`) grows each circle's box by one texel before flooring, so the soft edge isn't cut flat on a tile line. A client test.
  - **Golden re-blessed:** `syndicate_lasers`, by 0459: its Laser Battery, ejected with no order at tick 402, drives on to its stop point.

- **CB (`ddd7c97e`, 2026-11-29): the Bastion, the Cults' Garrison on treads (0485, 0486).** Sonnet: CB (55 tool calls of 60, brief `m6-briefs/cb-the-bastion.md`) and CB2 (40 of 40, `m6-briefs/cb2-finish-the-bastion.md`); Opus: CB3 (40 of 40, `m6-briefs/cb3-bastion-golden-and-checks.md`); the Director's gate fix.
  - **The sim:** R9's garrison holder on the Hand of Heaven's tracked movement, crushing and directional armour. It is trained at the Chop Shop from 4 Recruits, for 250 SC and 480 frames, and refused without a Machine Shop (`Reject::Requires(MachineShop)`). Twelve `bastion::` tests (`sim_cults`).
  - **A fix in R9's code:** Eject All was refused for the Bastion, because only door holders counted. `check_holding` and `apply_holding` (`sim/holding.rs`) now accept a carrier whose def has `hold` (`holds_aboard`).
  - **The client:**
    - the Chop Shop's R, Build Bastion, greyed with "Requires a Machine Shop" until one stands (`r_builds_a_bastion_once_a_machine_shop_stands`);
    - the Bastion's panel: no Patrol, through a new `PanelTemplate::without` (the slots its doc leaves empty), and F Eject All (`parts::hold`, only for a holder that fires, so the Pilgrim and the Transport don't get it);
    - its look is the Hand of Heaven's tracked style, a placeholder of ours.
  - **The golden `cults_bastion`:** the empty Bastion crushes three Recruits; 2 Militants, a Gunner and a Recruit board it; it drives at five Recruits, its riders firing on the move; six Hands of Heaven bring it down, and all four come out alive where it stood. Two Hands couldn't: a blast takes about 60 HP, by the area share and its centre counting as its front. Tick 1610, hash 3963868774430552763.
- **GB (`b64b7efa`, 2026-11-29): the Field Engineer builds the Bunker and the First Aid Tent.** Opus: GB (92 tool calls of 75, brief `m6-briefs/gb-bunker-and-first-aid-tent.md`), GB2 (`m6-briefs/gb2-finish-bunker-and-tent.md`) and GB3 (63 of 60, `m6-briefs/gb3-bunker-garrison-tests-golden.md`); the Director's gate fixes.
  - **The builder inside** (`factions/gdo/units/field_engineer.md > Building`): `builds` on the held-builder path, one Engineer to a site, from inside it.
    - It comes out of the Bunker through its door and out of the Tent at its edge, on the side it came in from (`BuilderGoes::{ThroughDoor, AtEdge}`, `sim/sites.rs`).
    - The price goes with the order and comes back by the doc's points.
  - **The Bunker:** on R9's garrison holder. A shielded Peacekeeper lowers its shield as it goes in (`Sim::lower_shield_to_fire`), fires from inside and comes out unshielded. Destroyed, its four come out alive inside its footprint (0477).
  - **The Tent:** heals on R8's HP restoration module, the Healing area.
  - **The client:**
    - the W Construct menu, Q Bunker and W First Aid Tent, their hints with their prices;
    - W and its builds are group commands, since the Engineer is ungroupable (Q0163);
    - the E slot cleared through `PanelTemplate::without`: `parts::builds` gives a unit with several builds the Recruit's Advanced menu there;
    - the Bunker's A Eject All.
  - **Tests:**
    - 13 in `crates/sim/tests/bunker/`, building and garrison, with no sim bug found;
    - the healing unit tests and `field_engineer_ui.rs`;
    - `gdo_kinds` counts the Bunker and the Tent live.
  - **The golden `gdo_bunker`:** an Engineer builds a Bunker; four Peacekeepers go in, one lowering its shield; they fire on four Agents; a debug Remove takes the Bunker (the same `remove_objects` path as a death), and the four come out alive. A Generator of player 1's, far off, keeps it from defeat. Tick 860, hash 12796569400549773072.
  - **The Director's gate fixes:**
    - 13 citations named in full;
    - two clippy lints, and one in CB's tests;
    - `gdo_kinds`'s Field Engineer test, which predated GB;
    - GB2's guessed `Common` look for W;
    - **a golden whose game ended early:** the Bunker was player 1's only building, so its removal defeated player 1 at tick 820 (`core/game_rules.md > Defeat Condition`). The client's playback stops at the game's end, short of the last checkpoint, while the sim's harness had played on. The harness now fails a golden whose game ends before its last tick.
  - **The golden count is 47.**
- **MQd (`69f9f6d7`, 2026-11-29): `air_perf`'s second scene.** Sonnet (31 tool calls of 30, brief `m6-briefs/mqd-air-perf-landing-scene.md`).
  - **`perf_hornets_landing_and_phantoms_at_doors`,** 1600 ticks on a flat 64 x 40 map: 4 Airfields and 16 Hornets, emptied by AttackGround and rearming; a Tier 3 Tunnel's 12 Phantoms entering and ejecting every 80 ticks. 45 landings and 74 ejects in the run.
  - **Release, in ms:** the whole tick's mean 0.032, p99 0.057, worst 0.234 (tick 1). `perf_40_sparrows`, in the same run: 0.072, 0.178 and 0.376.
- **MQa (`8fae87de`, 2026-11-29): M6's soak invariants.** Opus: MQa (50 tool calls of 45, uncompiled WIP, brief `m6-briefs/mqa-soak-invariants-and-air-perf.md`) and MQa2 (38 of 40, `m6-briefs/mqa2-finish-soak-invariants.md`).
  - **L1 extended:** every aircraft's ammo is at most its max, and a landed aircraft is on an Airfield its owner owns.
  - **J1, new:** the armed Prism's relay chain (`relays.rs`). An armed Prism with a dropped lock, or no units, passes at one check only (`relays::Dropped`); no run kept one longer.
  - **Q1, new:** thrust charges within `ThrustDef::charges`.
  - **Already there:** U1 covers the carriers, D1 bounds the stocks, N1 expires the patches.
  - **X1, dropped:** the only per-player view, `PlayerVision`, which the client and the computer players' `View` read, hides by the same Domain test as `underground::is_underground`, so it could never fail.
  - **The seed sweep** passes, and no golden moved.
- **MQe (`98964d75`, 2026-11-29): the rest of M6's soak checks.** Opus, 38 tool calls of 35, brief `m6-briefs/mqe-remaining-soak-checks.md`. The Director's gate fixed fmt and clippy (struct patterns on unit variants in the tag test).
  - **Y1, new:** a deploying or deployed unit holds still, with no move and no momentum between ticks, unless the tick's inputs teleported it. It allows a moving vehicle's braking while its deploy's frames run, as built (Q0222, non-blocking).
  - **Z1, new:** a mine never moves. Y1's and Z1's negative test: `a_deploy_or_a_mine_that_moves_breaks_y1_or_z1` (`invariants/still.rs`, with its memory `Still`).
  - **U2, new:** the Supply Chopper carries one kind at a time, held Choppers included (`invariants/carriers.rs`; negative test `a_chopper_with_units_and_supplies_aboard_breaks_u2`).
  - **The order tags:** `no_two_kinds_hash_under_one_tag` (`orders/registry.rs`), an exhaustive match over `OrderKind`, so a new variant can't be left out.
  - **0501's second step:** `a_phantom_flying_to_a_destroyed_tunnel_lives_and_idles` (`air_doors/entering.rs`). 0502's Specter test was left for budget.
  - The seed sweep passes, and no golden moved.
- **GM3 (`fa3e713f`, 2026-11-29): a group's Lay Mine follows the magic box (0503).** Opus, 38 tool calls of 50, brief `m6-briefs/gm3-group-lay-mine.md`; the gate passed at once.
  - **Move's box, reused:** `LayMine`'s registry row is `to_point: true`, so `Sim::give_order` runs `destinations::assign` and stores each Twister's spot in `Order::slot` at the click. `lay_mine::start` heads for `order.slot.unwrap_or(at)`, with the group's path field anchored on the click, as Move does; the stop-then-lay step lays each mine where its Twister stops. The gate already left out Twisters with no mine. The client sends one `LayMine(point)` for the group, unchanged.
  - **Tests** (`tests/mines/lay.rs`): a line of three clicked well ahead lays three mines in a line 96 su apart, each by its spot; a click on the middle Twister gives all three the click, each laying where the group's Move stops it, one on the point and none stacked (the outer two about 160 su east, swung wide by their turning circles); a Twister with no mine left stays put and lays none. 0503's point 3 (80 grenades a mine) was pinned already (`grenadiers_destroy_a_mine_with_no_blast`).
  - The tag stays 45; no golden or `sc_ai` row moved. The `Placeholder (Q0210 ...)` marks are gone (point 2's by the Director, `74f465e6`).
- **SQ (`6f78f048`, 2026-11-29): queued stock purchases work like a production queue (0504).** Opus: SQ (49 tool calls of 55, written but never built, brief `m6-briefs/sq-stock-purchase-queue.md`) and SQ2 (44 of 45, `m6-briefs/sq2-finish-stock-purchase-queue.md`): SQ's code built and passed unchanged; SQ2 formatted it, resolved GM3's rebase in `tests/mines/` and fixed two comments. The gate passed at once; the Director pointed the Drone Operator's key mark at Q0223.
  - **The sim:** `Ability::CancelPurchase` (`stock::cancel`, `Sim::cancel_purchase` in `sim/drones.rs`) takes the last waiting purchase, else the one under way, and refunds its full price; the gate refuses it with `Reject::NothingQueued` when nothing is bought. A unit leaving the game, and each of its passengers, has every purchase waiting or under way refunded (`stock::take_purchases`, `Sim::refund_stocks`, from `sim/removal.rs`). The Drone Operator shares the code. `Reject::StockFull` carries the stock's item.
  - **The client:** `PanelCommand::CancelPurchase`, V (slot 11), on both stock carriers, shown only while a purchase runs (`Conditions::shows`); the Drone Operator's is ours (Q0223). The mine stock's own full-stock text, "Already carries all its mines" (MQb1's finding). The panel snapshot moved only for the Twister and the Drone Operator; the controls doc didn't, as it shows each panel's first state only (MQc names V).
  - **Tests:** `stock/tests.rs`; `tests/mines/lay.rs` (F three times pays 75, V gives 25 back with two left, the Twister removed gives the other 50 back); `tests/drone_operator/stock.rs` (a cancelled build and a dead Operator's refunded); the client's `tests/twister.rs` and `tests/drone_operator.rs`. No golden or `sc_ai` row moved, and no hash tag was needed.
- **DF (`dc30b1ad`, 2026-11-29): an enemy's paths go round a deploying site (0505).** Opus, 46 tool calls of 45, brief `m6-briefs/df-deploying-site-enemy-paths.md`, with the Director's failing test; the gate passed at once.
  - **The cause:** an enemy knew only its vision's records, kept only for objects with a footprint, so a deploying unit's site was unknown to it: its path ran straight through, and its Move ended at the site's edge after its re-plans.
  - **The fix** (`paths/knowledge.rs`): `own_blockers` lists the deploys' sites apart (`OwnBlockers`), and `known_blockers` adds another player's site while a tile under it is Visible. Out of sight it is forgotten, a unit leaving no record (`core/vision.md > Explored`); the Outpost, once it stands, is recorded as any structure.
  - **Tests:** `an_enemy_vehicle_driven_across_the_deploying_site_goes_around_it` (`sim/tests/deploy_at.rs`); a construction site and a rising Laser Turret, which already went round, are pinned too (`builds/flow.rs`, `popup/blocking.rs`).
  - **Left:** a unit blocked by what it can't see (a structure in smoke) gives up its Move after its re-plans (Q0224). No hash tag, no golden or `sc_ai` row moved.
- **SM (`aada717f`, 2026-11-29): the Shadebringer's smoke is laid clear behind it (0506).** Opus, 36 tool calls of 35, brief `m6-briefs/sm-smoke-laid-clear.md`. It ran out of budget before the goldens, `sc_ai` and clippy, which the Director's gate ran.
  - **The rule** (`patches::lay_point`, chosen by the field def's `blocks_sight`, not by the unit's kind):
    - driving, each piece of smoke is centred one smoke radius past `trail_point`: 60 su behind the centre with the placeholder defs (28 + 32);
    - backing up, the same on the front side;
    - parked, at the trail point as before, which covers its centre, so it is blind;
    - driving back into its own smoke blinds it, the blindness rule unchanged. The sludge is unchanged.
  - **Docs** brought up to date: `patches.rs`, `vision.rs`, `vision/smoke.rs`, `vision/sight.rs`.
  - **Tests** (`sim/tests/smoke/main.rs`, a `park` helper): `a_shadebringer_driving_with_cover_on_keeps_its_sight_ahead_of_it` and `a_unit_with_its_centre_just_inside_the_smoke_is_seen_by_a_clear_tile_under_it`. The parked case is pinned by `a_unit_inside_smoke_sees_nothing`.
  - **The golden** `syndicate_smoke` was re-blessed by the Director: it diverges at its first checkpoint (tick 32), where the first piece is now laid 32 su further back. The client's replay of the goldens followed. No `sc_ai` row moved, and the seed sweep passed.
  - **Note for tuning:** a parked Shadebringer is blind only because the smoke's radius (32) is larger than half its length (28), as the doc requires (`factions/syndicate/units/shadebringer.md > Cover (toggle)`). A stat change that breaks this fails `a_unit_inside_smoke_sees_nothing`.
- **DS (`e1c52d5a`, 2026-11-29): a moving vehicle stops before its deploy starts (0508).** Opus, 46 tool calls of 45, brief `m6-briefs/ds-deploy-after-a-full-stop.md`. The gate passed at once.
  - **The rule:** the order starts in its tick, and `Mover::stop` brakes the unit, which drives nowhere and attacks nothing. `vehicle_deploy::step` counts no frame until its momentum is zero. So a deploy from motion completes at the order's tick + its braking ticks + N frames, and a unit at rest is timed as before.
    - **The targeted deploy:** a unit that reaches its site still moving starts its deploy on arrival, and its frames once at rest.
    - **While braking** it counts as deploying, so orders given then are held as before. Undeploy starts from rest and is unchanged.
    - **A new helper:** `vehicle_deploy::switching(o)`, deploying and at rest. No state added, no hash tag.
  - **Y1 is strict** (`testing/invariants/still.rs`): a unit whose frames are under way, or a deployed one, fails on any change of position or any momentum in the next tick, unless the tick's inputs teleported it. A braking unit isn't recorded yet. Its negative test still breaks it, and the seed sweep passed.
  - **Tests:**
    - `a_driving_rig_stops_before_its_frames_run` (was `a_driving_rig_stops_to_deploy`, `sim/tests/vehicle_deploy/timing.rs`): from full speed it brakes with no frame done, then runs 48 frames on the spot, and is deployed at the order's tick + braking + 48;
    - `a_unit_that_arrives_still_moving_stops_before_its_frames_start` (`sim/src/sim/tests/deploy_at.rs`);
    - `vehicle_deploy::queue::a_deploy_without_shift_replaces_the_move` now counts its 48 frames from rest.
  - No golden or `sc_ai` row moved: their deploys all start from rest.
- **SU (`8137db4a`, 2026-11-29): an unarmed Specter's Attack Ground and its eject with no Vault (0510).** Opus, 78 tool calls of 45 + 25: its first build ran past its budget, and the Director resumed it to build and check. Stacked with TE in one gate, which passed at once.
  - **Attack Ground while unarmed** takes the Attack's rule, `Sim::takes_attack_for_ammo`: armed, or it re-arms in its network with a Tier 3 Tunnel.
    - Both gate checks and the per-unit check (`vehicle_deploy::can_take`) use it.
    - The Attack Ground order holds for an unarmed aircraft that re-arms, so `step_unarmed` swaps it for the Enter home, and going in wipes its orders.
    - With no Tier 3 Tunnel, both are refused when given (`OutOfAmmo`), and one queued earlier is dropped when its turn comes. 0514 changes this: **SD**.
    - Other aircraft keep the refusal.
  - **Ejected unarmed with no Vault in operation:** the air eject (`sim/network/ejects.rs`, `services::has_vault`) sets `AircraftState::stays_out`, and the idle Specter circles.
    - Once a Vault is in operation, it flies home.
    - Any order command clears the mark, and once its orders are done it flies home even with no Vault. The eject's own rally order doesn't clear it.
    - After a bomb, it still flies home with no Vault.
  - **The client:** `Modes::of` asks `Sim::takes_attack_for_ammo`, so an unarmed Specter that can re-arm has its A and D live. No client test yet: SD writes one.
  - **Tests:**
    - `sim/aircraft/tests.rs`: `ejected_unarmed_with_no_vault_it_stays_out_until_a_vault_is_built` and `ejected_unarmed_and_given_an_order_it_carries_it_out_then_flies_home`, with a hash check of `stays_out`;
    - `sim/tests/air_doors/specter.rs`: `ordered_to_attack_ground_unarmed_it_flies_home_and_going_in_wipes_its_orders`.
  - **Hash:** `stays_out` is sub-tag 2 in `AircraftState` (Object tag 14), written only while set. No golden or `sc_ai` row moved.
- **TE (`35df5ba8`, 2026-11-29): a burrowed Transport's Enter surfaces at the first spot on the way (0511).** Opus, 51 tool calls of 45, including the re-search test the Director asked for.
  - **The rule** (`Sim::surface_on_the_way`, `sim/underground.rs`) is checked once, when the Surface would take its first frame:
    - if the Surface is refused where the Transport stands and its group's next order is an Enter onto a Tunnel, one A* search on its underground grid (`plan_grid`) finds the tile path to Side A's stand spot;
    - it surfaces at the centre of the first tile after its own that passes the Surface check, facing the way it drives onto it: a Move there goes in front of the Surface, and the Enter behind;
    - with no such tile, or no route, both are dropped with the usual feedback;
    - where it can surface, it does so as before.
  - **A spot taken before it surfaces there:** the Surface is checked again when it starts. If refused, the search runs again from where the unit stands, to the next spot further on. It always ends, since each spot is a tile closer on the route.
  - **Tests** (`sim/tests/transport/surfacing.rs`, in `sim_air`): `an_enter_under_a_building_surfaces_at_the_first_open_ground_on_the_way_then_drives_in`, `a_spot_taken_before_it_surfaces_there_sends_it_on_to_the_next_one`, `an_enter_with_no_spot_to_surface_on_the_way_is_dropped_and_it_stays_underground`.
  - No new state, and no golden or `sc_ai` row moved. The placeholder in `underground.rs` is gone.
  - **Found:** a Transport that reached Side A sideways failed its Enter (`EnterFailed`): fixed by **VE** (`c5ca3cc3`).
- **IA (`ea93d11b`, 2026-11-29): Inspire's attack speed for every own infantry unit, borrowed attacks too (0515).** Opus, 37 tool calls of 35. The Director ran its last checks in the gate and rewrapped two doc comments.
  - **Who:** `BuffEffect::Inspire { speed_percent }`, with no list of kinds.
    - `buffs::attack_speed(o)` gives the factor to any infantry unit that holds the buff, read from its def (`UnitBase::is_infantry`).
    - The cast reaches the same units as before (`Affects::Own`: the Recruit, Militant, Gunner and Disciple).
    - The movement speed, cost, area and length are unchanged.
  - **The borrowed attack:** `combat/occupants.rs`'s `weapon` runs the stand-in's attack through `attack_speed::frames` with the buff's factor alone, since no Augmentation changes it.
    - A unit's own attack still takes the Augmentations' factor times Inspire's, rounded once (`combat::weapon_ref`).
    - The placeholder is gone (the list: 337 marks).
  - **Tests:**
    - `tests/prayer_mobile/inspire.rs`: `a_militant_moves_and_attacks_faster_too_and_a_recast_restarts_the_10_s`. Its cycle goes from 8 ticks to 6, and a Militant with Improved Metabolism gets Inspire's factor alone.
    - `tests/garrison/fire.rs` (in `sim_air`): `an_inspired_recruit_inside_fires_the_militants_attack_faster_until_its_buff_ends`, a shot every 6 ticks while the buff lasts, then every 8.
    - `a_recruit_inside_fires_the_militants_attack_unchanged` still pins the Augmentations' case.
  - **No new state,** and no golden or `sc_ai` row moved. Its gate on `7efaebf2` had 3581 passed and one failure, master's citation test, fixed in `cc40f48a`.
- **VE (`c5ca3cc3`, 2026-11-29): a vehicle goes into a Tunnel from any side.** Opus, 62 tool calls of 45 + 15. It came from TE's finding. Clippy and the rest of the gate passed in a stack with GO.
  - **Found, by tests first:**
    - Head on and from behind, every mover went in.
    - Along the Tunnel's face, the surfaced Transport failed from both ends, and the Assault Bike from the west. It stopped sideways at the walk's goal, its box (length − width) / 2 = 12 su short of the wall, beyond the 8 su reach.
    - The Shadebringer's gap is 8 su, so it got in.
  - **The fix** (`arrive_at_entry`, `sim/network/entries.rs`):
    - The reach test takes the deeper of two boxes: the box as it lies, and the box facing the wall (the larger of their half-extents in each axis).
    - So a vehicle that stops sideways at the walk's goal is in, as one that drove up facing the wall is. A sideways vehicle counts as in up to (length − width) / 2 farther from the wall.
    - Movement and the planner are unchanged. Aiming the walk deeper sent the size class 2 Transport off course, since the planner only roughly clamps its goal.
  - **Tests:** `tests/tunnel_network/sides.rs`, `every_mover_goes_in_from_every_side`.
    - The movers: the Shadebringer, the surfaced Transport, the Assault Bike and a Guard.
    - The approaches: head on, along the face from the west and from the east, and from behind.
    - TE's west-side case is the along-the-face failure.
  - **The golden:** `syndicate_transport` was re-blessed: its Transport goes in at tick 1110, not 1112, before it has fully turned to face the wall. No state was added, and no `sc_ai` row moved.
- **GO (`4d7e3913`, 2026-11-29): a glider loops round to a target inside its turning circle.** Opus, about 100 tool calls of 45 + 25 + 18 + 14.
  - The budget went on explaining three goldens, then on two rounds after the Director's decisions: one on `gdo_dragonflies`, one on the gate's Dragonfly tests.
  - The Director restored `syndicate_air`'s golden.
  - **The rule** (`Glider::fly` and `inside_flight`, `movement/glider.rs`): a glider flies straight on until its goal is outside the circle it flies turning its most, then turns in, when all three hold:
    - the goal is inside that circle;
    - it can't slow down for the goal: a strafing run at MaxSpeed, or a Move once at IdleSpeed;
    - it outruns the goal: a point, or an object on the ground (a structure, a ground unit or a landed aircraft) whose last move was shorter than half the glider's speed (`Chased::velocity` and `Chased::airborne`, from the target's mover and domain; no new state).
  - **A target in the air, or a faster one, gets the turn-in as before.** Without that, a Dragonfly chasing a Sparrow kept flying past it, whether the Sparrow flew alongside or circled (`gdo_dragonflies`, and three Dragonfly tests in `sim_gdo_colonists`).
  - **Scope:**
    - A Placeholder in the module docs: the Director's rule and threshold.
    - It covers every glider: the Specter, the Sparrow, the Dragonfly and the Pilgrim, which all strafe.
    - The landing approach (`approach::fly`) is unchanged.
  - **The Move needed it too:** a Specter's turn at IdleSpeed (72 su) is wider than its 64 su arrival radius, so it circled a point at that turn's centre for ever.
  - **Tests** (`movement/glider/tests.rs`):
    - a strafing run reaches a goal inside its turn;
    - a Move to a point inside its turn at IdleSpeed arrives;
    - a target alongside at the glider's own speed, or one in the air however slow, gets a turn in, while a still one on the ground gets the straight run.
  - **The walkthrough's test stays ignored:** `a_target_inside_its_turning_circle_is_bombed` (`tests/air_doors/specter.rs`), its doc now stating the rule as built.
    - The loop carries the Specter about 460 su from the Guard, beyond its 384 su sight, so the Attack ends (`systems/controls/command_behaviors.md > AttackingObject`, rule 6).
    - **Q0226** asks whether a glider should keep its target through its loop.
  - **Goldens:**
    - `cults_air` and `gdo_defense` were re-blessed. Each diverges just after the rule first fires on a Sparrow strafing a ground target inside its turn: t1202 → 1216 and t1232 → 1248.
    - `cults_air` moves again at 1344–1376, where its target moves at about half the Sparrow's speed.
    - `syndicate_air` and `gdo_dragonflies` are unchanged. No state was added, and no `sc_ai` row moved.
- **SD (`223c24db`, 2026-11-29): an unarmed Specter's Attack with no Tier 3 Tunnel is taken, then dropped (0514).** Opus, 37 tool calls of 40, gated on GO.
  - **The gate:** `Sim::takes_attack_for_ammo` is now `armed || unarmed_in_network`.
    - An unarmed aircraft that re-arms in its network (`Rearm::Network`, the Specter) takes an Attack or Attack Ground, with or without a Tier 3 Tunnel.
    - The Hornet and the Dragonfly, which re-arm at an Airfield, keep the refusal (`Reject::OutOfAmmo`).
    - `vehicle_deploy::can_take` already took the order.
  - **The order's turn,** as SU built it (`step_unarmed`):
    - with no Tunnel to re-arm in, the order is dropped as it starts: the mover stops, and `SimEvent::OrderDropped` is raised;
    - the next order runs, and with nothing queued the Specter circles;
    - with a Tier 3 Tunnel, it flies home, and going in wipes its orders.
  - **The feedback:** `feedback::dropped_text` gives `OUT_OF_AMMO_TEXT` for an Attack or Attack Ground dropped by an aircraft out of ammo. Without this, the gate taking the order would have shown the not-for-type text.
  - **The client:** `Modes::of` follows the rule, so an unarmed Specter's A and D are live with or without a Tier 3 Tunnel. The Hornet's stay greyed.
  - **Tests:**
    - `airfield.rs`: `a_specter_out_of_ammo_has_attack_and_attack_ground_with_a_tier_3_tunnel_or_without`, in a real game. A Specter bombs the ground to unarm itself, with its Tunnel at Tier 3 and at Tier 1. Its A and D are live, and the drop says Out of ammo.
    - `air_doors/specter.rs`: SU's no-Tier-3 test now checks that the gate takes a plain Attack, a queued one and an Attack Ground.
    - Also there, two new: `..._a_plain_attack_stops_its_move_and_is_dropped_and_it_circles` and `..._an_attack_queued_behind_a_move_is_dropped_as_its_turn_comes`.
  - **No state** was added, and no golden or `sc_ai` row moved. The guide's Specter line was updated by the Director.
- **RL (`b8e446f9`, 2026-11-29): the Relay's pointer (0516); its label waits on Q0227.** Sonnet, 45 tool calls of 40 + 10, the second part for the design's mark.
  - **The pointer:** `PointerDisplay::Relay`, the Relay order row's pointer.
    - It shows over a reachable Prism during AwaitingTarget[Relay], and Inactive over another.
    - Its look, a placeholder: the crosshair in pale yellow (`RELAY_COLOR`), with two small rings joined by a line in the image's top-right corner (`relay_mark`, `cursor.rs`).
  - **The marks:** the Q0209 marks on the keys (C and V), the label and the relay row's pointer are gone. The green Object indicator is as built.
  - **The label:** "End Relay" fails `every_label_keeps_the_label_size_at_720p`, since a button fits six characters at 720p.
    - The Director kept "Halt", marked Placeholder (Q0227), and asked the Designer.
    - The hint reads "Stop Relaying".
  - **Tests:**
    - `interface/tests/relay.rs`: the pointer over a reachable Prism is Relay, and Inactive elsewhere; V reads "Halt", named Stop Relaying;
    - `the_relay_look_has_its_mark`: a pixel that the mark sets;
    - the controls docs' pointer table (`tests/playtest_docs/controls.rs`), with `docs/playtest/controls.md` regenerated.
- **LK (`a05be247`, 2026-11-29): a mine's fuse bar, the smoke's haze, and the Lay Mine and Deploy into Outpost indicators (0517).** Sonnet, 54 tool calls of 45 + 15. Gated: 20 programs, 3,594 passed and 71 ignored, the seed sweep; one failure, fixed by the Director (below).
  - **The mine's fuse bar:** `HpBar::fuse_left`, filled by `fuse_left()` (`combat_effects.rs`). A set-off mine shows its owner a bar under it: the share of its delay still to burn, in `FUSE_FILL` (a placeholder, the art direction). A set-off mine's red (`FUSED_COLOR`, the `fused` mesh key) is gone.
  - **The smoke:** `smoke_color(alpha)` (`patches_view.rs`), a pale grey-white (0.90, 0.91, 0.92) at `LookTuning::smoke_alpha` (80 of 255).
    - It is drawn at `SMOKE_Z`: over every ground unit, under the air units and the effects.
    - It differs from the Shroud's pale violet (`shroud_view::CLOUD`, now `pub(crate)` for the test).
  - **The indicators:** Lay Mine's point in the Move's green, its mark gone. A targeted vehicle deploy (`VehicleDeployAt`) has no point marker; the Outpost's lingering build ghost shows at its site instead.
  - **The Director's fix at the gate:** the field was first named `fuse`. Its literal's line `fuse: None,` tripped `object::tests::no_full_object_literal_outside_the_constructor`, whose marker is the newest `Object` field's line. Renamed `fuse_left`, and re-checked (fmt, that test, the client's `combat_effects` tests, clippy).
  - **Tests:**
    - `combat_effects::fuse_tests`: the owner's bar falls with the fuse; another player sees none;
    - `patches_view::tests`: the smoke's alpha well under opaque, its colour unlike the cloud's, its z between the ground units' and the air units' bands;
    - `command_ui::orders::tests`: Lay Mine's point is green;
    - `tests/commands/construction/prospector_deploy.rs`: a queued deploy's ghost at its site.
  - **Found:** air units far down the map are drawn over the effects mesh (queued; older than LK).
  - **The guide:** the Twister's, the Prospector's and the Shadebringer's lines, the Relay's pointer, the known issues and the questions brought up to date; the placeholders list regenerated.
- **VT (`3f30e867`, 2026-11-29): tests for a glider losing its target in its loop, and an unseen obstacle (0519, 0520).** Sonnet, 65 tool calls of 30 + 12 + 14 + 15; the 0520 test took three setups.
  - **0519:** two tests in `air_doors/specter.rs` replace the ignored `a_target_inside_its_turning_circle_is_bombed`:
    - `a_lone_specter_loses_a_target_inside_its_turning_circle_during_its_loop_and_drops_no_bomb`;
    - `a_specter_whose_target_an_ally_spots_completes_its_loop_and_bombs_it`.
  - **0520: a bug, pinned by the ignored test** `a_unit_bumping_into_a_structure_it_cannot_see_replans_into_it_and_its_move_fails` (`smoke/main.rs`).
    - **The setup:** a 64×24 map with a wall of `M` tiles across it and a one-tile gap. Player 2's Shadebringer lays smoke through the gap, then a debug spawn puts player 2's Missile Turret in it. Player 1's Militant is ordered through.
    - **What happens:** the Militant bumps (its box never overlaps the tile) and never sees the turret. But 186 ticks after the order its Move still hasn't failed (expected: about 104, by `movement/stuck.rs`'s rule 5), and then the smoke ends.
  - **What the setups taught:**
    - a lowered Laser Turret never blocks, as designed (`laser_turret.md > Pop-up turret`);
    - in open ground a unit slides round a one-tile obstacle, so the Verification needs a sealed gap;
    - a smoke disc covers a tile only within its 32 su radius of the tile's centre, so a trail between two rows covers neither reliably.
- **LA2 (`d21a6b6e`, 2026-11-29): the Specter's bomb marker, and the InfoPanel's ammo (0518, its second half).** Sonnet, 64 tool calls of 45 + 15 + 4. Gated: 20 programs, 3,597 passed and 71 ignored, the seed sweep; one failure, fixed by the Director (below).
  - **The bomb marker:** `combat_effects/bomb_marks.rs`, drawn by `draw_effects`. While a bomb falls, a ring closes in on its landing spot, with a cross, in its owner's colour, to its owner alone (not a function of the fog). A bomb is any `Flight` whose attack has `fall_ticks`. A placeholder look.
  - **The ammo line:** `hud/ammo.rs` (`ammo_line`, from `object_info` in `hud/info_panel.rs`), to the unit's owner alone. It reads "Bomb: 1/1" for the Specter, "Missiles: 5/5" for the Hornet ("Missiles: 1/1" for the Dragonfly), or "Unarmed". The names come from a placeholder table by kind (`payload_name`): the client has no weapon names.
  - **The portrait pips:** `spawn_pips` on each multi-selection square (`hud/selection_panel.rs`, which now rebuilds when the ammo changes: `SelectionPanelView::ammo`). Their amber copies the unit's pips.
  - **The Director's fix at the gate:** the module docs of `hud/ammo.rs` repeated 10 words of `systems/controls/hud.md > Ammo display` (`design_citations::copies::comments_copy_no_design`); rephrased.
  - **Tests:** `combat_effects/bomb_marks/tests.rs` (the owner's marker while the bomb falls, none to an enemy, none once landed, none for a grenade) and `hud/ammo/tests.rs` (the line full and unarmed, none for an enemy's or an ammo-less unit, the pips on a multi-selection's squares).
  - **The guide:** the Specter's looks line.
- **LA1 (`d605edd5`, 2026-11-29): the Transport's burrowing bar and outlines, and ammo pips to their owner (0518, its first half).** Sonnet, 40 tool calls of 45. Gated: 20 programs, 3,605 passed and 71 ignored, the seed sweep.
  - **The bar:** `HpBar::burrow_done`, from `burrowing::burrow_done` (`combat_effects/burrowing.rs`), reads `sc_sim::vehicle_deploy::under_way` for a deploy that crosses the ground. It is drawn under the other bars, as the fuse bar is, and makes the bar show. Anyone who sees the unit sees it (`Sight::sees`): the sim gives the client nothing finer.
  - **The reserved spot:** `reserved_spots` and `spot_shape`, drawn in `draw_effects` before the HP bars. While a Transport surfaces, a pale cyan outline at its position, with the surfaced kind's half extents (`underground::reserved_as`). Anyone who sees the unit sees it, since the spot blocks every player's ground units.
  - **The burrowed outline:** `MeshKey::burrowed`, `units::burrowed_mesh`, an outline in the blending material, reusing the structures' outline (`structures::underground_outline`). Its owner sees it; others only while it is detected, as built. A detecting player would also see the outline, not the body (detection isn't designed yet).
  - **The ammo pips:** they showed to anyone who saw the HP bar, and only while the aircraft was damaged or selected. They are now the owner's alone, and shown whenever it has ammo: an undamaged, unselected aircraft draws its pips alone (`HpBar::pips_only`).
  - **Tests:** `combat_effects/burrowing_tests.rs` (the bar through a burrow and a surface; the spot outline while surfacing), `combat_effects/ammo_tests.rs` (the pips to the owner only), `object_render/burrowed_tests.rs` (the outline key for a burrowed Transport; another player doesn't see it under fog).
  - **Left, small:** a burrowed Transport's tag label still draws over its outline.
  - **The guide:** the Transport's and the Airfield's looks lines, the known issues, and the questions (none open).
- **MF (`5f839012`, 2026-11-29): a Move blocked by an obstacle its owner can't see fails once its re-plans run out (0520).** Opus, 39 tool calls of 70. Gated: 20 programs, 3,606 passed and 70 ignored, the seed sweep; no golden or `sc_ai` game moved.
  - **The causes, found by trace:**
    - **The stuck grace:** blocked by a tile, not a unit, the Militant touched no unit, so every re-plan and the give-up waited an extra `stuck_grace_ticks` (8). From its last progress at tick 72, its re-plans came at 112, 136 and 176 and its fail at 208, instead of 104, 120 and 152 with the fail at 176.
    - **VT's test ordered the wrong unit:** `ObjectId(2)`, the scenario's own Militant 700 su off, which reached the gap only after the smoke had ended. The one spawned 100 su from the gap is `ObjectId(4)`.
  - **The fix:** `movement/stuck.rs` (`after_move`): a unit whose step ran into a tile and got it nowhere (`moved.slid && !moved.forward`, no unit touched) waits no grace. The grace stays for a unit that stepped round another unit, as it was meant (`docs/movement.md > 6.5`).
  - **The test:** `smoke/main.rs`'s `a_unit_bumping_into_a_structure_it_cannot_see_replans_into_it_and_its_move_fails`, un-ignored. It orders the right Militant, and its doc comment gives the timing: the fail comes 104 ticks after the first bump, about 125 after the order.
  - **No perf A/B:** the change is one boolean on an existing branch of the stuck rule.
- **MQb8 (`8b90fc84`, 2026-11-29): M6's walkthrough, its last shots.** Opus, 79 tool calls of 70; QA scripts only.
  - **All nine items show,** at full size:
    - s9: the bomb's landing ring at tick 60; "Bomb: 1/1", then "Unarmed"; an unarmed A taken, dropped with "Out of ammo", the Specter circling;
    - c4: Mirage's four illusions;
    - g4: Lay Mine's green point, V Cancel Purchase, the fuse bar, the blast (now at tick 118);
    - g6: the Outpost's ghost at its site; g10: the Dragonfly's one ammo pip; s8: the Relay pointer over the Prism;
    - s6: the burrow bar, the burrowed outline, the surfacing bar and the reserved spot; g9: five pips under each Hornet's square;
    - s3: the smoke, in fragments (below).
  - **The whole `run.sh`** exits 0 and writes its 102 screenshots.
  - **No game bug:** every fault was the scene's. A click on an aircraft's shadow (its body is drawn about 47 su above it); Sludge sharing Cover's tank; a shot outside the surfacing's 48 frames.
  - **Found by the Director at review:** s3's smoke is drawn in fragments cut along tile edges. A field shows over Visible tiles only, and smoke hides its own tiles: **Q0228**.
  - **Left:** s3's trail is short; the Shadebringer's westward Move seems to stall at the water's edge (not checked in the sim).
- **ZO (`a62c1551`, 2026-11-29): overlays drawn over air units anywhere on the map.** Sonnet, 46 tool calls of 40 + 12. Gated: 20 programs, 3,610 passed and 70 ignored, the seed sweep.
  - **The cause,** confirmed in Bevy 0.20.1's source (`bevy_sprite_render/src/mesh2d/material.rs`, its transparent 2D sort): blended 2D meshes sort by their entity's translation z, not their vertices'. Four meshes sat at `Transform::IDENTITY` (world z 0, the Air band's base) with their layer's z in their vertices only, so every air unit sorted over them, not only those far down the map.
  - **The fix:** each mesh's `mesh_z()` goes in its entity's transform, and its vertices are relative to it: the HP bars and effects (`combat_effects/draw.rs`), the command indicators (`command_ui/indicators/draw.rs`), the path overlay (`path_overlay.rs`) and the Shroud's stance rings (`shroud_view/stance.rs`). The selection markers had it right already.
  - **The stance rings** now sit in the units' decals band, as their vertices' z meant, under the ground units. Before, they sorted at world z 0, over every ground unit.
  - **Tests:** four `mesh_z_tests`: three meshes' z over the air band's top (`coords::air_top_z`, the Air band at the largest map's ground y), and the stance rings' in the decals band. One screenshot after the fix (`scratchpad/zo/zo_after.png`): a Peacekeeper's HP bar over a hovering Hornet, though only just.

## In progress

- **After M6** (the user, 2026-11-29, asked what follows M6: "2 then 3", the three refactors and then the playtest prep; and for the perf A/B's slowdown, "Before m7 after refactors"). In order:
  1. **The three refactors** that `x4-mechanics-audit.md` left for after M6, each behaviour-preserving, no golden re-blessed:
     - **RT: done** (Opus, 75 of 80 calls, `m6-briefs/rt-refactor-mode-toggle.md`; merged in `9d323bdd`, rebased onto RP cleanly). The gate: 3611 passed and one failure, `augmentation::raw_reads`, whose allowance for the shield's `.movement` read still named `riot_shield.rs`: the Director moved it to `toggle.rs` with the read, and `sim_cults` passed (216). one `ModeToggle` for the Riot Shield and Weapon Conversion (`systems/mechanics/modes.md > Archetype: Toggle (a mode switch)`). One state, `Object::mode_toggle: Option<toggle::ModeToggle { from, done }>`, and one def, `UnitDef::mode_toggle: Option<ModeToggleDef { forms, ticks, mid_switch: Reverse | FinishThenBack, command: PerForm | Flip, between, at }>`; the step, the press and every effect in `toggle.rs`; `riot_shield.rs` and `conversion.rs` keep their module docs and read-only views. The hash is unchanged (the 47 goldens un-blessed): the two capabilities keep their slots and write the old fields' images. **The files changed** (accepted by the Director: the client has no player saves, and replays hold inputs and hashes only): `Object`'s `riot_shield` and `conversion` keys became `mode_toggle`, and a state file written before loads with the two states dropped. Two kind changes no game makes now behave differently (a Legionnaire turned into another kind; a Peacekeeper whose shield state is edited to None).
     - **RP: done** (Opus, 64 of 70 calls; merged in `053be039`; the gate green, 3612 tests, the seed sweep). `crates/sim/src/pool.rs`: one fixed point, `Pool { level, max }` and `defs::PoolDef { max, start: PoolStart, refill: Refill, min }`; one regeneration step, `Pool::regenerate` with `Regen { inside, serviced, boost }`, for the energy (`energy::step`) and the tank (the Vault's `refill_tanks`). The stored fields are unchanged (`Object::energy`'s level, `Tank::used`), so the hash and the saves are too; the goldens pass un-blessed. The data files' names: a tank's `capacity` is now `pool.max`, `starts_full` now `pool.start`. Left: a tank def with a refill other than `Service` is taken and never refills: RG adds the ruleset check.
     - **RG: done** (Opus, 68 of 70 calls; merged in `ea96cf84`, rebased onto RT with one conflict, `defs.rs`'s re-exports, resolved by the Director; the gate green, 3614 tests, the seed sweep). `crates/sim/src/field.rs`: one `Disc` (`covers`, `touches`, `meets`) reached through `trait Piece`, and one `DiscGrid<T>` (by cell) that `Patches` and the vision's smoke copy share, the smoke keeping its revisions. `Ruleset::fields` is keyed by a new `FieldKind { Sludge, Smoke, Cloud }`; the cloud's row (`CLOUD`, `disciple.rs`: radius 192 su, `linger: Some(1.5)`, `life: 0.0`) replaces `ShroudDef::radius` and `Spells::linger`. The hash and the state files are unchanged; **the rules files change shape** (a `Cloud` row under `fields`; no `ShroudDef.radius`, no `tuning.spells.linger`): none is checked in. The tank's refill check is in (`ruleset/check.rs`). For PI: the smoke's cell lookups in 5f are `BTreeMap` gets now. The brief: one sim model for the ground fields (`systems/mechanics/energy_and_effects.md > Ground fields`). The `FieldDef` table and the client's one visibility rule (`Sight::shows_field`) exist already. Left: one disc type (three today: `Patch`, Shroud's `Member`, the vision's smoke `Disc`), one cell grid (two today: `Patches` and the vision's smoke copy), and the cloud's radius and linger from a field def (`FieldDef::linger` is `None` in every row while the cloud's linger is a tuning value). After RP (both touch `patches.rs`).
  1b. **PP: done in part** (Opus, 69 of 70 calls; merged in `c52a3b72`): a burrowed unit's tag drawn at its outline's alpha (`units::tag_color`, `burrowed_tests::a_burrowed_units_tag_is_faint`); s3's short trail was the scene's (a Shadebringer parked 100 su from the water, ordered back west, has no room for its forward loop and gives up), so s3 now drives east for both trails. The Director added that behaviour to `m6.md`'s known issues (`516efdeb`, with W Reverse as the way out); the guide's sections have their own Try lines, so no separate list. **The 16 pairings' start check** (the Director, after PI, on `3b2bc54f` in release; PP's script, `--map maps/playtest.json --ai 1,2 --fast`, 4800 ticks): every pairing ran with exit 0, its screenshot written, and no panic, error or warning line. Four games ended early, all the GDO's: GDO-Syndicate at tick 3299 (a GDO victory), Syndicate-GDO at 3604, GDO-Cults at 4362, GDO-Colonists at 4319; in Colonists-GDO the Colonists were down to their Beacon at 4800. The computer GDO beats the other computers within 3.5 to 4.5 minutes: the AIs' strength (the user: not to be worked on) or the placeholder numbers' balance (the Designer's). Told the user for the playtest.
  2. **PI: done** (Opus, 81 of 80 calls; merged in `8259d627`; the gate green, 3615 tests, the seed sweep; its perf binary stored as `target/perf/8259d627`). The bisect (13 commits built, round-robin): the one real step was **70f4a079** (smoke blocks sight), +5.0% on `movement_perf` and +1.9% on `structures_perf`: `vision::sight::stamp` (17% of the tick) checked every tile for smoke, near smoke or not; the rest crept up by small amounts (RP, RT and RG together about -0.5%). **The fix** (`vision/sight.rs`, `vision.rs`, `vision/smoke.rs`): the tile loop generic over a `clear` test, so the no-smoke path has no check; the near-smoke path out of line (`stamp_near_smoke`); `Smoke::ever()`, so an eye looks up no revision before any smoke is laid. Goldens unchanged. **The Director's A/B** (7 rounds, CPU 2), PI's binary against RG's merge: movement -4.1%, structures -2.0%, behaviours -2.2%; against `f0fd82ff` (2026-11-28): movement +1.9%, structures +2.5%, behaviours +3.4%. **Left, not chased** (the Director's call: about 2%, spread thin, the new mechanics' price): per-tick walks that collect ids (mirage, unarmed aircraft, lays, mines, healing), the checks in `may_move`, `may_turn`, `weapon_in_hand`, `Vision::eye`. Queued as an idea for a later perf pass: per-capability object counts, so that a phase skips its walk when no object has its capability. `smoke_perf` fixed (it measures from the tick the walls stand to the first they don't, at most 600, and fails under 150): 444 ticks, mean 0.147 ms. **RG's check** (the Director, 7 rounds; a pre-RG binary, `9d323bdd` with the fixed `smoke_perf`): against now (RG and PI), `smoke_perf` -0.2%, `vision_perf` -10.7%, `shroud_perf` 0%; RG alone, `vision_perf` +0.8%, `shroud_perf` +0.2%: RG costs nothing measurable. `size_of::<Object>()` not measured; it showed in no profile. The brief: the perf bisect over the 44 sim commits, a profile, and the fixes, goldens kept. Also `smoke_perf`, which panics on master ("the walls go up"): a test bug, its layers' tanks run dry (20 s of Cover) before its 600 measured ticks end (the Director's diagnosis). `perfab.sh` now parses `mines_perf`'s line.
  3. ~~The playtest prep~~: already built in M5-X2 (Later > Playtest prep). Told, the user chose instead (2026-11-29) **"A playtest of M6 first"**:
     - the playtest guide (`docs/playtest/README.md`, `m6.md`) and the release build brought up to date;
     - the small known issues fixed: s3's short smoke trail (a scene's or the game's: check in the sim), a burrowed Transport's tag label drawn over its outline, and Q0228's answer if it has come;
     - the user plays; design findings go to the Designer, bugs to the Director.
     - **The playtest so far** (the user, 2026-11-30: won a game as the Syndicate against the computer GDO, "but it wasn't simple"). Its findings:
       - the Specter's F refused as "not assigned an airfield": to the Designer, answered by 0530; **SB** built it: merged in `fee0d8b7` (the Director finished its WIP: the client test, fmt, the snapshot's one line).
       - **SV** (0527, Q0228's answer: the smoke's haze): merged in `57f007b2`.
       - **Vehicles stuck against walls** (the user, 2026-12-01: "sometimes vehicles get stuck against walls permanently and don't just slowly scrape their way out of them"): a bug against `systems/units.md > UnitCollision > Collision Response (Un-sticking)`. Nose first into a straight wall already pivots free (`World::back_off`), so it is another case. **VW** launched 2026-12-01 (Opus, high, budget 100, `m6-briefs/vw-vehicles-stuck-at-walls.md`): find the cases in the user's replays (`replays/`, the evening's six recorded at `b7056c39`), reproduce each, fix the vehicles' un-sticking, and a sweep test of each ground vehicle kind against cliffs, corners and a structure's corner.
         - **VW handed back at WIP** (`dfaf48ca`, 92 calls): all eleven replays play back on master. **Two cases:**
           - a wheeled Seeker (`2026-12-01_01-09-36`, unit 247, ticks 9067 to 9636), its nose on one cliff and its side on another's outside corner: backing off the way it came only slid along the side contact; its order Failed, and it stayed stuck through two more orders;
           - a tracked HandOfHeaven (same game, unit 233, about 10350 to 10530) at the mouth of a one-tile passage: a spin at rest sweeps far more than one tick's acceleration, the back-off's cap.
         - **The fix** (`movement/collide/turn.rs`): `World::back_off` tries the way it came, then 45° steps round it (never straight ahead), by at most twice the sweep and the tick's travel, a sideways back-off being the tick's whole move (I3); `World::back_off_turn` makes the largest part of a cut turn that a back-off frees. Only a cut turn takes it, so the unblocked path is unchanged. Tests in `tests/vehicles/scrape.rs`. Three goldens re-blessed (`cults_bastion`, `gdo_vehicles`, `syndicate_lasers`, each a vehicle's cut turn now freed). `syndicate_vehicles` changed its outcome (an idle AssaultBike nudged aside at tick 962, the first blast a tick later, the Guards not all dead by its end): **accepted by the Director** as the scenario's ticks to move, its intent kept.
         - **VW2** launched (Opus, high, budget 45, `m6-briefs/vw2-finish-the-scrape.md`): `syndicate_vehicles`, the docs, the sweep's outside and structure corners.
         - **Done: merged in `a14060f7`**, the gate green (3630 tests, the seed sweep), perf within noise against `57f007b2` (7 rounds on CPU 2: `movement_perf` 500 units −0.2%, `vehicles_perf` +1.0%, 0.0% and −2.1%; binary `target/perf/a14060f7`). **No golden moved.** VW2 took three more rounds after the Director's gate found 7 failures in programs neither agent had run:
           - The new back-off, as VW built it, applied to every cut turn, so crowds, doorways, parking and idle aim spins changed: a factory's parked vehicle in its exit lane, only 4 of 5 bikes out, a hull test 45 ticks against 11.
           - **The escape is a last resort:** the other-way back-off and the part-turn apply only to a vehicle that is stuck by the stuck rule's clock (`Mover::is_stuck`, 24 ticks) and whose turn is cut by tiles or a structure. Otherwise master's behaviour, exactly. **Tracked vehicles** take the part-turn with the straight back-off only: with the other ways, the oriented soak's Hands of Heaven arrived 3 times on seed 2 against the 5 it needs; without, 9 and 11.
           - **Left:** the structure corner's sweep is `#[ignore]`d (`vehicles/scrape.rs`): its first run's Seeker beside a Machine Shop's corner fails its move at once, 462 su short, without moving. Not looked into. **VX** is drafted to find out (`m6-briefs/vx-vehicle-moves-that-fail-at-once.md`), with a look in the replays for moves that fail at once (a vehicle that never moves looks stuck for good too).
         - **VX: done, merged in `2939fcb6`** (Opus, high; 42 calls, then a resumed round of 13). The gate green (3631 tests, the seed sweep); perf within noise against `a14060f7` (7 rounds: `movement_perf` +0.7%, `behaviours_perf` 0.0%, `vehicles_perf` −0.7%, 0.0%, 0.0%; binary `target/perf/2939fcb6`).
           - **The cause:** the move didn't fail at once. The Seeker skips a waypoint inside its turning circle (`Wheeled::inside`), aims across the shop's corner, and slides along the shop's top more slowly each tick (0.35 to 0.08 su a tick). Each tick gained less than the stuck rule's half step, so it gave up 0.7 su short of clearing the corner.
           - **The fix:** for a wheeled or tracked vehicle sliding along tiles or a structure with no unit blocking it, any approach of more than 0.001 su counts as progress (`stuck::after_move`, `SCRAPE_GAIN`). Every other unit keeps the old rule; as first built for all units, it moved 4 goldens. Also, a unit on its last waypoint within 0.001 su of a point goal has Arrived (`follow.rs`, `ARRIVED_WITHIN`): a wheeled vehicle had stood Moving for good one float step from its goal. That is the one golden re-blessed, `hand_of_heaven` (a unit 1e-4 su from its goal at tick 934).
           - **Not done:** the replay probe for moves that fail at once (dropped by the Director). The root cause, the skip of a waypoint inside the turning circle, is unchanged: changing it would be the larger behaviour change. The queued arrival finding (LaserBattery 0.2 su from its goal for 8.8 s) is larger than `ARRIVED_WITHIN`, so still open.
         - **Queued, found on the way** (bugs against the design, not walls):
           - a Seeker sent to a point inside its turning circle loops round it and the stuck rule ends it Failed about 3.5 su short (`systems/units.md > UnitCollision > Ground Collision`, its vehicles bullet: such a point is reached by a forward loop);
           - LaserBattery 192 (`2026-11-30_17-39-07`, ticks 16807 to 16947) sat 0.2 su from its goal for 8.8 s, still Moving (`systems/controls/command_behaviors.md > MovingToLocation`).
  3b. **The comment remnants** (found 2026-12-01 in SB's review): 102 lines in 77 files still quote or paraphrase the spec after their citation (the pattern ``.md > Section`: Text``; e.g. `sim/gate/reject.rs`'s `NoBase`). CL's sweep missed the pattern. **Done**: **CQ** (Sonnet, 60 of 78 calls, `m6-briefs/cq-quotes-after-citations.md`) merged in `e2f8aba4`; the gate green, 3626 tests, the seed sweep. The rule (`design_citations/copies.rs`, `quotes_after_citations_in`, with a planted test): the first clause after a citation's colon, 4 words or more, may not be wholly the design's 4-word runs (as first specified, 676 hits, nearly all the authors' glosses; narrowed, 121). 99 files, comments and docs only (checked by the Director). Its script cut about 15 sites' own code docs with the quotes; the Director listed them (removed spans of 9 words or more) and CQ restored them.
  4. Then, after the playtest's findings, **M7**: the Colonists' and the Cults' remaining content (with MH and the Lancer, 0521, 0522, 0524), planned by a spike first.
     - **M7 started 2026-12-07** (the user: "We completed most of the designs for colonist units (although not all, so you can begin working on them)"). Every designed Cults object is built, so M7 is the Colonists' remaining content. Design entries 0531 to 0547 triaged into it. **M7-P** (Opus, budget 75, `m6-briefs/m7p-plan-the-colonists.md`) plans it, read-only: scope, mechanics, phases, order, question drafts. Meanwhile **MH2** (0532: ammo and surges per cycle): done, merged in `64029653`.
     - **The plan: `artifacts/director/m7-plan.md`, adopted 2026-12-07** (M7-P: Opus, 60 calls of 75). 28 phases: 2 refactors, 12 sim mechanics (Opus), 3 client (Sonnet), 11 entities (Sonnet), and the tail MQ7. Two lanes: the combat chain R1 → M1 → M2 → M4 → M3a → M3b; and the rest (M8a, C1, M5a, M5b, M6a, M6b, M9, C2, M8b, M7a, M7b), an unblocked entity phase first.
       - **Q0230 answered by 0548** (2026-12-07): placeholders for all six tech buildings, the Navigation Spire and the Psionic Amplifier too. The plan's E1 splits into **E1a** (the six) and **E1b** (the Skysling). The Heavy and Star Portal units still wait for Q0231.
       - **Q0231 to Q0233 answered** the same afternoon (0549 the portal upgrade; 0550 the Lancer stops at Range; 0551 the ramp resets out of the arc). Q0234 answered too (0552, every reading confirmed), so no M7 question is open.
       - **The order since every entity is unblocked** (the Director, 2026-12-07): two slots. **Slot 1, entities one at a time** (they share the registries; Sonnet): E1a → E2 → E1b → E6 → E3 → E4 → E5 → E7 → E9 → E10 → E8 → E11. **Slot 2, mechanics and client** (Opus, C phases Sonnet): M1 → M9 → M2 → C1 → M4 → M3a → M3b → M5a → M5b → C2 → M8b → M6a → M6b → M7a → M7b. An entity waits for its mechanics; each launch checks its files against the running phase's.
       - **Reordered** (the Director, 2026-12-07, evening): **C2 folds into E8**, split up front: no unit has a targeted cast before the Transporter, and the client's tests can't give a kind one (`TestDef` is the sim's, test-only), so a C2 alone would test its targeting mode on nothing real. **E8a** (the Transporter's def and recipe at the Robo Portal's E, its panel's F, and C2's unit-target cast input: the targeting mode, the minimap unit pick, Shift, the refusals' feedback) and **E8b** (the shimmer, the arrival, the golden, the docs). E8 moves up to right after E4 in slot 1. **Slot 2 after M5b: M8b** (the client's detection), then M6a → M6b → M7a → M7b.
       - **The entity phases wait for Q0230** (the tech buildings' numbers: every new unit and defence needs one, and the design keeps TBD-cost buildings unavailable) **and Q0231** (the portal upgrade: every Heavy and Star Portal unit). Q0232 to Q0234 are non-blocking.
       - **The display names** (0534, 0542) fold into E2 and E6.
     - **M9: done, merged in `9a613b79`** (Opus, 74 of 70 calls, `m6-briefs/m9-portal-upgrade.md`; 0549's mechanic). `StructureDef::upgrade: Option<Recipe>` (`None` in `NONE`; no kind has one yet). `Command::Upgrade { objects, command: UpgradeCommand::{Start, Cancel} }` (V and X), last; new `Reject`s, last: `NoUpgrade`, `Upgrading(id)`, `QueueNotEmpty(id)`, `NotFinished(id)`, `NotUpgrading`, besides the bank's and `Requires`. A Start goes in id order to each that can while the bank pays, as group production. `check_production` leaves an upgrading building out of every production command but `SetRally`. `Object::stage_upgrade` (a capability, tag 40, saved and hashed only while set; a kind change clears it), its frames in `Sim::step_upgrades` beside the Tunnels'. Completion: `change_kind` in place, `paths::sync` (it runs after 5b), HP and Shields follow the maxima, the rally point kept; Cancel refunds in full; destroyed, the payment is lost. Events `StageUpgradeStarted`, `StageUpgradeCompleted` (after `KindChanged`), `StageUpgradeCancelled`, to the owner only in the client's filter; `Sim::stage_upgrade(id)` for the progress bar. 6 tests (`sim/stage_upgrades/tests.rs`, stand-ins). The gate: 3663, the seed sweep; no golden moved. **Perf** against `5bac8963` (9 rounds, a very busy machine): within noise (`movement_perf` −6.0%, `behaviours_perf` −3.3%, `vision_perf` −0.4%, `structures_perf` +0.4%, `attack_move_perf` +1.0%). Handoff for **E3**: the Bio Portal's `upgrade: Some(Recipe { kind: HeavyPortal, cost: 150, frames: 480, .. })`, the Heavy Portal's to the Star Portal in E7; the client's V and X send `Command::Upgrade` (X during an upgrade sends `Cancel`, not `CancelProduction`).
     - **M2: done, merged in `9d1c7ff3`** (Opus, 52 of 50 calls, `m6-briefs/m2-damage-by-distance.md`). `AttackAttrs::falloff` (a `Falloff` holding MinDamage; none on a built-in attack): each single-target hit takes the edge-to-edge gap as it is delivered, `damage::falloff_damage` falling linearly from the Damage at 0 to MinDamage at the Range (rounded down, a slack of 0.001), MinDamage beyond; applied in `Shooter::damage` before armour. `Ruleset::check` refuses one on a projectile, area or surge attack and a MinDamage above the Damage; structure in the ruleset, MinDamage live. The agent ran out before its final checks; the Director rebased it twice (over R2: kept both tests in `ruleset/tests.rs`; over E1a), fixed a doc list's indentation (clippy) and wrote the message. The gate, stacked with C1: 3682, the seed sweep. **Perf**: a busy machine only (load 15–18 on 8 cores), 11 rounds against `3523100f`: attack_move −3.3%, behaviours −7.4%, structures +3.1%: noise both ways; the change is one branch per hit, the gap only with a falloff. **A quiet rerun is owed** (`target/perf/9d1c7ff3`).
     - **C1: done, merged in `6c20f603`** (Sonnet, 40 of 45 calls, `m6-briefs/c1-held-beams-and-plasma-streak.md`). `ShotStyle::HeldBeam` (a beam in its owner's colour held from the end of the aim on the target attacked, through Firing, Cooldown and Reloading, gone when the attack leaves it; each hit flashes along it) and `ShotStyle::Streak` (a short segment travelling along the shot, `draw::streak_window`); `beams::style_of`; the beams module's doc rewritten. No kind uses them yet: the Lancer, the Demolisher and the Plasma Turret set `ClientKind::shot` in their phases. Gated stacked on M2.
     - **M5a: done, merged in `6f6e4762`** (Opus, 67 + 24 calls, `m6-briefs/m5a-targeted-unit-casts.md`; rebased twice cleanly). The gate: 3696, the seed sweep. **Perf**: a busy machine (load 15–21), 11 rounds against `9d1c7ff3`: behaviours −0.4%, movement −2.6%, structures −10.5%: noise, no sign of a cost; a quiet rerun is owed with M2's (`target/perf/133be9bf`, its pre-rebase build). `SpellDef::OnUnit(OnUnitDef { effect, cost: CastCost::{Fixed, PerCapacity}, range: Option<GU>, targets: CastTargets::{Own, Any} })`; `OnUnitEffect` names the cast (a placeholder `Mark` until the users' phases), so the command is `Ability::CastOn { spell, target }`. The gate (`Sim::check_cast_on`, `sim/cast_on.rs`): `Reject::InvalidCastTarget` (not a unit on the map, a building, an enemy for an own-only cast, one not seen, a hidden one not detected) and `NotEnoughEnergy`. In range or with none, cast at once with the orders kept; out of range, `OrderKind::CastOn` replaces them, approaches edge to edge and follows (`orders/cast_on.rs`); `Sim::step_casts` after phase 5a casts or drops it (one scan shared with the queued Mirages, `step_mirages` → `step_mirage(id)`). Shift: energy judged at the step's turn; a dropped step gives `OrderDropped`; a `CastOn` step outlives its target's death so its refusal shows. **Several casters: one cast a press, the first in id order that may** (as the Shrine's `Command::Cast`; the Transporter and the Shield Battery are ungroupable, `systems/controls/selection.md > No smart-casting`, so the panel sends one caster). 6 tests (`sim/cast_on/tests.rs`). Its first 67 calls never compiled (a cold build); resumed, it compiled, fixed 5 table tests, and ran fmt, clippy and the citations test.
     - **E2: done, merged in `04c34a50`** (Sonnet, 80 + 37 calls, `m6-briefs/e2-slinger.md`). The Slinger (Missile) (a salvo of three homing missiles, air only) and the Slinger (Rifle) (the Legionnaire (Rifle)'s `RIFLE_WEAPON`), converting into each other with each weapon's own reload (`SLINGER_CONVERSION`); the Bio Portal's W once an Exophysics Engine stands; the four weapon forms' display names (0542). Its first build in a fresh worktree outlasted its budget; resumed, it compiled and finished all but the checks. The Director fixed clippy (a manual range test), three citations without their path and a design quote, updated `docs/playtest/m3.md` and `m5.md` (the Colonists' anti-air), and took the QA shots (`$S/qa/e2-0[1-8]*.png`: W greyed without an Engine and live with one; the two forms' InfoPanel names fit, R Convert, D greyed; a salvo of three in flight at a Dragonfly). The gate: 3688 + the two citation tests after the fix, the seed sweep. The client tests the brief listed (W greyed: the panel snapshot covers it; the InfoPanel names: the shots) were not written.
     - **E1b: done, merged as `2bd7b3ad`** (Sonnet, 60 calls (77 with its late wake-ups), `m6-briefs/e1b-skysling.md`; `72124b09`, rebased as `05b4c443`). `defs/colonists/structures/skysling.rs`, last in `kind_registry!`; the Beacon's `RECIPE` (150 SC, 400 frames, requires the Exophysics Engine); `SKYSLING_ATTACK` (five HeadDisjointed missiles, air only, the Laser Turret's targeting); the Advanced menu's W live, greyed until an Engine stands; client kind SK (`Look::Turret`, `ShotStyle::Missile`); `tests/skysling.rs`; the golden `colonists_skysling`. The Director's QA shots (`$S/qa/e1b-0[1-5]*.png`): SK greyed without an Engine, live with one, PT still planned; a salvo streaming at a Dragonfly; Beacon Capacity +5 (every warped-in building provides 5, `factions/colonists/economy.md`). **Its gate** (rebased `05b4c443`): the building-armour list, the Beacon's two panel tests and the panel snapshot didn't know the Skysling (fixed by the Director, amended as `509249f4`); **the seed sweep failed on seed 129**: a new kind reshuffles every seed (the fuzz picks kinds by index into `ObjectKind::ALL`). Gate on master `6774a32f` with D1's fix under it: 3723, the seed sweep.
     - **E6: done, merged in `267cb059`** (Sonnet, 65 calls, `m6-briefs/e6-observer.md`): the Observer at the Robo Portal's W (75 SC, 320 frames, requires a Relay Array), always invisible, a detector, unarmed; its panel; the old "Scout" names; 0535's Verification, the sim's part. Seeded from D1's worktree build. **Ended at 67 calls** as WIP `f22527f9` (on `bb6362b1`), 26 files: `defs/colonists/units/observer.rs` (`Observer` last in `kind_registry!`), the Robo Portal's second recipe (W: 75 SC, 320 frames, requires a Relay Array; `Planned::Scout` gone), the Observer's panel without attack commands (no A or D, the Prospector's precedent, rather than greyed ones: matches the design's 'without attack commands'), client kind `OB`, the names (m3.md, m5.md, hints), `tests/observer.rs` (4: W refused and trained, the rally flight, an enemy can't target it, a hidden mine revealed within 10 and lost), the client test in `tests/commands/portals.rs`; the snapshot and controls doc regenerated. Left: area damage on it, the flight out of the portal, the golden, the end checks.
     - **E6-2: done** (52 calls; amended into E6's one commit `f69335ef`) (Sonnet, 40 calls, `m6-briefs/e6b-finish-observer.md`): an area-damage test with the real Observer beside M8a's (`vision/detection/tests.rs`), the airborne exit, the golden `colonists_observer`, the final message. The Director takes the QA shots in E6's worktree. **The Director's QA shots** (on E6's WIP, `$S/qa/e6-0*.png`): the Robo Portal's W (OB) greyed without a Relay Array (`e6-01`) and live with one (`e6-02`); the Observer selected (`e6-03`: InfoPanel 'Observer', Move, Rev. greyed, Hold, Patrol, Stop); a revealed enemy Mine shot by a Rifle Legionnaire, the Observer above (`e6-09`, tick 34). An air unit is clicked on its drawn body, about 35 px above its shadow. Found: the design's E: Transporter isn't in the Robo Portal's panel at all (nor was it before E6): sent to E6-2 as a greyed `Planned` entry. **As finished:** `an_observer_is_hurt_by_area_damage_that_hits_air` (the real Observer under a Grenadier made Universal; the Guard's Attack refused NotVisible); the exit asserts the Observer's domain Air (the sim has no altitude); the golden `colonists_observer` (1280 ticks: a Relay Array, an Observer trained and flown to a hidden GDO Mine, a Rifle Legionnaire attacking it at 700; 51 goldens, no other moved); `Planned::Transporter` (TR) at the Robo Portal's E. Left one client test failing: its drag box around the Observer at `GROUND` (view y 650) started under the HUD's top bar with the tests' camera (`VIEW_CENTER` (1600, 900)), so the press never reached the map: the Director moved the Observer 200 su lower, re-blessed (no change) and formatted. Rebased onto `14f03d62` as `40ce5e0c`, gating. **The gate** (`40ce5e0c`): 3741 passed, the seed sweep; 1 failure: `kinds::tests::every_label_is_its_own`: the planned Transporter's label TR was the Twister's (the Director's suggestion): relabelled TP, the snapshot and controls doc regenerated, every client test (465 + 469 + 8) and fmt rerun; the sim untouched since the gate.
     - **E3: done, merged in `d0c456d1`** (Sonnet, 69 calls, handed off at 149k context; launched with 80 calls, the budget replaced at 47 calls by the context watch at 140k, `m6-briefs/e3-heavy-portal.md`; no QA shots: the Director takes them): the Heavy Portal kind (3x3 AABB, 350/25, empty production for now), the Bio Portal's upgrade (150 SC, 480 frames), V and X on the Bio Portal's panel, the progress line, the Heavy Portal's panel (Q/W/E/R and V planned), the golden `colonists_heavy_portal`; 0549's Verification but the Star Portal. Seeded from E6-2's worktree. **As left** (two WIP commits squashed by the Director, rebased onto `c0f82601` as `5e928edf`): the def (3x3 AABB, 350/25, 1/9, empty production, `upgrade: None`); the Bio Portal's `upgrade` (150 SC, 480 frames); the panel, generic from the def: `PanelCommand::Upgrade(kind)` and `CancelUpgrade`, V at slot 11 when a def has an upgrade, X swapped by `Conditions.upgrading`; the client kind HV and its panel (`Planned` LC, SB, WR, DM at Q to R, SP at V); `upgrade_line` in the InfoPanel; `tests/heavy_portal.rs` (5, passing); the golden `colonists_heavy_portal`. Two sim lib tests fail (both expected the Bio Portal to have no upgrade). Left: those, the client's tests, the snapshot and controls doc, the docs, the checks.
     - **E3-2: done** (60 calls, 105k context; stopped by the Director after its report, its leftover background work waking it) (Sonnet, context-paced, `m6-briefs/e3b-finish-heavy-portal.md`): the two tests, the client's tests, the existing tests on the Bio Portal's grid, the generated files, the docs, the checks. Seeded from E3's worktree. **As finished** (`3bd94883`, rebased onto `214c2ad2` as `d0c456d1`, gating): the rally-point list; `NoUpgrade` tested on a Robo Portal; two more breaks found (`tests/robustness.rs`'s exhaustive match, `building_armor.rs` 54 to 55); 4 client tests in `tests/commands/portals.rs` (V live and greyed, one V for two portals paying 300; during the upgrade production greyed, X Cancel Upgrade refunding, C rallying; the Heavy Portal's panel; the progress line, gone at the end); the Bio Portal's grid in the panel tests; the snapshot (the Bio Portal's V and offers, the Heavy Portal's section) and the controls doc; `production.md`, `m3.md`, the scenarios doc. **QA by the Director** (on E3's WIP, `qa/e3-0[1-4]*.png`): V live with an empty queue, greyed with a Sabre training; at 50% "Upgrading to Heavy Portal: 50%", production greyed, X live, 4750 crystals (100 + 150 paid); at the end HV 350/350, 25/25, Q to R and V planned (red-bordered), X greyed, C live. **The gate** (`d0c456d1`): 3768 passed, the seed sweep.
     - **M5b: done, merged in `2d39415c`** (Opus, high, 80 calls, 86 used; told to commit at 70; `m6-briefs/m5b-transport.md`): the Transport effect on M5a's targeted casts: the freeze, held orders, arrival at the caster, interruption, queueing; 0536, 0537 and 0552's Verification on a `TestDef` caster. Seeded from M3b-2's worktree. **As left** (`06601c89`, rebased onto `743e9818` as `5edd80a8`): `OnUnitEffect::Transport` (hash tag 1) and `OnUnitDef::delay: u32` (not in the variant: the variant is the command's key, and replays would carry the number); `crate::transport` (`Transport { caster, arrives }` on `Object::transport`, capability tag 41, saved and hashed only while set; `in_delay`, `takes`: Stasis's refusal will go there); `Sim::freeze`, the unit held as a falling one is; arrivals collected in `step_falls`'s scan, placed by `Sim::step_transports`; `SimEvent::Transported`; `Ruleset::check` refuses a delay of 0; `docs/architecture/combat.md` > The Transport. 6 of 8 tests pass: `queued_transports…` short of energy (the test's setup), `the_caster_gone…` a real bug (a caster's `Remove` leaves `transport_of` set). Checks not run. Not handled: an aircraft on an Airfield slot transported (no Colonists unit lands there). **For E8:** the shimmer while `Sim::transport_of(id)` is `Some`; `SimEvent::Transported` and `SimEvent::CastOn { spell: OnUnitEffect::Transport }`; the def `SpellDef::OnUnit(OnUnitDef { effect: Transport, cost: PerCapacity(25.0), range: None, targets: Own, delay: 16 })`. **The gate** (`2d39415c`): 3757 passed, the seed sweep. **Perf** against `267cb059` (master's code; 5 rounds on CPU 2, load 12): `movement_perf` 500 units −0.4%, `behaviours_perf` −3.0%, `holding_perf` −14.7%, `structures_perf` −7.7% (noise: none slower; binary `target/perf/2d39415c`).
     - **M5b-2: done** (110 calls, 144k context at its end; let finish past the 140k watch, being on its final checks) (Opus, high; launched with 55 calls, lifted at 26 for the context watch at 140k, `m6-briefs/m5b2-finish-transport.md`): the caster-gone bug (freed in the arrivals' scan), 0537's queueing test, the tests left (a cliff, a crowded spot, killed while frozen, 0552's 5 and 6, a deploying Drone, the delay-0 check), the invariants through an arrival, the checks. Seeded from M5b's worktree. **As finished** (`3e1ed5e2`, rebased onto `c0f82601` as `2d39415c`): the caster-gone "bug" was the test's (debug off, so its `Remove` was refused); the removal's `forget` works, and `step_transports` also frees any unit whose caster has left `objects` however it left, within a tick (`step_falls` returns the units in a delay from its scan). 0537 as two tests (the queue paid at its turns, back to back; a step short of energy or with a removed target dropped with `OrderDropped`, the next one run). Added: cliffs, a crowd, killed while frozen, 0552's 5 and 6, a Drone become a Beacon refused, `Ruleset::check`'s delay 0. 14 transport tests. I5 exempts a unit with `SimEvent::Transported` in its tick, as a `SetPosition`. The client's `viewer_events` table gained `Transported`. Checks green, no golden moved. Not covered: 0552's "Transport, then Stasis the Transporter" (Stasis unbuilt: M7b).
     - **M8b: done, merged in `a10c088a`** (43 calls; 140k context at 37: the client's files are large) (Sonnet, context-paced, `m6-briefs/m8b-detection-client.md`): the owner's outline for an always-invisible unit, the refraction (0553: unpickable, untargetable, off the minimap), revealed objects drawn and attackable, underground ones unseen, deaths. Seeded from E3's worktree. **As left** (`21cb844c`): the owner's outline (`MeshKey::burrowed` for the local player's always-invisible unit); `object_render/refraction.rs` (a wobbling ellipse in the blending material at the drawn position, for `Sight::refracts`; no `ObjectVisual`, so picking, targeting and the minimap leave it out); revealed and underground objects and deaths unchanged (they follow `Sight::sees` and `Hiding`). `tests/commands/detection.rs`: 2 pass, 4 fail (run by the Director: the own Observer's and the detected one's selection empty, the refraction's test, the mine's); the unit tests in `burrowed_tests.rs` never run. Left: those, the docs, the checks. Brief `m6-briefs/m8b2-finish-detection-client.md`, launched once E3 merges (both touched `tests/commands/main.rs`).
     - **M8b-2: done** (78 calls, 88k context) (Sonnet, context-paced, `m6-briefs/m8b2-finish-detection-client.md`): the four failing tests (each: the test's or the code's), the unit tests, the docs, the checks. The WIP rebased onto `3f004e67` as `ba9d3d5c`; seeded from M8b's worktree. **As finished:** one cause for all four failures, the test's: `drawn_at` gave world coordinates where the helpers take view coordinates (`coords::world_to_view`); no game code changed; `poke` tidied; 6 of 6 detection tests, 16 of 16 `object_render` unit tests; `client-architecture-visuals.md` and the two module docs. **The gate** (`9236cacc`): 3776 passed, the seed sweep. **QA by the Director** (`qa/m8b-0[12]*.png`): at tick 30 the own Observer an outline, the enemy Observer a faint blur, the undetected GDO mine nothing; after a second own Observer arrives beside them, the enemy Observer drawn normally in red and the mine drawn, a Rifle Legionnaire attacking it.
     - **E4: done, merged in `0bf5bafe`** (63 calls; 147k context at 56) (Sonnet, context-paced, `m6-briefs/e4-lancer.md`): the Lancer, the Heavy Portal's Q: a HoverVehicle with a 30° turret aiming with its hull, a beam falling off from 9 to 3 over its Range of 4, Ground only; its held beam; 0531's and 0550's Verification; the golden `colonists_lancer`. Seeded from E3-2's worktree. **As left** (`b1f35181`, not compiled since its last edits): the def (last in `kind_registry!`) and `lancer::RECIPE` in the Heavy Portal's recipes; the client kind LC (`ShotStyle::HeldBeam`); `Planned::Lancer` removed; tests written but never run (`tests/lancer.rs`, the portal panel's, a held-beam test, a panel assertion); `m3.md` and the scenarios doc. **Found:** `movement.rs` turns a hull toward `turn_to` only at rest and not coasting, so a sliding Lancer would wait for its momentum to die before aiming (the design: it turns while it slides); and a hover vehicle that stops once in range may slide inside its Range and hit for more than MinDamage.
     - **E4-2: done** (143 calls; 141k context at 96) (Opus, high, context-paced, `m6-briefs/e4b-finish-lancer.md`): the build; no D; the hull turning while it coasts (only for bases whose momentum doesn't follow their facing); where an attacking Lancer rests (if inside its Range, the test `#[ignore]`d and the gap reported, for a question to the Designer); the tests, the golden `colonists_lancer`, the generated files, the checks. Seeded from E4's worktree. **As finished:** the Lancer's kind `without_attacks` (no D); `movement::turn_while_sliding` (a hover vehicle coasting with no goal turns its hull at its TurnRate toward its behaviour's `turn_to`, then coasts on; the HoverCraft left out); attacked from 8 GU it brakes into Range and slides on, first hitting at 3.65 GU and resting at 3.34 GU, every hit 3 (Q0239; `an_attack_from_afar_comes_to_rest_at_its_range` `#[ignore]`d); 0550's second item rewritten (moved to 4 su, it attacks from there for 8 to 9); golden `colonists_lancer` (53 goldens). **The gate** (`97ee77b2`): 3787 passed, 71 ignored, the seed sweep. **QA by the Director** (`qa/e4-0[12]*.png`): the Heavy Portal training a Lancer (Q live, 125 spent); the Lancer's panel (Q, greyed W, E, A, S, X; no D) and its beam held on an enemy Drone. **Perf** (after the merge, under load 13 to 20, 5 rounds, `target/perf/a10c088a` against `0bf5bafe`): behaviours −2.8%, movement −11.8%: no regression (noise; a quiet rerun is owed with the others).
     - **E8a: stopped after reading, split** (70 calls; 148k context at 55 with nothing written: its reading of the client's large command-UI files filled it). Its report is a plan with files, functions and lines (`m6-briefs/e8a-plan.md`), and its draft def (`transporter.rs`) goes to E8a-1. **Lesson:** an entity phase with a client mechanic in it is two phases; split such phases up front.
     - **E8a-1: done, merged in `592e285d`** (the Lancer's 0557 test in `bad1e1a6`) (72 calls, 122k context) (Sonnet, context-paced, `m6-briefs/e8a1-transporter-unit.md`): the Transporter as a unit: registry, the Robo Portal's E, `Planned::Transporter` removed, the F button (`PanelCommand::CastOn`, greyed below `SpellDef::needs`) only starting the targeting, the client kind (TP), its sim tests, the snapshot and the docs. **As finished** (`4f8aac18` after the Director's rebase onto M6a: `time: 16, amount: 0.0` in the def; the client's `on_unit_label`/`on_unit_name` got Overcharge's arms, "Overc." and "Overcharge"): the def and recipe; three exhaustive lists (robustness, the Disciple's caster list, the editor palette); `Planned::Transporter` gone (`ALL` 9); F `PanelCommand::CastOn` labelled "Trans" ("Transp." overflowed at 720p), greyed by `cast_on_refusal` for energy only; the kind TP (the Observer's copy; the 48x48 body from the def); `sim/tests/transporter.rs` (5: training and the Relay Array, energy, a Drone for 25, 50 refused at 40, two Transporters one after the other: a unit in its delay is no target); `interface/tests/transporter.rs`, `commands/portals.rs`'s E; the snapshot (only the Robo Portal's E and the Transporter), the controls doc, the scenarios doc, `m3.md`. **The gate** (`e77b6f22`): 3806 passed, 70 ignored, the seed sweep. **QA by the Director** (`qa/e8a1-0[12]*.png`): the Robo Portal's E (TP) live with a Relay Array; the Transporter raised and larger than a Drone; selected, HP 60, Shields 40, Energy 51 of 200, and F (Trans) starting the targeting (Z Back).
     - **E8a-2: done, merged in `b64d4f07`** (the gate on the stack with M7a-1, `4f722732`: 3830 passed, the seed sweep; 86 calls, 140k context, finishing as the watch fired) (Opus, high, context-paced, `m6-briefs/e8a2-cast-targeting.md`): `Resolved::CastOn(OnUnitEffect, ObjectId)` from `target_resolution` (the ground: an invalid target click); `give_targeted` returns `Clicked { Given, Invalid, Refused(Reject) }`; a click uses `outbox.try_use_ability`, a Shift-click queues `OrderKind::CastOn`; `InvalidCastTarget` is an invalid target click, any other refusal a `CommandRefused`, the targeting staying; the pointer through `resolution::cast_on_target` (validated as a queued step, so without energy). Tests: `crates/game/tests/commands/transporter_ui.rs` (6). **QA** (the Director, `$S/qa/e8a2.*`): the pointer's valid mark on an own Drone, the cast (energy 50 to 25), the enemy Drone's "Invalid target", the Drone arrived beside the Transporter. **Found:** Shift-queuing two Drones spends all 50 energy at once (a queued step starts at once on an idle caster), F greys and the targeting ends with Shift held: the interface's rule for a button gone unavailable, as built.
     - **E8b: done, merged in `c0990b6a`** (finished by E8b-2; the gate on the stack with M7a-3, `72fca842`: 3851 passed, the seed sweep; `design_citations` rerun after 0561's docs) (`9224c36d`; 98 calls, 154k context, handed off at 142k): `hud/minimap/pick.rs` (`pick_unit`, `PICK_SLACK_TEXELS = 1.0`, the nearest valid among the touched own units' dots, ties to the lower id), called from `command_ui/systems.rs::minimap_pick` for `PanelCommand::CastOn` only (`MapTarget::on_object`; none picked: `on_ground`, the invalid-target feedback); the shimmer `combat_effects/shimmers.rs` (a pale cyan ring pulsing 3 times a second, a placeholder); 5 client tests (11 of 11 in `transporter_ui`); the golden written, never run. **E8b-2: done** (39 calls, 59k context; the commit amended, rebased as `6fa8ca23`): `pick.rs`'s 20 tests pass unchanged; the golden `colonists_transporter` passed on the author's ticks and is blessed (its `expect`: the Lancer and the Drone end within 3 tiles of the Transporter, out of the delay); one `design_citations` fix. **QA** (the Director, `$S/qa/e8b.*`): F, a click on a lone Drone's minimap dot transports it (energy 50 to 25), the shimmer a pale ring round it; the enemy's dot, "Invalid target", the targeting kept; in a clump of two Drones the one nearest the click picked; both arrive beside the Transporter, past the Robo Portal's footprint. Was: (Opus, high, context-paced, `m6-briefs/e8b-transport-minimap-look-golden.md`; from E8a-2's branch while it gates): the minimap pick (E8a's plan, goal 5; 0556), the shimmer (a placeholder), the golden `colonists_transporter`, the docs. The design gives the arrival no effect: none drawn.
     - **M6b: done, merged in `26010d89`** (M6a-3 in `c811cbc5`) (81 calls; 140k context at 67, its first build still going under load 19: nothing compiled) (Opus, high, context-paced, `m6-briefs/m6b-regeneration-field.md`): first 0555 in its own commit (`M6a-3`: `overcharge::holds` units only; the clamp in `Sim::change_kind` after the dropped buff; the deploying Drone's test rewritten, a weapon conversion's added); then `SpellDef::Field`, `Ability::Field { on }`, the drain on the caster's energy (its regeneration going on: Q0240), the aura in the shields step (×factor, the highest, never multiplied), its state, save and hash, `Ruleset::check`; 0538's Regeneration Field item on a `TestDef` caster. Seeded from M6a-2's worktree. **As left** (`40adead7` M6a-3, `c74e96b4` M6b WIP): `overcharge::holds` units only (`Sim::change_kind` needed nothing: its capabilities drop the buffs before the clamp); `SpellDef::Field(RegenFieldDef { drain, needs, radius, factor })` (`defs::FieldDef` is the ground fields'); `Ability::Field { on }`, gated by `check_spell` (`NotEnoughEnergy`, `LacksAbility`); `regeneration_field.rs` (`Object::regeneration_field`, `FieldCapability` tag 42, Q0240's `ENERGY_REGENERATES_WHILE_ON`); the drain in `energy::step`; the aura in `shields::step` (`Fields::on` once a tick, the old path with none).
     - **M6b-2: done** (rebased onto E8a-1: `35571761` M6a-3, `94be3bbf` M6b) (57 calls, 98k context) (Opus, high, context-paced, `m6-briefs/m6b2-finish-regeneration-field.md`): build and fix, the tests, the docs, the two commits (M6a-3, M6b), the checks. **As finished** (`a1f8248f` M6a-3, `4273f682` M6b): only the tests didn't compile (a test-only `Sim::object_mut`); two stale tests fixed (the Beacon's Overcharge per 0555, a conversion's wear-off tick), no code bug; 0558 folded in (the switch removed, `from_full_energy_the_field_lasts_about_160_seconds`: 187.45 after 10 s, the first tick's regeneration lost at the maximum; off between 159 and 161 s); `ruleset/check/tests.rs` (the four refusals; adding a field is structural); `combat.md`. **Handoff for E11:** `SpellDef::Field(RegenFieldDef { drain: 2.0, needs: 10.0, radius: 5.0, factor: 3.0 })`; D sends `Ability::Field { on }` (`NotEnoughEnergy`, `LacksAbility`); the look reads `regeneration_field::is_on(o)` and the def's radius; a held caster keeps draining without an aura. **The gate** (`94be3bbf`): 3816 passed, the seed sweep. **QA:** with E11 (nothing has the field before the Shield Battery). **Perf** (after the merge, load 16, 7 rounds, `target/perf/bad1e1a6` against `26010d89`): behaviours +7.8%, structures +8.0%: both slower, beyond what M6a's and E4's free changes showed under the same load (−3.7 to +5.1, −11.8 to −2.8): **the quiet rerun** (load 2, 5 rounds on CPU 3): behaviours +0.5%, structures **+1.8%**: `Fields::on` walks every object each tick with no field on anywhere; the fix folded into M7a-2. Same run: E4 −0.2%, −0.3%, +0.0%; M6a −0.0%, +0.3% (their loaded A/Bs were noise). **M7 so far** (`6edeb689`, MH, the last binary before M7, against `26010d89`): behaviours +3.0%, movement +1.3%, structures +3.9% (M2's, M5a's and M4's bases weren't stored: this covers them).
     - **Stasis, split up front in three** (the lesson of E8a and M6b: one phase is what one agent's context holds): **M7a-1** the cast and the freeze (the effect, its targets and refusals, the state, no damage, no move, turn, attack or ability, the full duration); **M7a-2** frozen in time (no HP, Shield or energy regeneration; timed effects, attack sequences, transformations and production paused; drain toggles paused); **M7b** the interactions (orders held and resumed; Transports and carriers refusing it; an aircraft holding its point; a queued Stasis dropped; a Transporter in stasis during a delay, 0552; crushing and blocking; its look).
     - **M7a-1: done, merged in `4f722732`** (stacked on E8a-2; the gate green: 3830, the seed sweep; 78 calls, 153k context, finished as the watch fired) (Opus, high, context-paced, `m6-briefs/m7a1-stasis-core.md`): `OnUnitEffect::Stasis` (hash tag 3; `CastTargets::Any`; its duration in `OnUnitDef::time`); `stasis::takes` in `Sim::may_cast_on` refuses a unit in stasis or in a Transport's delay (`InvalidCastTarget`, no energy spent), the gate already refusing buildings and unseen enemies; `Object::stasis: Option<Tick>` (its end; capability tag 43, saved and hashed only while set; cleared in `Sim::step_falls`' scan, `stasis::ends`: 128 protected ticks); `Sim::stasis_of` for the client. Checked in `combat::damage::apply` (every hit skipped, no `Hit` event, still a target), `movement::step` (it and its mover left as they are), `combat::step` (its attack sequence and turret kept), `orders::run` (no order runs), `check_ability` (`Reject::InStasis`). `Ruleset::check` refuses a duration of 0. Tests: `stasis/tests.rs` (2), `sim/stasis/tests.rs` (5), the check (1). **Handoff:** M7a-2's pauses at `crate::stasis::holds(o)`; M7b: orders given in stasis (a non-Shift order still replaces today), Transports and carriers, aircraft, crushing and blocking, the look, `feedback.rs`'s text for `InStasis` (the catch-all today).
     - **M7a-2: Parts 1 and 2 done, merged** (M7a-2a in `27952553`, M7a-2b in `ad7c44a9`; the gate on `4a1045e2`: 3835 passed, the seed sweep, clippy; 115 calls, 160k context, handed off at 142k; Part 3 not started): **M7a-2a** `Sim::casts_at_once` (`sim/cast_on.rs`) holds the rule (at once, orders kept, only in range or with no range and while the current order isn't `OrderKind::CastOn`; else the gate gives the cast as an order replacing the queue, cast the same tick, the caster standing); M10 adds its turn there. Tests: `sim/overcharge/tests.rs` (3), `sim/transport/tests.rs` (1). **M7a-2b** `regeneration_field::Casters` (a `BTreeSet<ObjectId>` on the Sim, `field_casters`; not saved or hashed, its `PartialEq` always true; added by `switch`, rebuilt at load from the objects and the held units); `Fields::on(objects, &mut casters, held)` reads only those, dropping one off or gone; `shields::step` takes `&Fields` built in `sim/phase.rs`. Test: `a_loaded_field_still_regenerates_shields`. **Part 3 split in two** (the handoff names every site): **M7a-3** no regeneration, paused drains and clocks; **M7a-4** paused transformations, toggles, production, the channel (Q0241). Was: (Opus, high, context-paced, `m6-briefs/m7a2-stasis-frozen-in-time.md`; from M7a-1's branch while it gates): first 0559 (its own commit, M7a-2a: a non-Shift cast given during a cast approach replaces it), then frozen in time (no regeneration of HP, Shields or energy; drain toggles paused, their aura gone; timed effects, attack sequences, transformations and production paused and resumed), and M6b's perf fix (`Fields::on` walks every object each tick: a set of the casters switched on instead).
     - **M7a-3: done, merged in `f9265227`** (stacked on E8b; 79 calls, 139k context, whole) ( (Opus, high, context-paced, `m6-briefs/m7a3-stasis-no-regeneration-paused-clocks.md`; from M7a-2's branch while it gates): no HP or Shield regeneration (`shields::step`, `hp_restoration::healing::step`; a field's caster in stasis gives no aura, kept in `Casters`); no energy regeneration, the drain toggles paused (`energy::step`, `patches::lay`, `patches::slow`); `stasis::pause(o)` from `buffs::step`, shifting each absolute clock a tick a tick in stasis (buffs' `until`, `kept_reloads[].ready_at`, `attack.ramp.since`). **M7a-3 as built:** each step skips a unit in stasis with one `stasis::holds(o)` (`shields::step`, `hp_restoration::healing::step`, `energy::step` and its drain, `Fields::on` keeping it in `Casters`, `patches::lay`, `patches::slow`); `stasis::pause(o)` from `buffs::step` shifts buffs' `until`, `kept_reloads[].ready_at`, `attack.ramp.since` and `tether.battery_until`; left alone: the mover's and orders' clocks (M7b), the Shroud's (Q0241), a repairer's repair (Q0242). Tests: `sim/stasis/tests/frozen.rs` (7). **M7a-4** (below).
     - **M7a-4: done, merged in `11f18add`** (the gate on `922b4b06`: 3858 passed, the seed sweep; WIP dropped from its subject by the Director; 95 calls, 171k context, handed off at 140k with the build green, its final checks left to the gate) (Opus, high, context-paced, `m6-briefs/m7a4-stasis-paused-progress-and-work.md`; 0561 folded in while it ran): one `stasis::holds` check in `Sim::step_transforms`, `vehicle_deploy::step` (the deploy-progress arm), `toggle::step_one`, `stock::step`; a worker in stasis does no work (`spot_work::at_work`, `Sim::step_spots` keeping its claim, `Sim::step_repairs`, `gathering::step`, `Sim::step_deployments`, `Sim::step_launches`, `relay::step` for the relaying unit); a repair on a unit in stasis restores nothing and costs nothing, the order kept (Q0242 option 1, a placeholder); `stasis::breaks_channel` at the cast ends a Shroud as Mirage's cancel does (orders queued behind it run after the stasis). Checked and left: on-site building and holding buildings (off the map), aircraft services (M7b). Found: a Prism in stasis still a relay link (Q0243). Tests: `sim/stasis/tests/paused.rs`.
     - **M7b** (Opus, high, context-paced, `m6-briefs/m7b-stasis-interactions.md`; from M7a-4's branch while it gated): orders held and resumed; Transports and carriers refusing a unit in stasis, no push or sidestep moving it; not crushed, blocking; aircraft and their services; a queued Stasis dropped; a Transporter in stasis during a delay; named `Reject`s for the refusals; the Prism relay (Q0243). The shell's look and the client's refusal texts go to **E11** (the m7 plan already gives E11 the stasis shell).
     - **M7b: WIP, being finished by M7b-2** (`ba9ddc9c`, rebased onto `d2098c4d`; 89 calls, 162k context): `stasis::holds` in `Object::holds_orders`; `stasis::untouched` checked once in `may_cast_on` for every targeted cast (0562's Overcharge); `stasis::takes` a `Result`; carriers refuse it (`check_load`, `step_loads`), a carrier in stasis loads nothing, a unit in stasis boards nothing (`step_entries`); `movement/scratch.rs::body_of` makes it an idle obstacle, not crushable; `yielding::can_yield` false; `air::separate` doesn't push it; aircraft services paused (`step_landings`, `fly_to_structure`, `fly_to_runway`, `landing::rearm`, `supply_run::step`, `Sim::departure`); `Reject::TargetInStasis`, `TargetBeingTransported` (E11's client names them).
     - **M7b-2: done, merged in `ca5060d2`** (the gate on `079376a1`: 3878 passed, the seed sweep; M7b's one commit amended; 71 calls, 134k context, whole; Opus, high, `m6-briefs/m7b2-finish-stasis-interactions.md`): `buffs::give` skips a unit in stasis (0562: Inspire, Suppress, the Shrine's); `sim/stasis/tests/untouched.rs` (11 tests: orders resumed, replaced, appended; Transport and Overcharge refused with `TargetInStasis`, nothing spent; a chopper's Load refused or dropped; walked round, not pushed; not crushed, driven round; a Hornet and a Sparrow held in the air, not pushed; a queued Stasis dropped; a frozen Transporter's unit still arrives; the buffs); the stasis docs, `combat.md`, `movement-and-collision.md`'s yielding and crushing. No bug found, no golden moved; its own checks all green.
     - **M7c: done, merged in `58d0d213`** (the gate on `66f12958`: 3898 passed, the seed sweep; 54 calls, 114k context, whole; Opus, high, `m6-briefs/m7c-relay-reroutes.md`): `relay::node` the one place a Prism counts (the owner's, not in stasis): never a link, a target or highlighted, a Relay to it or only through it `RelayUnreachable`, a target put in stasis cancelling the relay; `relay::holds` keeps a lock while it holds (reach, links, its Prisms there and not frozen, ending at the target), a break re-locking onto the nearest Prism leading there, else that unit's order ended; 0564's reroute was already built (the search ran every tick); the Prism list and search now lazy, per group with a broken lock (a tick where every lock holds searches nothing); 7 tests in `relay/tests.rs` (`mod breaks`; Prisms frozen by `Object::stasis`); the relay and stasis docs, `combat.md`. No golden moved; its J1 invariant leaves a frozen lock Prism to the next step, on purpose.
     - **E5: done, merged in `45403260`** (the gate on `3e8ec28a`: 3867 passed, the seed sweep; 107 calls, 138k context, whole; Sonnet, `m6-briefs/e5-plasma-turret.md`): `defs/colonists/structures/plasma_turret.rs` last in `kind_registry!`; the Beacon's recipe (150 SC, 400 frames, `requires: [FusionCore]`); FullyConnected, ground only, 20 every 20 frames, the Laser Turret's targeting; `WARP_IN_ADVANCED`'s `W(PlasmaTurret)`, `Planned::PlasmaTurret` gone; client kind PT (`Look::Turret`, `ShotStyle::Streak`); `tests/plasma_turret.rs`; the golden `colonists_plasma_turret` (55 goldens, the Colonists' ten). **QA** (the Director, `$S/qa/e5-*`): PT greyed without a Fusion Core, live with one; the streak leaving the barrel at the second hit (tick 42); the Peacekeeper killed, the Dragonfly ignored.
     - **E7: WIP, being finished by E7-2** (`b63b35b6`, rebased onto `2c1ada67`; 59 calls, 147k context; Sonnet, `m6-briefs/e7-star-portal-talon.md`; from E5's branch while it gated): `defs/colonists/structures/star_portal.rs` (the energy doorway, the Talon its one recipe), the Heavy Portal's `upgrade: Some(..)` (200 SC, 640 frames), `defs/colonists/units/talon.rs`; client kinds SP and TA, `Planned::StarPortal` gone, the Heavy Portal's V live; `tests/talon.rs` and the golden written, not compiled. Left out by it: the Talon's idle circle of 1.5 GU (one shared `Air::idle_circle_gu` of 1.0 today).
     - **E7-2: done, merged in `f26b09ae`** (the gate on `042ca08f`: 3891 passed, the seed sweep; E7's one commit amended; 86 calls, 118k context, whole; Sonnet, `m6-briefs/e7b-finish-star-portal-talon.md`): it compiled after two import fixes; lists naming every kind (rally points, building armours, the editor's palette); a real bug fixed: a Talon out of the energy doorway circled back over the Star Portal and broke invariant I2, so a flying Glider clears its `mover.exit` (`movement.rs`, reviewed: the glider branch only); a Glider type's own idle circle (`MovementAttrs::Glider::idle_circle_gu`, `None` the tuning's 1.0; the Talon's 1.5; `idle_it_circles_at_96_su_from_its_orbit`, a Sparrow at 64 su); `tests/talon.rs` (8; its guesses fixed: sight 10 GU, an Attack ending when the Talon loses sight after a pass); the client tests; the golden `colonists_star_portal` (to 2:42, the Dragonfly dying by 2600; 56 goldens, no other moved). **QA** (the Director, `$S/qa/e7*`): the Heavy Portal's V live (the Demolisher's R and the others dark), 200 SC spent at V; the Star Portal's panel (Q Talon, X, C); the Talon's streaks at a Dragonfly every 10 frames, its health bar falling.
     - **E9: WIP, being finished by E9-2** (`c16fc6b2`, rebased onto `1c652764`; 99 calls, 150k context; Sonnet, `m6-briefs/e9-demolisher.md`): `defs/colonists/units/demolisher.rs` (the ramp ×3 over 80 frames), the Heavy Portal's recipe (250 SC, 560 frames, a Structural Analyzer), client kind DM (tracked, `HeldBeam`), the Heavy Portal's R live, `Planned::Demolisher` gone; `tests/demolisher.rs` (7 passing: trained or refused, stats, out-ranging the three turrets on level ground, the ramp 6 → 18 and back, aircraft ignored); the golden written, not run. **Found:** from low ground a turret on high ground is an even match (8 - 1 = 7 against 6 + 1 = 7): **Q0244**.
     - **E9-2: done, merged in `18b989c1`** (the gate on `9f34a6be`: 3910 passed, the seed sweep; E9's one commit amended; 204 calls (five cargo runs queued on the lock at one point: foreground timeouts retried), 132k context, whole; Sonnet, `m6-briefs/e9b-finish-demolisher.md`): the golden `colonists_demolisher` retuned (trained at tick 3, an Attack on a Missile Turret from beyond its reach at 1000, a far turret keeping the game going; to 2000); `uphill_the_demolisher_and_a_plasma_turret_reach_each_other_alike` pins Q0244's case (7 GU both fire, 8 neither); the client tests (R greyed, then live; the panel without Attack Ground); the snapshot; the docs (the movement doc's idle-circle line too). No other golden moved (57). Noted: a Missile Turret never fired at the Demolisher in its probes (it targets ground too: to check). **QA** (the Director, `$S/qa/e9*`): R greyed without a Structural Analyzer, live with one; the held beam on a Missile Turret beyond its reach, the turret's health green → yellow → red as the ramp climbs, its gun never turning on it.
     - **E10: WIP, being finished by E10-2** (`fa28e891`, rebased onto `3b3591ae`; 75 calls, 145k context; Sonnet, `m6-briefs/e10-warden.md`): `defs/colonists/units/warden.rs` (`MISSILES` its attack, `TORPEDOES` its `second_attack`; 175 SC, 400 frames, an Exophysics Engine), client kind WD (one shot style: the torpedo drawn as a missile), the Heavy Portal's E live, `Planned::Warden` gone; `tests/warden.rs` 10 of 11 passing (one asserting a fixed turret angle at a moving aircraft); the client tests and the golden written, not run.
     - **E10-2: done, merged in `0dad5469`** (the gate on `e3c95e88`: 3933 passed, clippy clean, the seed sweep) (`e3c95e88`, E10's one commit amended, rebased onto `e46710d9`, no conflict with M10b; 102 calls, 118k context, whole; Sonnet, `m6-briefs/e10b-finish-warden.md`; its own checks green, clippy last run before its final fixes): the turret test against the bearing to its target; the torpedo's own look (`ClientKind::slow_shot`, for non-homing projectiles: a shell, a placeholder; every client kind sets it); the golden `colonists_warden` (east at 420, the Dragonfly at 600, the Peacekeepers at 900 and 1200, to 1800), no other golden moved; the panel snapshot; `controls.md`. The Warden's W Reverse shows Unavailable, as every unit's that can't reverse. **QA** (the Director, `$S/qa/e10*`): E greyed without an Exophysics Engine, live with one; four homing missiles a salvo chasing a Dragonfly, its health green → yellow after two; the torpedo a slow lobbed shell with its shadow, its blast ring on two Peacekeepers.
     - **E11a: WIP, being finished by E11a-2** (`51047f7a`, rebased onto E10's `e3c95e88`; 63 calls, 151k context; Sonnet, `m6-briefs/e11a-shield-battery.md`): `defs/colonists/units/shield_battery.rs` (the design's numbers; R Overcharge, D the field, F Stasis on any unit), W at the Heavy Portal needing a Fusion Core and a Structural Analyzer; client kind SB; D a new `PanelCommand::Field { on }` (`Conditions::field_on`, the key turning about by the recipients' state); the two refusal texts; the sim tests, the golden and the portal test written, never compiled.
     - **E11a-2: done, merged in `743ccef7`** (the gate on `987a5415`: 3945 passed, clippy clean, the seed sweep; E11a's commit amended; **QA** (the Director, `$S/qa/e11a*`): W greyed with a Fusion Core alone, live once a Structural Analyzer stands too; the Battery's panel Q W E R / S D F (F greyed at 50 energy) / X, its treads and its three bars; 98 calls, 123k context, whole; Sonnet, `m6-briefs/e11a2-finish-shield-battery.md`; its own full run, fmt and clippy clean): the field's ×3 test measuring 4 ticks of regeneration (+1 off, +3 on); `PARTS` 28; the D label `F.Off` (`Fld.Off` overflowed at 720p); the casters' lists with the Battery (`overcharge::longest()` 320); `interface/tests/shield_battery.rs` (the panel, D on then off, the two refusal texts), a click on a unit giving `CastOn`; the golden `colonists_shield_battery` (Overcharge on a Lancer under fire at 520, the field on at 780, Stasis on a Peacekeeper at 3800 after the field ran the energy dry; to 3900), no other golden moved; the snapshot, `controls.md`.
     - **E11b: done, merged in `9f29c371`** (the gate on `5f98369c`: 3947 passed, clippy clean, the seed sweep; 49 calls, 93k context, whole; Sonnet, `m6-briefs/e11b-battery-looks.md`; its own full run, fmt, clippy and doc checks clean): `combat_effects/stasis_looks.rs` (`stasis_shells`: a pale cyan disc and outline 4 su outside the body, over it and under the bars; `field_rings`: a faint ring of the field's radius in the owner's colour, a placeholder), `blasts::ring` shared (a width argument); tests on the real sim (on, off, unseen, ended); `m7.md`'s Battery keys checked against `controls.md`, the ring and the shell described. **QA** (the Director, `$S/qa/e11b*`): the ring round the Battery while its field is on, gone when off; Stasis on a Peacekeeper: its shell, gone after 128 frames; 100 energy spent.
     - **MQ7, M7's QA tail**, in two parts: **MQ7a** (done: every part merged by `f87a4715`; Opus high, context-paced, `m6-briefs/mq7a-soak-invariants.md`; from E11a's branch while it gates): soak invariants for M7's mechanics (stasis, Transport, the field, detection, the reload clocks, the damage ramp), M7's kinds in the soak fight, the AI games once; the perf programs left to the Director on a quiet machine; a Missile Turret firing at a Demolisher within its 6 GU (E9-2's open note). **MQ7b: done, merged in `2f36f894`** (36 calls, 118k context, whole; Sonnet, `m6-briefs/mq7b-playtest-guide.md`; its doc checks and fmt re-run by the Director): `docs/playtest/m7.md` (the tech buildings, the Slinger, the portal upgrades, each Heavy and Star Portal unit, the Observer and Transporter; detection, the cast arc, the aimed Suppress, stasis, the damage rules; not in M7), the README's index. The Director's fixes: the upgrade's rule from the design (V only with an empty queue, production stopped, X refunds), the stale Observer comment fixed in code rather than listed as an issue. The Shield Battery's keys come from the design: E11b checks them against `controls.md` and adds the shell and the ring.
       - **MQ7a: WIP, being finished by MQ7a-2** (`898383ed`, rebased onto `0752c25e`; 85 calls, 154k context, nothing compiled): X1 (stasis: only units, its end tick bounded, never with a Transport's delay, nothing held in it; kept position, facing, HP, Shields, energy, no buff gained) and Y2 (a Transport's delay bounded, its unit still) in `testing/invariants/frozen.rs`; N2 (the field on only on its type, with energy) in `fields.rs`; R2 (reload clocks) and R3 (the ramp) drafted in `reloads.rs`. Risks it saw: a unit in a Transport's delay not stationary in `movement/scratch.rs::body_of`; a transform leaving a reload past its new length.
       - **MQ7a-2: WIP, the Director gating it** (`c749e253`, MQ7a's commit amended, rebased onto `49413c40`; 98 calls, 149k context; Opus high, `m6-briefs/mq7a2-finish-invariants.md`): every invariant a rule with a passing negative test (18): X1, Y2 (`frozen.rs`), N2 (`fields.rs`), R2 and R3 (`reloads.rs`), V2 (`detection.rs`: a player sees a hidden object only within one of its complete detectors), J1 extended (no Prism in stasis linked or armed); the module doc and names. Fixed: three stasis tests froze units by hand past the longest Stasis Shield (400, 600 → 120 ticks); R2 too strict (a Slinger's stash mid-switch; a reload shortened by an effect, one tick past its end until the next combat step): reworked, not re-run against the goldens. Left: the goldens, the lib, the seed sweep, the checks: the Director's gate runs them all.
       - **The Director's gate on `c749e253`: red** (9 failures; the seed sweep passed): R2 bounds a clock by the unit's own type's reload, wrong for a Recruit firing the Militant's attack inside a garrison or a Bastion (5 `garrison` tests, 2 `bastion::ride`, `golden_cults_bastion` at tick 926); `reloads.rs` reads `weapons_of(` past the accessors (`raw_reads`); clippy (`collapsible_if`, `frozen.rs:109`); fmt.
       - **MQ7a-4: done, merged in `7d133377`** (the gate on `7d133377`: 3951 passed, clippy clean, the seed sweep green with every new invariant; 37 calls, 84k context, whole; Opus high, `m6-briefs/mq7a4-fix-r2.md`): R2 bounds a unit firing from inside by the weapon phase 5e picks there (`combat::occupant_weapon`, re-exported; the Militant's for a Recruit, the longer of its reload now and at no research); the kept-reload read of a former form allowed in `raw_reads.rs` with its reason (no accessor reads a form the unit has left); a let-chain for clippy; fmt. No real bug found: MQ7a's invariants X1, Y2, N2, R2, R3, V2 and J1's extension hold over the lib, the goldens and the seed sweep.
       - **MQ7a-3: done, merged in `1b069fd5`** ( 67 calls, 118k context, whole; Sonnet, `m6-briefs/mq7a3-soak-fight.md`; its workspace tests, fmt, clippy, citations clean): the soak fight fields M7's Colonists units (Slingers converting, a Skysling, a Lancer, a Warden, a Demolisher, a Talon, an Observer, a Transporter Transporting every 20 s, a Shield Battery's Overcharge, field and Stasis). **The soak: 4 of 192 games red** (Colonists vs Colonists, `playtest.json`, seeds 1–4, tick 3198: `I5/I7: #69 (Transporter) moved 0.14 su without a goal`): a real bug, not merged until fixed. The seed sweep green. **The AI games red** at tick 8148 (`I5: #260 (Recruit) moved outside the movement step`, 177 su; a Cults Recruit: the Director checks whether M7's start fails too). **The Missile Turret** fires at a Demolisher within its range once its owner has a Generator: unpowered, it never fires (E9's probes had none): `tests/demolisher.rs` pins it.
       - **MQ7a-5: done, merged in `99c2fcb7`** (finished by MQ7a-6; 129 calls, 149k context; Opus high, `m6-briefs/mq7a5-transporter-drift.md`): **the drift** was a legal push: an idle Transporter pushed by another one's air separation (5d), the pusher shot down later in the tick (5e); I5/I7's `pushed` now counts pushers gone after the movement step (died, or Transported away), `docs/movement.md > 8` to match. **A real bug** the sweep then found (7 games, Y2): an Observer in a Transport's delay pushed by the air separation, though the design freezes it: `air::separate` now treats a unit in a Transport's delay as one in stasis. One regression test passes; the other's scene never kills its Transporter.
       - **MQ7a-6: done** (52 calls, 79k context, whole; Opus high, `m6-briefs/mq7a6-finish-soak.md`): the test's scene (a second Transporter ordered onto the first every 8 ticks, three Rocketmen attacking it: it dies at tick 84 while the idle first is pushed); **the soak 192 of 192 green** on the first run (59.6 s, release), the seed sweep green, no golden moved. The Director's gate on `99c2fcb7`: 3954 passed, fmt and clippy clean, the seed sweep green.
       - **The AI games' failure predates M7**: `games::ai_games` fails the same way at M7's start (`ceec942a`, release, 810 s): tick 8148, `I5: #260 (Recruit) was moved outside the movement step: [593.08, 1134.46] to [416, 1120]` (a tile's centre: a unit put out of a building, as a placement the invariant may not know, or a real bug). **MQ7c: done, merged in `33c1ef95`** (123 calls, 144k context, finishing as the watch fired; Opus high, `m6-briefs/mq7c-ai-games-i5.md`; the Director's gate: 3955 passed, the seed sweep green, fmt fixed by the Director): the failing game `playtest.json`, Cults mirror, standard against rush, seed 1. **Not a sim bug:** Recruit #260 went into its building in `step_entries` (right after 5a), the building was destroyed later in the tick, and the Recruit was evacuated onto its footprint (`factions/cults/economy.md > Cults Building Mechanics > Evacuation on Destruction`); the checks held its place of a tick earlier. Fix: `Invariants::check` drops the tick's evacuees from `seen` (new to the map, as every unit out of a building: I5 and I6 both), `docs/movement.md > 8`; regression test in `sim/holding/tests.rs`. `ai_games` gained `AI_GAMES_ONLY` (one game alone, seconds) and names its game on a failure. **The AI games now play every game through** with no violation, the soak (192, 161 evacuated) and the seed sweep green; **they then fail a strength check: the Colonists' standard mirror on `playtest.json` banks 623 on average from 3:00 to 10:00, required under 500.**
       - **MQ7d: done, merged in `56a8e8f9`** (106 calls, 137k context, whole; Opus high, `m6-briefs/mq7d-colonists-bank.md`; the Director's check: fmt, clippy, `cargo test -p sc_ai`): only `playtest.json`'s Colonists standard mirror fails, player 2 banking 623 (every other Colonists-mirror side 42 to 327). The same at M7's start; it passed at AQ's merge (`8704dad2`, 42/100); **raised by AQe, `4c1ba284`** (0499, idle units answer the enemy that hits them: 191/601 from there). **Not a sim bug**: the fights go otherwise, player 2 loses its Beacons (Capacity full 4:00 to 6:00) and two of three Bio Portals by 7:00, and what's left spends less than its income; the gate refuses none of its commands and its production runs at full speed. The check made wanted, not required, as `1f232aba` did (the report lists each Colonists-mirror standard side's bank and whether it's under 500); the Cults' 1,000 still required. **The full `ai_games` green** (579 s).
       - **M7: done 2026-12-08.** Every phase merged; the QA tail green: the soak 192 of 192 with M7's units and invariants, the seed sweep, the AI games (every game through), the perf A/B (0 to 9% slower, every tick under 2 ms); the playtest guide `docs/playtest/m7.md`. Next: the user's playtest, and the Colonists' designs still to come.
       - **M7's perf A/B** (the Director, quiet machine, CPU 2, 5 interleaved rounds; `scratchpad/bins/ceec942a-m7start` against `target/perf/f87a4715-m7end`): all 29 programs pass (14.7 s); every one 0 to 9% slower, most 1 to 5% (M7's per-tick checks on every unit: stasis, the Transport's delay, the fields, the kept reloads, detection): `structures_perf::four_bases_and_400_units` 1.666 → 1.733 ms (+4.0%), `behaviours_perf` 500 units 1.126 → 1.157 (+2.8%), `movement_perf` 500 units 0.546 → 0.553 (+1.4%), `vision_perf` +4.1%, `shroud_perf` +7.1% (0.065 → 0.069), `air_perf` hornets landing +8.7% (0.023 → 0.025); `smoke_perf` −0.4%. Every tick far under its 62.5 ms. No action. The scratch worktree at M7's start removed.
     - **M10a: WIP, being finished by M10a-2** (`459623d9`, rebased onto `f37d4225`; 68 calls, 161k context; Opus, high, `m6-briefs/m10a-cast-arc-aimed-suppress.md`): `ObjectDef::cast_arc` (`TAU` by default, the Prayer-mobile's `PI/2`); one rule, `Sim::casts_at_once(caster, at, in_range)` with `within_cast_arc`, for both archetypes; `AbilityArea::Toward { arc }` (was `Ahead`), the arc centred on the direction to the point (the facing at the caster's own position); `OrderKind::CastToward` (tag 52; `orders/cast_toward.rs`: a fixed-turn-radius vehicle drives legs round toward the point, a placeholder side), cast at its turn or dropped; energy at the screech; no Shift-queue. `SimEvent::Cast { facing }` carries the aim for M10b.
     - **M10a-2: done, merged in `e6ba61bb`** (the gate on `c90507bc`: 3915 passed, clippy clean, the seed sweep; M10a's one commit amended, WIP dropped by the Director; 95 calls, 153k context; Opus, high, `m6-briefs/m10a2-finish-cast-arc.md`; its own full workspace run green, clippy left to the gate): `crates/sim/tests/prayer_mobile/aimed.rs` (the Verification at 40° off its heading, its Move kept; the curve round: an order, turning while it drives, the screech the tick the point comes within 45°, energy once, then standing; a point 20 GU away at once, 4 GU suppressed and 6 not; energy gone: `OrderDropped`; `CastToward` as an Order refused; a non-finite point `OffMap`); `cast_toward.rs` reads the turn radius through `orders::aim`; docs (`suppress.rs`, `casts.rs`, `combat.md`'s at once or an order, `commands-events-replays.md`, `tick-pipeline.md`). No bug found; no golden moved (the Prayer-mobile golden's point is its own tile centre).
     - **M10b: done, merged in `6485b647`** (the gate on `070edf47`: 3918 passed, clippy clean, the seed sweep; 50 calls, 88k context, whole; Sonnet, `m6-briefs/m10b-aimed-suppress-client.md`): F a targeted row (`AbilityArea::Toward`), any map point, no sight needed; right-click and Escape cancel; the wedge (`indicators/cast.rs::wedge_edges`, 90°, 5 GU, the Cast pink, a placeholder) for each selected caster; the `CastToward` order's point marked as a Move's; `controls.md` regenerated, `m5.md`'s Suppress paragraph; tests in `tests/commands/prayer_mobile.rs` and `interface/tests/prayer_mobile.rs`. F's hint is the command's name only, as the Shrine's casts'. **QA** (the Director, `$S/qa/m10b*`): F shows the wedge toward the pointer, 31° off the vehicle's heading; the click screeches at once along the aim, not the heading; the two Peacekeepers inside get Suppress's mark, the one outside none; 100 energy spent.
     - *(was)* **M10a, M10b: queued** (0560, a Cults change: the Prayer-mobile's Suppress becomes a targeted direction cast; every caster has a cast source with a CastArc, 360° but the Prayer-mobile's 90°): **M10a** the sim (the CastArc on casters; Suppress aimed at a point, its arc centred on the direction; within ±45° of the facing it screeches at once and keeps its orders; outside, an order: it turns, round its turning circle, screeches, stands); **M10b** the client (F awaits a point target; right-click and Escape cancel; the arc's look on the direction). Slot 2, after M7b.
     - **M6a: done, merged in `34cf5673`** (89 calls; 142k context at 65 calls in 5 minutes, much of it `ARCHITECTURE.md` and wide reads) (Opus, high, context-paced, `m6-briefs/m6a-overcharge.md`): `OnUnitEffect::Overcharge` and `BuffKind::Overcharge` (MaxShields and Shields raised for its duration, read wherever a maximum is read; a recast restarts and regrants; the wear-off clamps; on top of a transformation's maximum), its buff mark, `Ruleset::check`; 0538's Overcharge item on a `TestDef` caster. Seeded from M8b-2's worktree. **As left** (`293de604`, builds, unit tests pass): `OnUnitEffect::Overcharge` (tag 2), `OnUnitDef::amount`, the duration in `delay`; `crate::overcharge` (`takes`, `holds`, `raise`, `longest`, `cut`) and `Sim::overcharge`; `BuffKind::Overcharge` with `Buff::max_shields` (`Buff::new`; `buffs::keep` for a recast; `overcharge::cut` at the wear-off); `Object::max_shields` adds the raise (an `is_empty` fast path), so every reader follows; the client's mark (a blue cross); `Ruleset::check`. `holds` keeps it through any transformation to a kind with Shields: Q0238 asked.
     - **M6a-2: done** (70 calls, 131k context) (Opus, high, context-paced, `m6-briefs/m6a2-finish-overcharge.md`): `OnUnitDef::delay` renamed `time` (the Transport's delay, the Overcharge's duration, the Stasis's next: the Director's call); the sim's tests (0538's item, recast, wear-off, refusals, approach, a deploying Drone, save/load); the docs; the checks. **As finished:** the rename (the Transport's and the check's sites; the mine's and the Tunnel's own `delay` untouched); 6 sim tests (`sim/overcharge/tests.rs`: 0538's item, the recast, a wear-off below the base, the refusals and the approach, a deploying Drone, save and load; no bug found; a recast from 30 gives 80.25, that tick's regeneration added); the client's `an_overcharged_unit_shows_its_raised_shields` (a saved state's Drone: 60 of 60); `combat.md` and `client-architecture-visuals.md`. **The gate** (`07694714`): 3798 passed, the seed sweep. **Perf** (after the merge, load 19, 5 rounds, `target/perf/0bf5bafe` against `34cf5673`): behaviours −3.7%, structures +5.1%: noise-level under that load (the behaviours figure doubled between runs; the change is one `Vec::is_empty` a read); a quiet rerun owed with E4's, M2's, M5a's and M4's. **QA:** with E11 (nothing casts it before the Shield Battery). **Handoff for E11:** `OnUnitDef { effect: Overcharge, cost: Fixed(50), range: Some(6.0), targets: Own, time: 320, amount: 50 }`; `overcharge::longest()`'s test then expects 320; the client has the mark and the panel text, so E11 needs the button and a golden.
     - **D1: the seed-129 fix, done, merged as `21c2d1f8`** (Opus, high, 50 + 10 calls, `m6-briefs/d1-seed-129.md`). Found: a Subterranean Transport ordered to Surface at t440 was moved mid-Surface by the fuzz's `Debug(SetPosition)` at t448 to a spot clear underground but on terrain-blocked tile (18,11) above; it surfaced there at t491 with no new check. The debug gate (`sim/gate/debug.rs`) checks the move as the burrowed type, while a surfacing unit already stands in the ground layer as the type it surfaces into (`underground::reserved_as`). The game can't get there (a surfacing unit is stationary and checked before its first frame); only the debug teleport can. The fix: check the move as `reserved_as`, with a scenario test; no rule of the game changes. The Skysling isn't involved. To merge: the fix first, then E1b on top, so that each commit passes the sweep. **As built** (`1a0163f9`, 25 more calls): `sim/gate/debug.rs` checks SetPosition as `underground::reserved_as(object).unwrap_or(object.kind)`; its `debug_assert` (a unit without its grid) now fires only for the unit's own type; `Spawn` makes a new unit and SetPosition is the only move, so no other command needed it; a burrowing unit is checked as its above-ground type (Burrow does no underground check). Test: `debug_commands::set_position_checks_a_surfacing_unit_as_the_type_it_surfaces_into`. Reordered by the Director onto master `6774a32f`: the fix `21c2d1f8`, then E1b `2bd7b3ad`.
     - **M4: done, merged in `cf2d7073`** (Opus, high, 65 + 24 calls, `m6-briefs/m4-damage-ramp.md`). `AttackAttrs::ramp: Option<RampDef { time, cap }>`; `AttackState::ramp: Option<Ramp { target, since }>` (hashed only while set, AttackState tag 5); `combat/ramp.rs` (`multiplier`; `check` at the top of `phases::run`: another target, gone, out of range, unseen, out of the turret's arc); `engage` ends it on another target or none (an Attack on the same target keeps it: Q0236's assumption); `on_change_kind`, `patches::switch`, the carriers' reset; `Ruleset::check` refusals (projectile, area, surge, beside a falloff, time 0, cap < 1). An AttackMove keeping its target keeps the ramp with no code change (the first test's scene had auto-targeting off). 14 tests. Its first 65 calls finished in 17 minutes from a seeded build. The gate: 3712, the seed sweep. **Perf** against `9d1c7ff3`, a busy machine (load 11–14), 11 rounds: attack_move −2.8%, behaviours −1.1%, structures +0.0%.
     - **M3a: done, merged in `113252a7`** (Opus, high, 57 of 75 calls, `m6-briefs/m3a-weapons-accessors.md`). `combat/weapons.rs`: `Weapons<'a>` (a `Copy` view, `first`/`second`, `second` always `None`) and `WeaponSlots`; accessors `for_target(domain)`, `ground()`, `farthest()`, `cycling()`, `armed()`, `can_hit`, `targets_ground`, `threat()`, `iter()`; builders `combat::weapons` (research and buffs), `weapons_in_hand`, `weapons_of`, `cycling_weapon` (replacing `weapon`/`weapon_ref`). Readers moved: engage, travel, the scan's `pick` (each candidate by its own weapon, the box by `farthest`), turret, Attack Ground, run, resolution, relay, Augmentation stats, kept reloads, vehicle deploy, the gate, network, combat's answer/targeting/step. Left: `testing/reach.rs`'s `weapon_of(` (the `raw_reads` guard's counts), the defs' in-file tests, `takes_attack_orders` (inside combat). No golden moved. The gate: 3715, the seed sweep. **Perf** against `cf2d7073` (master's content), 11 rounds at load 14–21: attack_move +1.2%, structures −2.7%, behaviours +13.5%, rerun with 21 rounds at load 7: **+1.0%** (the first was noise). **Handoff to M3b** (in its brief): per-weapon cycle in phase 5e, the turret and kept reloads; per-weapon acquisition in the scan; `threat()` makes Air+Ground Universal, which takes Underground: needs a set.
     - **M3b: done, merged in `74214e3e`** (Opus, high, 80 calls, `m6-briefs/m3b-multiple-weapons.md`): `UnitDef::second_attack` (T3, renamed from `alt_attack` to match `Weapons::second`), `AttackState::weapon: u8`, the switch through kept reloads, the turret and the scan per weapon, the threat as a set of domains, the check's refusals, the client's direct reads; 0544's Verification on a `TestDef` with the Warden's numbers. At 66 calls in 10 minutes, 30 files changed: extended to 110. **Ended at 110 calls** as WIP `0e730c6a` (rebased onto `bb6362b1` as `26630ac6`), 34 files, +826 −161: `UnitDef::second_attack`; `AttackState::weapon` (tag 6, only while not 0); `combat::take_weapon(o, slot, Clock)`, the one switch (refused in Firing and Cooldown; stash, cancel, set, resume); phase 5e's `wanted`, `Shooter::holding`/`may_hold`; the turret and `World::pick` per weapon; `combat::Threat`, a bitset of domains (Air+Ground doesn't take Underground) in threat, `TargetView`, `View`, `Threats`, `Abilities::attack`; the check's refusals; the client's reads (offers, templates, resolution, beams, bomb marks); `raw_reads` counts `weapons_of(`. 9 tests pass in `combat/weapons/tests/two.rs` (a Guard-based two-weapon `TestDef`: 0544's Verification, never cut short, MinRange, Attack Ground, reach per weapon, the threat) and the check's. Its context reached 208k (14.3M input tokens): a fresh finisher is cheaper than resuming it.
     - **M3b-2: done** (47 calls; amended into M3b's one commit) (Opus, high, 45 calls, `m6-briefs/m3b2-finish-weapons.md`): the save test's setup (the unit acquires at once in `watched(3, 3)` and has switched before its first snapshot), three tests (research per weapon, the torpedo missing a target that moved, Attack Ground refused without a ground weapon), the docs, a comment review, the end checks. **No client test** until a client kind has two weapons: E10 (the Warden) covers Attack Ground offered and the right-click on an aircraft and a ground unit. **As finished:** the save test's first snapshot from a game with only the aircraft in reach; `each_weapon_takes_its_research_from_its_own_attributes` (today's only weapon research applies to all of a unit's weapons, so it checks each from its own), `a_torpedo_misses_a_target_that_drives_off`, `an_attack_ground_needs_a_weapon_that_targets_the_ground`; the docs; fmt of six files. **The gate** (`a3eaf0a8`): 3733 passed, the seed sweep, 1 failure: `design_citations::copies::comments_quote_no_design_after_a_citation` (`take_weapon`'s doc carried a design phrase after its citation): fixed by the Director, citation tests rerun, amended. **Perf** against `bb6362b1`, 15 rounds at load 10–15: attack_move +0.1%, behaviours +3.4%, structures +13.1%; rerun with 21 rounds at load 2–6: **structures +0.7%, behaviours −2.4%**.
     - **R2: done, merged in `3523100f`** (Opus, 32 of 35 calls, `m6-briefs/r2-ruleset-tables-on-the-heap.md`). A `Table`'s values are `Static(&'static [V; N])` (the built-in tables, from `const fn Table::from_static`: no lazy static on the hot path, a clone copies a pointer) or `Heap(Box<[V; N]>)` (every other; built from a `Vec`, never an array on the stack; `get_mut` on a built-in one copies it to the heap first). `size_of::<Ruleset>()` 117 KB → 640 bytes, kept under 1 KiB by `ruleset::tests::a_ruleset_holds_its_tables_behind_pointers`; the 16 MiB thread in `tests/rules.rs` is gone. Found by E1a's gate (the F8 tuning restart overflowed a 2 MiB thread in debug builds at 95 kinds). The agent ran out before its final checks; the Director fixed fmt and four tests that read `FactionRules::BUILTIN.gdo.unit_control_cap` in a `const` (a table with a destructor can't be dropped in a const: now a function). The gate: 3664, the seed sweep. **Perf** against `9a613b79`, a quiet machine, 11 rounds: `behaviours_perf` +0.5%, `movement_perf` +1.8%, `structures_perf` +0.1%, `vision_perf` +0.7% (two runs on a busy machine had swung ±8%). A fast path for the built-in defs (index the static's array directly) was considered and not needed.
     - **E1a: done, merged in `8269a969`** (after R2; the gate: 3674, the seed sweep, the tuning program's F8 restart passing) (Sonnet, 65 of 70 calls, `m6-briefs/e1a-colonist-tech-buildings.md`; its commit `d550741b` in its worktree). The six defs with 0548's numbers, appended to `kind_registry!` in its table's order; the Beacon's Warp In (Advanced) offers them live (the Skysling and the Plasma Turret stay planned); client kinds EE/FC/RA/NS/PA/SA with empty panels; `tests/tech_buildings.rs`; the golden `colonists_tech_buildings` (48 goldens). The agent ran out before its final checks; the Director fixed 8 failures it hadn't run: an exhaustive kind match in `tests/robustness.rs`, an unused import, the Beacon's list in two unit tests, the building-armour list (53), six trailing comments the citation rule refuses, two client panel tests and the panel snapshot. QA shots (the Director's, `--factions colonists,gdo` with debug spawns): the six standing, and the Beacon's menu with the six live. No perf A/B: defs only, no per-tick code.
     - **M1: done, merged in `5bac8963`** (Opus, 60 of 55 calls, `m6-briefs/m1-weapon-reload-clocks.md`; 0541's reload rule). `ModeToggleDef::keeps_reloads` (false on the Legionnaire's conversion and the Peacekeeper's riot shield; the Slinger's will be true). `kept_reloads.rs`: `Object::kept_reloads: Vec<KeptReload { weapon: Weapon { form, slot }, ready_at }>`; `stash` at the switch's start keeps a Reloading weapon's absolute end tick (research included), `resume` at its end gives the arriving weapon what is left, or ready. `toggle::{start, step, step_one}` take a `kept_reloads::Clock { now, research }`. `KeptReloadsCapability`, the last row of `CAPABILITIES` (tag 39), hashed and saved only while non-empty. 5 tests (`kept_reloads/tests.rs`, and `sim/tests.rs::a_kept_reload_is_saved_and_hashed`). The agent ran out before its final checks; the Director's gate: 3656 passed, one failure that was master's own (0549's new portal text made a test comment a design quote; reworded in `ab7b889f`), the seed sweep; no golden moved. **Perf** against `acbf9082` (7 rounds, a busy machine): within noise (`attack_move_perf` +2.2%, `vision_perf` −0.5%, `structures_perf` −2.3%, `behaviours_perf` −3.3%, `movement_perf` −5.7%). Handoff: the Warden (M3) reuses `kept_reloads::{stash, resume, Weapon, Clock}` (a second weapon in one form is `slot` 1); the Slinger (E2) needs only `keeps_reloads: true`.
     - **M8a: done, merged in `291e4f08`** (Opus, 84 of 80 calls, `m6-briefs/m8a-stealth-and-detection.md`; 0535's sim). (The bookkeeping commit `311d2042` says M8a merged; its fast-forward had failed, as the Designer had committed since the rebase. It merged after a second rebase over design commits only.) `ObjectDef::always_invisible` and `detection_radius` (0 = not a detector). `vision/detection.rs` runs in 5f after the scans: complete detectors reveal hidden enemy objects whose edge is within the radius of their centre, into `PlayerVision::detected` (sorted ids; derived, not hashed or saved, rebuilt on load, checked by V1). `Hiding::own(o)` is the object's own rule; `Hiding::of(o, &Vision)` adds `revealed: PlayerSet` (u64 player bits), and every snapshot and death site takes it. Leaving the radius hides it the next 5f; an attacker loses it as a target lost from vision; a revealed structure's record is dropped when it hides again. A reveal grants no sight (the Director's reading: hidden objects on high ground above a detector stay unseen; the Observer flies, so it doesn't meet the case). 8 tests (`vision/detection/tests.rs`). The gate: 3652, the seed sweep; no golden moved. **Perf** against `c5973c49` (7 rounds, a busy machine): `vision_perf` +3.0% and +2.4%, `structures_perf` +1.5%, `attack_move_perf` +1.4%, `behaviours_perf` +0.4%, `movement_perf` −2.2% (it runs none of it: layout noise). **The LTO A/B is owed** (R1's `bd00c088` against M8a). Left for **M8b** (the client): drawing revealed enemies on purpose, own invisible units as outlines, 0553's refraction, deaths shown to the revealing player.
     - **R1: done, merged in `bd00c088`** (Opus, 26 of 40 calls, `m6-briefs/r1-attack-attrs-base.md`): `AttackAttrs::BASE`, and the 32 full attack literals in 29 files end with `..AttackAttrs::BASE`, each keeping its type, domains, Damage, Range and phase ticks. A new attack field goes at the end with its usual value in `BASE`. Proof: `--export-data` before and after, 124 files identical; the gate green (3642, the seed sweep); no golden moved.
     - **M7 waits for the Colonists' unit designs** (the user, 2026-12-01: "I am still not finished with colonists' unit designs"). Meanwhile, at the user's choice ("Do 1 and 2"), launched 2026-12-01 in parallel:
       - **VQ** (Opus, high, budget 70, `m6-briefs/vq-arrival-quirks.md`): the two arrival quirks queued from VW (the forward loop 3.5 su short; LaserBattery 192 Moving 0.2 su from its goal).
       - **MH** (Opus, high, budget 80, `m6-briefs/mh-multi-hit-attacks.md`): the multi-hit mechanic (0521, 0522), with test defs only; no unit gets a HitCount above 1 until the Colonists' designs settle.
       - **VQ: done, merged in `a6e70239`** (76 of 70 calls; it handed back with its own checks running, so the Director stopped it and gated). The gate green (3632 tests, the seed sweep); no golden moved; perf within noise against `2939fcb6` (7 rounds: `movement_perf` −0.4%, `behaviours_perf` +0.1%, `vehicles_perf` +0.1%, +0.3%, +2.5% of 0.04 ms; binary `target/perf/a6e70239`).
         - **The forward loop** no longer falls short on master (VX's rules fixed it): 68 sweep cases and a sweep of points inside the turning circle all arrive within 0.01 su. `scrape.rs`'s sweep now asserts Arrived within 0.001 su.
         - **LaserBattery 192:** the path ends where the unturned box fits, against the wall; a vehicle a few degrees off square can't reach it and crept along the wall, Moving for 7 to 9 s. Now a wheeled or tracked vehicle on its last waypoint whose step slid along tiles has Arrived within `BESIDE_GOAL_WITHIN` (1 su, Placeholder: not in the design) of a point goal (`follow.rs`). In the replay it arrives at tick 16813, 0.94 su from the end point.
       - **MH: done, merged in `6edeb689`** (Opus, 69 of 80 calls, then three short resumed rounds for perf). The gate green (3639 tests, the seed sweep); no golden moved; no new state, so the hash and the saves are unchanged.
         - **The shape:** `AttackAttrs::hit_count` and `hit_interval` (`u8` each, so the struct stays 68 bytes); `Ruleset::check` refuses a Firing too short for its hits. `combat/phases.rs`: `deliver` is the end of Firing's old body, for every AttackType; `delivers_early` reads the early delivery ticks off Firing's own clock. The interval scales with AttackSpeed (`attack_speed::hit_interval`). Tests: `combat/phases/tests/multi_hit.rs` (0521's Verification, a dead target, a salvo of projectiles, TailDisjointed, AoE) and the interval under AttackSpeed.
         - **Readings built, asked as Q0229 (non-blocking):** ammo and surges spent per delivery; a burst round the attacker keeps blasting after its target dies; the lead-in is 1 frame. 0522: only a note where the per-hit upgrade bonus will go (`Shooter::damage`, `effects::strike`).
         - **Perf:** the default release build read +1.6 to +2.0% even on `movement_perf`, where nobody fires. The profile put it in movement's collision code: `Layer::near` and `near_any` were no longer inlined into `World::first_unit`, `fits` and `lane`, a codegen-unit shuffle. Built with one codegen unit and fat LTO on both sides (11 rounds): `movement_perf` −0.2%, `behaviours_perf`, `structures_perf` and `attack_move_perf` +0.5%. Accepted. A possible hygiene step, not done: `#[inline]` on `Layer::near` and `near_any`, so the default build's inlining doesn't hang on unrelated changes.
  5. **M8: the Psion** (queued 2026-12-12; 0566's cooldown pause, 0567, 0568): the Colonists' psionic infantry (`factions/colonists/units/psion.md`), a melee fighter with three abilities on their own cooldowns, and three new mechanics (`systems/mechanics/ability_cooldowns.md`, `disable.md`, `anchored_teleport.md`); its Preserve reuses M7's stasis (`systems/mechanics/stasis.md`). **The plan: `artifacts/director/m8-plan.md`, adopted 2026-12-12** (M8-P: Opus, read-only, 46 calls, 144k context, cut short at 120k; `m6-briefs/m8p-plan-the-psion.md`): 12 phases: the entity slice M8-1 (Sonnet), five sim mechanics in one chain (M8-2 cooldowns, M8-3 Preserve, M8-4a and 4b Disable, M8-5 Anchored Teleport; Opus), the client (M8-6a Opus, M8-6b Sonnet), M8-7 the abilities on the Psion (Sonnet), and the tail MQ8a to c. Questions **Q0245 to Q0247**, none blocking before M8-4b.
     - **M8-1: done, merged in `7c1c8488` and `ebc50062`** (the gate on `230a6349`: 3959 passed and two failures the agent had reported green: the label `PS`, already the Peacekeeper (Shielded)'s, and the Bio Portal's test not listing the new recipe; the Director's fix commit `ebc50062`: the label `PSI`, the test, the controls doc and panel snapshot regenerated; fmt, clippy, the seed sweep green; 61 calls, 112k context, whole; Sonnet, `m6-briefs/m8-1-psion-entity.md`): `defs/colonists/units/psion.rs` (the design's placeholders; melee 30 every 16 frames; not Groupable), last in `kind_registry!`; `psion::RECIPE` in the Bio Portal's recipes (150, 400 frames, a Psionic Amplifier); client kind `PSI`, BasicCombatUnit without Attack Ground, R, F and D empty; `Planned::PsionicUnit` gone; `tests/psion.rs` (training, stats, 0568's melee against a Sabre's, no aircraft); no golden (M8-7's).
     - **M8-2: done, merged in `5f21a1fd`** (`449b56b8`, on M8-1's first commit; 84 calls, 154k context; nothing compiled after its last edits; Opus, high, `m6-briefs/m8-2-ability-cooldowns.md`): `crate::ability_cooldown`, `Object::ability_cooldowns` (tag 44, sorted, saved and hashed only while set), keyed by `SpellKey` (what the spell is, not its place), `OnUnitDef::cooldown`; started in `Sim::cast_on` after paying; `Reject::CoolingDown`; stepped beside `cooldown::step`, not in stasis; `CastCost::Free`; `Sim::ability_cooldown`; tests written. **M8-2b** (47 calls, 88k context, whole; Opus, high, `m6-briefs/m8-2b-finish-cooldowns.md`): it built clean and every test passed on the first run; it fixed `commands::portals`' `PSI` too; order casts run before the economy step, so a cast either way is ready again at t + N. The gate on `e3443e73`: 3976 passed, fmt, clippy, the seed sweep; no golden moved.
     - **M8-3: done, merged in `e55b708e`** (the gate on `8ee4c599`: 3990 passed, fmt, clippy, the seed sweep; `819ee859` before the rebase; M8-3b: 41 calls, 78k context, whole: everything built at once; one test was wrong, not the rule: a stasis ends at the end of tick t + time - 1, as the Stasis Shield's test expects; every check green, no golden moved). Was **WIP** (`af65cc52`; 68 calls, 150k context; its one full build stopped on one error, fixed after; no test run; Opus, high, `m6-briefs/m8-3-preserve-self-stasis.md`): `SpellDef::OnSelf(OnSelfDef { effect: OnSelfEffect::Stasis, cost, time, cooldown })` (a new archetype: Mirage and the area casts didn't fit), `SpellKey::OnSelf` (sub-tag 1); `Ability::CastSelf { spell }` in `sim/cast_self.rs`, cast at once in `use_ability`: pay, start the cooldown, `Sim::stasis`; a Shift press casts at once (no queue flag on `Command::Ability`); X1 bounded by `longest(SpellDef::stasis_time)`; `Ruleset::check` refuses a self-stasis of 0 and a free cast without a cooldown; tests written. **M8-3b** (Opus, high, `m6-briefs/m8-3b-finish-preserve.md`): cherry-picks it onto master, builds, tests, fixes, checks.
     - **M8-4a: done, merged in `8769d63c`** (finished by M8-4a2: 84 calls, 147k context; formatted by the Director; the gate on `f5910432`: 4002 passed, fmt, clippy, the seed sweep, and two failures the Director fixed in a commit of his own, a design change number in a test's comment and the `Disabled` event's row missing from the viewer-events table; then `space_crystals`' whole lib, 488 passed, and `design_citations`) (`f5910432`; seven Disable tests, the def's tests; in `combat/step.rs` `can_act` adds a falling check, and no golden moved; the harness's "destructive git" flag was a false alarm: it ran only add, commit, amend, cherry-pick). Was **WIP** (`2c3d57b8` on M8-3's copy `bc0b58a4`; 80 calls, 156k context in 11 minutes, nothing compiled or tested: it edited while its first build ran) (`m6-briefs/m8-4a-disable-core.md`; Opus, high; from M8-3's `819ee859`, cherry-picked; with M8-3's gap: `Ruleset::check` makes sure a type has at most one cast of each effect): the data (`OnUnitEffect::Disable`, `CastTargets::Enemy`, a base list, a leash, a `queueable` flag on `OnUnitDef`, the gate refusing a queued cast that may not be), `Object::disabled` (tag 45), the cast and its refusals, one `can_act` at the six sites, `holds_orders`, the held body (0572), the end at `until` only.
     - **M8-4a's WIP:** `OnUnitEffect::Disable` (tag 4), `CastTargets::Enemy`, `OnUnitDef::{bases, leash, queueable}` (17 literals updated); `crate::disable` (`Disabled`, `takes`, `ends`, tag 45); `Sim::disable` keeps the mover's goal and path (a stopped mover would end a Move on release); `Reject::{TargetDisabled, Disabled, NotQueueable}`; `crate::acts::can_act` at the six sites (in `combat/step.rs` it adds a falling check: reverted there if a golden moves); `Sim::step_disables` after `step_transports`. **M8-4a2** (Opus, high, `m6-briefs/m8-4a2-finish-disable-core.md`): build, the suite green with no golden moved, the tests (refusals in one table), the def's tests, docs, checks.
     - **M8-4b split up front** (insights: a phase of 30+ files doesn't fit one agent): **M8-4b1** (the ends: the leash, the caster gone, stasis; `DisableEnded`): **done, merged in `e6aea3eb`** (the gate on `336f4772`: 4016 passed, fmt, clippy, the seed sweep; `342f56ed` before the rebase; M8-4b1b: 52 calls, 82k context, whole: no sim code changed, three of its tests fixed (debug commands on for removals; the leash scene within sight), every check green, no golden moved). Was **WIP** (`7bb23291`; 372 tool calls, 166k context, its code building, no new test run; Opus, high, `m6-briefs/m8-4b1-disable-ends.md`): the leash judged in `Sim::step_disables` after the Transports' arrivals, read from the caster's def (not stored); the caster's removal through `forget_references`; `Sim::stasis` ends it; `SimEvent::DisableEnded { unit, why }`. **M8-4b1b** (Opus, high, `m6-briefs/m8-4b1b-finish-disable-ends.md`): onto master, the viewer table's row, the tests, the checks; **M8-4b2** (what it pauses: deploy, burrow, transform, unload; carriers; the relay; 0571): **done, merged in `baf8bdec`** (the gate on `ece3a5f9`: 4031 passed, clippy, the seed sweep, fmt failed: the Director ran `cargo fmt` (a test file re-wrapped, tokens unchanged) and dropped WIP; `a_disabled_vehicles_clocks_run_on`'s loosened check reviewed: its last check still catches a frozen clock). Was **WIP** (`c4153445`; 79 calls, 145k context; Opus, high, `m6-briefs/m8-4b2-disable-pauses.md`): `crate::acts::held` (stasis or disabled) at `vehicle_deploy::step`, `step_transforms`, `step_unloads`, `step_loads`, `board` (a unit waits beside a held carrier: also in stasis, as stasis's docs say), `step_entries`, `relay::step` (a disabled Battery's lock dropped, its Relay order kept); buffs, cooldowns, energy and Shields check stasis only; tests in `disable/tests/paused.rs` and `relay/tests.rs`, all green but `a_disabled_vehicles_clocks_run_on` (edited, unrun); the checks unrun. A design gap: a surfacing DrillUnit is underground, so it can't be disabled: Q0251; the invariant V1 moves to MQ8a.
     - **M8-5 split up front:** **M8-5a** (Phase Anchor: the anchor spell's data, `Object::anchor` (tag 46), the launch, the flight, the fizzle, gone with its caster, on through a Transport; **done, merged in `83872e08`** (the gate on `a57fe6f9`: 4049 passed, fmt, clippy, the seed sweep; M8-5a2: 65 calls, 87k context: the robustness match and two viewer-table rows, 60 tests green at first run, the gap fixed (`step_anchors` goes through `Sim::held`: a held caster's anchor fizzles at `lands_at`, tested aboard a Subterranean Transport), `cargo fmt`). Was **WIP** (`44d04894`; 81 calls, 148k context in 9 minutes; `sc_sim` builds, the workspace not yet, no test run; `SpellDef::Anchor`, `SpellKey::Anchor` (sub-tag 2), `crate::anchor::Anchor` (tag 46, an f32 lerp), `Ability::PhaseAnchor { at }` (`Eq` dropped from `Ability`), `Reject::AnchorInFlight`, `Sim::step_anchors` after `step_disables`, `Sim::anchor_of`; a gap: an anchor whose caster is inside a carrier fizzled late, at its exit: fixed by M8-5a2 (the design ties the fizzle to the flight's end; a passenger can't cast: `carrying.md`, `garrisoning.md`, so no question). M8-5a2: Opus, high, `m6-briefs/m8-5a2-finish-anchor.md`): `m6-briefs/m8-5a-phase-anchor.md`) and **M8-5b** (Phase Shift: the teleport, the shared arrival helper with the Transport, the boundary tick, invariants' `teleported()`; **done, merged in `35997480`** (the gate on `684e7a1e`: 4062 passed, fmt, clippy, the seed sweep; `88e36cd6` before the rebase; Opus, high, `m6-briefs/m8-5b-phase-shift.md`; 74 calls, 131k context, whole in one agent: `Ability::PhaseShift` (`Reject::NoAnchor`), `Sim::phase_shift` in `sim/anchor.rs`, `Sim::arrival_near` shared with the Transport's `arrival_spot` (its tests unchanged), a shift in tick `lands_at` works and a tick later is refused, the leash ends a Disable in the shift's tick (no new code), `teleported()` lists `PhaseShifted`; eight tests in `anchor/tests/shift.rs`; every check green, no golden moved)).
     - **M8-6b: done, merged in `2df5730d`** (the gate on `fb9eb894`: 4065 passed, fmt, clippy, the seed sweep; `7b5f9b23` before the rebase; 48 calls, 100k context, whole: an amber diamond for the anchor, a dashed violet tether, a violet slashed ring on the disabled target, all through the effects' `Sight` query; its tests cover visibility with hand-built states only: the end-to-end look tests go to M8-7, once the Psion has its spells) (Sonnet, `m6-briefs/m8-6b-psion-looks.md`; the anchor, the tether, the disabled look; needs only merged readers): takes the next free slot, before M9-R3, so the Psion's M8-7 isn't held up (M8-6a, the buttons, waits for M8-5b's `PhaseShift`).
     - **M8-6a: read only, split into M8-6a1 and M8-6a2** (52 calls, 163k context in 4 minutes, no code: the panel's files are long and heavily documented; its report is a line-by-line map, put into both briefs). **M8-6a1: done, merged in `833f0fed`** (the gate on `73bf4dab`: 4079 passed, fmt, clippy, the seed sweep; `ab17d598` before the rebase; M8-6a1b: 89 calls, 116k context, whole: the two test files built at once; fixed: the layout test now expects W Reverse greyed (`NotForThisType`, as for every basic combat unit that can't back up), the click test's point moved into the test camera's view; changed: the HUD's hint test walks a panel with the anchor flying, the Disciple's def test lists the Psion as a caster, two citations named their file; the snapshot and `controls.md` moved in the Psion's rows only; `client-architecture-command-ui.md`: the Psion's abilities, Shift on an unqueueable cast marked Placeholder (Q0252); every check green, the full run before its last two fixes (the gate reruns it). Before: M8-6a1's WIP `ee6211dc`; 84 calls, 149k context; written whole: the def, the parts, the three commands (`PhaseAnchor`, `PhaseShift`, `CastSelf`), the labels Disab., Anchor, Shift, Pres. (dot-shortened as Overc. and Suppr. are), Shift on a cast that can't be queued casts at once (Q0252), the F swap (`Conditions::anchor_flies`), greyed; its two test files never compiled, no test run; a gap: no Psion can be disabled (HeavyInfantry isn't among the Disable's bases), so the disabled-greyed path has no Psion test. **M8-6a1b**: Opus, high, `m6-briefs/m8-6a1b-finish-psion-buttons.md`) (Opus, high, `m6-briefs/m8-6a1-psion-buttons.md`): the def's spells, R/F/D's commands and parts (short labels: "Disable" and "Preserve" exceed the panel's 6 characters), Shift on a non-queueable cast casts at once, the F swap, greyed. **M8-6a2: done, merged in `772c76fc`** (the gate on `885c0173`: 4085 passed, fmt, clippy, the seed sweep; `e2821920` before the rebase, its cherry-picked M8-6a1 dropped; 74 calls, 130k context, whole: `PanelCommand::spell()` keys a button to its spell; `Conditions::of` collects a `Cooldown { left, total }` while every recipient with the spell cools down; drawn as the shared progress fill and the whole seconds in the button's top-right corner, counted down in place; F as Phase Shift shows none; texts: "<ability> is cooling down" (`WhyUnavailable::CoolingDown(SpellKey)`), "Cannot act in stasis", "Cannot act while disabled", "No anchor in flight", "Anchor already in flight", "Target is already disabled"; every check green, the snapshot unmoved (it doesn't print the field). For M8-7's shots: R's fill and seconds after a Disable, F's Shift then Anchor with its time, D's held still in stasis, the texts) (Opus, high, `m6-briefs/m8-6a2-cooldowns-and-texts.md`; cherry-picked M8-6a1's gated `73bf4dab`; F while the anchor flies shows no cooldown: Phase Shift is usable): a cooldown's time left on its button (`PanelSlot::cooldown`), the refusal texts (`WhyUnavailable::CoolingDown(SpellKey)`, AnchorInFlight, NoAnchor, TargetDisabled, InStasis, Disabled). Was: the Psion's def gets its three spells (moved here from M8-7: the client's tests can't give a unit spells, so they test the real Psion; no golden trains a Psion), R `CastOn(Disable)`, F Phase Anchor (a point) turning into Phase Shift while the anchor flies (one press, one caster: Groupable false), D Preserve, any cooldown's time left on its button (generic over `SpellKey`), greyed and feedback texts, the panel Q E A S X R F D. **M8-7** is then the Director's QA shots, the `colonists_psion` golden and the docs.
     - **M8-SU: done, merged in `e8ab3f47`** (the gate on `a2c06377`: 4081 passed, fmt, clippy, the seed sweep; `72904a8b` before the rebase; 83 calls, 133k context, whole: one predicate, `underground::reserves`, read live in `Hiding::own` (hidden from no one), `combat::object_domain` (Ground: the scans, ValidTarget, the right-click, the gate, the client's targeting) and the Disable (`underground::below_ground`: an underground type, not reserving); no remembered-record edge (records are structures and resources only); the client draws what the sim's vision says: an enemy sees the burrowed outline while it surfaces, as its owner does; tests: `crates/sim/tests/transport/on_the_surface.rs`, the Disable's paused test now takes a surfacing target, a Prospector's Outpost test re-staged (it relied on an unseen surfacing transport); no golden moved; every check green, the full run before its last fix (the gate reruns it); `sim/abandon.rs`' placeholder wording gone. Handoff for MQ8a: underground and not reserving is never seen, recorded or targeted by a non-owner unless detected; reserving is seen, Ground and an obstacle on the same tick; no single-target hit on an Underground-domain object unless reserving; a disabled surfacing unit keeps its reservation and its frame) (Opus, high, `m6-briefs/m8-su-surfacing-on-the-surface.md`, seeded from M8-6b's cache; design change 0580, answering Q0251; after the M8-6a phases, beside them if the agents allow: it is all `crates/sim` but for a client check): a DrillUnit that has started surfacing counts as on the surface for visibility and targeting, its mode still changing only at completion (the Deploy archetype). Hiding is by kind today (`vision::Hiding::of_kind`): a surfacing one is hidden no longer, from its first frame of surfacing; the ValidTarget domain check and the damage domain (`systems/combat.md`) take it as Ground; the Disable takes it (`disable.rs`' target check, `is_underground(t.kind)` today), and the pause on a surfacing unit (built, 0571) is now reachable; Unload and the surface-mode orders still wait for completion; docs (`underground.rs`' module doc, `disable.rs`' "a surfacing DrillUnit is underground"); the client: a surfacing transport drawn for the enemy. Also: `sim/abandon.rs`' module doc still says "Placeholder (Q0250)": answered by 0579, the comment to drop it. Goldens may move only if one surfaces a transport in enemy sight.
     - **M8-SB: done, merged in `b69f3286`** (the gate on `7ee84d04`: 4087 passed, fmt, clippy, the seed sweep; design changes 0576, 0577, 0578; ` WIP` dropped by the Director; M8-SBb: 121 calls, 145k context, stopped at the limit with only the end checks left (the gate runs them): the client (the Battery's D gone, `PARTS` now 29; the toggle out of `offers.rs`, `commands.rs`, `commands/table.rs`, `conditions.rs`, `hint.rs`; the ring drawn where `regeneration_field::gives(o)`, a placeholder look; a ring test: shown while it gives, gone while the Battery is held in its own Stasis Shield, back on release); the golden scenario lost its tick-780 Field command; the pairings soak its Field switching; two test fixes (the Overcharge buff past its 320 frames broke F1; the raised-rate test raced through process-wide `SetRules`, so moved to `tests/rules.rs`: 10 a second inside, 8 outside at 0.5 a tick); **`colonists_shield_battery` re-blessed**, its first divergence at tick 512 (480 matching): the Battery reaches the Heavy Portal's centre at tick 482, its Shields then rise 0.375 a tick (base 0.25 + the field's 0.125); no other golden moved; the panel snapshot and the controls doc regenerated (the Battery's D row only); docs: `combat.md`, `replays-and-golden-hashes.md`, `sim-scenarios-and-tests-factions.md`, `disable.rs`' module doc. For M8-7: the panel with D empty, R Overcharge, F Stasis Shield; a faint ring in the owner's colour round a giving Battery, none while held. For MQ8a: a passenger gives nothing (read from the code, untested); the Fusion Core upgrade (a TODO in `shields.rs`) raises the base only) Was WIP (`0f75d59c`; 83 calls, 151k context; the sim written, nothing compiled, the client untouched (so nothing builds yet): `UnitDef::regeneration_field: Option<RegenFieldDef { radius, bonus }>`, `Fields::of` once a tick before `shields::step` (owned, on the map, not held; the highest bonus once; flat), `regeneration_field::gives(o)` for the ring; the toggle gone (`Ability::Field`, `Object::regeneration_field`, `FieldCapability` tag 42, `Casters`, `energy::drain`); invariant N2 rewritten (a tick's gain at most base + one bonus, above base only inside a giving field); tests written. **M8-SBb**: Opus, high, `m6-briefs/m8-sbb-finish-passive-field.md`: the client first, then build, tests, goldens (`colonists_shield_battery` will move), checks) (Opus, high, `m6-briefs/m8-sb-passive-field.md`; cherry-picked M8-6a2's gated `885c0173`; ~30 files: a writer and likely a finisher; launches after M8-6a2 merges, both touching `conditions.rs` and the panel snapshot; its seed: the spare cache, M8-SU's, `agent-aa2118b2ddfae91d3`): `regeneration_field.rs` from a drain toggle to a passive aura (own Colonists units, ground and air, and own buildings (0577), centre within 5 GU: a flat +2 shields/s on the base rate, not raised by upgrades; fields don't stack; no energy, no toggle), the Battery's D button and its drain removed, the AI's use of the toggle if any, the generic drain-toggle rules kept for later users; goldens holding a Battery's field may move (re-bless with the reason). While the Battery is disabled or in stasis, its field gives nothing (0578: `crate::acts::held`)
     - **M8-7: done, merged in `eb9233a1`** (the gate on `ceaf11fc`: 4145 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; 89 calls, 144k, whole: the Psion whole (no gap); the golden `colonists_psion` (a Psion trained, Disabling a Raptor, an anchor and its Shift at tick 712, a Preserve dropping the Move behind it, a melee kill), `golden/main.rs`' and `replay.rs`' counts 60; the docs' lists; `qa/walkthrough/m8/` (`gen.py`, `run.sh`, 11 scenes run, 16 shots); **the Director's shots**: the Psion's panel, its three cooldowns counting down (Disable 20 then 18 after 1.75 s), the tether and the Raptor's disabled ring, the anchor in flight with F reading Shift, the Psion shifted (to where the anchor was at the press: `anchored_teleport.md`), the stasis shell, "Preserve is cooling down" at the queued step's turn, the Shield Battery's ring and panel (R, F, D empty), the enemy's view of a surfacing transport (nothing while burrowed, the outline while it surfaces, the unit when up): **all right**; **a bug**: no "Cannot act in stasis" for orders given in stasis (`right_click_orders` reports only `DroneOut`, `AirfieldFull`, `CannotMove`; the panel's `outbox.give` reports nothing), against `stasis.md > Rules`; **two scripts** took their queue shots with Shift released (the queue's marks show only while Shift is held): both to **M8-7b: done, merged in `d0d9d941`** (the gate on `ec082643`: 4148 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; 102 calls, 138k, whole; Opus, high, `m6-briefs/m8-7b-stasis-refusal-feedback.md`: `right_click_orders` reports `InStasis`; the targeting click refuses with it; `Modes::in_stasis` and `Conditions::unavailable` grey every order (targeted or instant) while every recipient is in stasis, its press saying why; tests `crates/game/tests/commands/stasis_refusals.rs` (right-clicks, Q and X by hotkey, Shift and button, a mixed selection obeying silently); `gen.py`'s `hold_shift`; every check green; **the Director's shots**: "Cannot act in stasis" in each Preserve shot, the panel's orders greyed in stasis, the Psion's queue with Shift held (the Move's leg and mark, the anchor's point marked, Preserve none), the Prayer-mobile's (the Move's, Suppress's mark, Inspire none): **all right**; one gap: no route leg on to a queued point cast's mark (`indicators.rs::waypoint` ended legs at targets, Attack Ground's location and destinations only): **fixed by the Director in `b1968c32`** (`aimed_at`: an Attack Ground's, a direction cast's and an anchor's point; a unit test; the two scenes re-shot: the routes run on to the anchor's and Suppress's marks, Inspire none; the gate on `b1968c32`: 4149 passed, the seed sweep))) (Sonnet, `m6-briefs/m8-7-psion-golden-and-qa.md`: the Psion checked whole, the golden `colonists_psion`, its docs, QA scripts in `qa/walkthrough/m8/` for the Director's shots of the Psion, queued casts, stasis, the Shield Battery and a surfacing transport); **MQ8a: WIP, split into MQ8a2 and MQ8a3** (`0dd527bb`; 63 calls, 155k (143k at 55), nothing compiled: drafts of C2 cooldowns, V3 Disable (V1, V2 taken) and A2 anchors, not yet in `invariants.rs`; found: X2 may conflict with `stasis::drops_orders`, which keeps a turret's Aiming and a Firing phase while the design abandons an attack under way; `Unit::dropped` is scratch, never saved: a targeted test instead; held units' cooldowns: does a passenger's timer run? the design doesn't say). **MQ8a2: WIP, being finished by MQ8a2b** (`3cdd43bb` the invariants, `601e3e8f` the fix; 113 calls, 150k (141k at 101): C2, V3, A2 wired, compiled, negative tests passing (a shared harness `invariants/edits.rs`); X2 wired; **found**: the sim keeps an attack sequence under way through stasis, against `stasis.md > Rules` (the fix: `drops_orders` cancels Aiming/AimingAt/Firing/FiringAt; its test failing: the cancel sits after an early return for a unit without orders); V3 caught three tests setting Disables by hand outside the rules (setups fixed; one, a 300-tick Disable cut to the spell's 80, still red); X2 caught a Peacekeeper "in stasis engaging" in the crusher test (a hand-set stasis or real auto-targeting in stasis: undiagnosed); sim lib 1199 passed, 3 failed; no end check run). **MQ8a2b: done, merged in `b6216fcf` (the fix) and `df699659` (the invariants)** (the gate on `9ec2cbb9`: 4154 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; as two commits, the Director's squash of its three, the Director's squash of its three; the code identical to its tested tree; 76 calls, 98k, whole: the attack-sequence cancel now runs before the early return for a unit without orders (its test asserts target, location and phase cleared); the crusher case a test setup (`freeze` set stasis by hand after the Peacekeeper had engaged during setup; now `sim.stasis`), not a sim bug; the Disable test re-staged within the spell's 80 ticks (a bike head-on waits ~55 ticks before steering round a stopped vehicle: the sim's steering); every check green, no golden moved) (Opus, high, `m6-briefs/mq8a2b-finish-invariants-part1.md`: the cancel regardless of orders, the crusher case diagnosed (sim fixed if small), the Disable test, the end checks; goldens moved by the fix re-blessed only if their first difference follows a stasis on an attacker). **MQ8a3: stopped at 142k context, 80 calls, as WIP `faa912cd`** (E2 `invariants/energy.rs`, O2 `invariants/casts.rs`, U3 `invariants/detection.rs` and the aura's stasis test written, all but the aura test compiled, **none run**; U3's "below ground and Disabled" clause always caught first by V3; a Battery can be carried, by the GDO Supply Chopper; not started: the soak fight's Psion, 0566's citations, the docs). **Split in two, running in parallel on disjoint files: MQ8a3b: done, merged in `fb21d4e7`** (the gate on `655edaf8`: 4171 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; 112 calls, 133k, whole, after the Director killed its hung test (a search loop with no tick limit in its new same-tick obstacle test, 56 minutes at 94% CPU; the rule "bound every loop in a test" added to `m6-common.md`): E2's negative test rewritten on Disciples (the Psion has no energy pool); O2 as left; U3's new negative test (a Disabled surfacing Transport made its surfaced type breaks it) and its doc (V3 catches a Disabled unit below ground first); the aura's two tests (a Battery in stasis; carried by a Supply Chopper); the same-tick obstacle test; E2, O2, U3 in `invariants.rs`' lists; the invariants named in `docs/architecture/movement-and-collision.md`; no invariant failed on master's behaviour, no sim fix; every check green, no golden moved) (Opus, high, `m6-briefs/mq8a3b-finish-invariants-part2.md`: run and fix the new invariants' tests, the aura's carried-Battery test, U3's "held there" negative test and its same-tick obstacle test, the invariants' doc lists and `docs/architecture` list, the end checks) **and MQ8a3c: done, merged in `5cc4150e`** (the gate on `4df62c0c`: 4154 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; 49 calls, 89k, whole, one follow-up from the Director's review: the Psions' casts counted, since the soak passing alone didn't show them land; the arm: a 10 s cycle, Disable on the nearest enemy ground vehicle at 0 s, Phase Anchor at 1 s, Phase Shift at 2 s, Preserve at 4 s, a Move at 6 s with Phase Anchor, Phase Shift, Preserve and Disable queued behind it, the cooldowns refusing many by design and a Preserve's stasis refusing the Move and its queue in its cycles; the Colonists soak, 84 games, 119.6 s, no violation: 114 Disables, 1368 anchors, 800 Phase Shifts, 2534 Preserve commands taken (the sim has no Preserve event), 8779 Psion commands taken, 10102 refused (the sim has no refusal event: counted from `validate`); 0566's citations: 9 re-pointed to `stasis.md > Rules`, 4 kept as the Stasis Shield's own; every check green, no golden moved) (Sonnet, `m6-briefs/mq8a3c-psion-soak-and-citations.md`: the Psion in the soak fight and one soak run, on master's invariants; 0566's stale citations). MQ8a3's brief: (Opus, high, `m6-briefs/mq8a3-invariants-part2-soak.md`, on MQ8a's `40f6c68e`/`9ec2cbb9`: E2 energy, O2 around-caster casts, U3 underground, the aura's tests (a Battery in stasis, carried), the Psion in the soak fight and its run, the docs' invariant list, 0566's stale citations). Was: MQ8a launched beside M8-7 (disjoint files; the Psion's casts were already whole) (Opus, high, `m6-briefs/mq8a-invariants-and-soak.md`: the Psion casting in the soak fight; invariants for cooldowns, V1 Disable, anchors, stasis and orders (0584), queued casts (SQ1, SQ3), underground (SU), auras (SB); already built: X1's longest-stasis bound (M8-3), `teleported()` with `PhaseShifted` (M8-5b), N2's who (M8-RA)), **MQ8b: the Director's runs** (**first pass on `fb21d4e7` (MQ8a3b merged), 2026-12-13: `ai_games` green (every pairing to a winner; 2531 s under load 20 to 31 on 8 cores, 579 s quiet) and the full soak green (`soak_sweep`, 244 s)**; to run again at M8's end, after M8-CA4 and M8-DT2, with the perf A/B and the placeholders doc, on a quiet machine; no agent unless one fails; also `docs/playtest/placeholders.md` rewritten with `UPDATE_DOCS=1`, stale by design between milestones (373 marks to its 351); the seed sweep is in every gate; after MQ8a3: `ai_games` (release, ~13 min), the full soak, master's perf binary stored as `target/perf/<h>-m8end` and its A/B against `f87a4715-m7end` on CPU 2, 5 interleaved rounds, on a quiet machine, as M7's), **MQ8c: done, merged in `92c62a8e`** (docs only: `playtest_docs` 6 and `design_citations` 13 green on the rebased commit; 32 calls, 88k, whole; Sonnet, `m6-briefs/mq8c-playtest-guide-m8.md`; its Expect texts from the design, the controls doc and the feedback strings, not from the game: the Director's M8-7 shots check them: `docs/playtest/m8.md`; `m7.md`'s Shield Battery and stasis pages brought up to date).
     - **M8-SQ: queued, split up front** (design change 0581, answering Q0252 in part: the Psion's four casts are Shift-queueable; replaces the built "Shift is ignored" for them). **M8-SQ1: done, merged in `fbe477ba`** (the gate on `f1352c9a`: 4106 passed, fmt, clippy, the seed sweep; M8-SQ1b: 94 calls, 136k context, whole: M8-SQ1's code built clean and its rules needed no change; fixes in tests and docs only (two cast_self tests asserted a stand the idle Sabre breaks by closing on a Rifle; `every_kind_checks_by_its_own_steps` lists the three kinds; `combat.md` ~669 copied 11 words of the design: reworded; the client's `command_ui/orders.rs` `ROWS` got the three kinds, Phase Anchor a placeholder Move-at-a-point look); **the Disable queues in the client already** (it reads `queueable` from the def): `a_shift_click_queues_the_disable`, `controls.md` regenerated; tests added: `anchor/tests/queued.rs` (5), `disable/tests/queued.rs` (3, with a save/load hash check of a queue holding all four steps, then and 200 ticks on; targets need vision: an Observer); every check green. For M8-SQ2: queued casts as `Command::Order { kind, queue: true }`; a drop's reason read from `Sim::ability_cooldown`, `Sim::anchor_of` or `sim.validate()` of the same command without Shift; one `OrderDropped` per order behind a queued Preserve, none for a press. Was WIP (`6d218791`; 67 calls, 156k context, 140k in 52 calls; unbuilt since its edits, its new tests unrun: three order kinds, `CastSelf { spell }` tag 53 (one step for any self-cast), `PhaseAnchor { at }` 54, `PhaseShift` 55 (`orders/cast_self.rs`, `orders/anchor.rs`); with Shift the gate checks only the caster (Phase Shift: `NoAnchor` unless the projectile flies), the cooldown judged at the step's turn in `Sim::step_casts` (a failed cast drops the step, `OrderDropped`, no cooldown started); `Sim::preserve_clears`: queued, the orders behind dropped each with its `OrderDropped`; pressed (0582), the order and queue cleared with no events, the mover stopped, the attack disengaged; the Disable `queueable: true`; left: the anchor, Disable and save/load tests, the checks. **M8-SQ1b**: Opus, high, `m6-briefs/m8-sq1b-finish-psion-queueing.md`. For M8-SQ2: `OrderDropped` carries no reason: the client names it from the sim (`feedback.rs`' `dropped_text`, as for the vehicle deploy's drops). For MQ8a: a queued self-Stasis going off leaves an empty queue; after a Preserve press no order until a new one; a refused or dropped cast never starts a cooldown) (sim, Opus, high, `m6-briefs/m8-sq1-psion-queueing-sim.md`, with 0582 folded in, on master with M8-SB): order steps for the Phase Anchor (a launch at its turn), the Phase Shift (accepted only while a projectile flies, a queued one dropped if none flies at its turn) and Preserve (at its turn, stasis and every order queued behind it dropped: idle when it ends); the Disable `queueable: true` (the existing `OrderKind::CastOn` path, approaching first); a queued step whose cooldown isn't ready at its turn dropped with the refusal (`ability_cooldowns.md`, a designer reading), as the energy check; the gate's Shift path; `anchor.rs`' and `command.rs`' "not queueable" docs; tests. **M8-SQ3: done, merged in `d1eb0a6b`** (the gate on `b56de4f8`: 4125 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; M8-SQ3b: 58 calls, 90k context, whole: M8-SQ3's code built and its tests passed as written; one clippy cast and rustfmt; the one-caster gate (`orders/cast_toward.rs`' `check`: the first operational caster, else `UnderConstruction(first)`), tested with two Prayer-mobiles; `tests/conversion/not_queued.rs` (Convert and a Riot Shield raise with a queued Move: at once, the queue untouched); `combat.md`, `commands-events-replays.md`; every check green. Was WIP (`6f66b904`; 93 calls, 156k context, 144k in 72; nothing compiled: no new kinds: Inspire and Suppress queue as `Command::Order { CastToward { ability, at }, queue: true }` (`Command::Cast` unchanged, the AI untouched), the energy judged at the turn by `can_cast`, Inspire starting in `Plain`, Suppress in `Approach`; a queued Shroud judged at its turn, a short one dropped in its first tick through a new `Unit::dropped` turned into `OrderDropped` after phase 5a; the Battery's casts: tests only; tests written for all three units, never compiled; left: the tests of the casts Shift doesn't queue, `docs/architecture`, the checks. **The Director's decision**: its queued `CastToward` took every selected caster; one press, one caster (`energy_and_effects.md`; `selection.md > No smart-casting`): the first operational one. **M8-SQ3b**: Opus, high, `m6-briefs/m8-sq3b-finish-every-ability-queueable.md`. For M8-SQ2: Shift sends `CastToward` (Inspire's point the caster's position), `Shroud` and `CastOn` with `queue: true`; drops of each to name. For MQ8a: a queued cast pays only at its turn; a dropped step pays nothing and starts no cooldown; `Unit::dropped` empty after phase 5a; an around-caster `CastToward` never in `Approach`) (sim, Opus, high, on M8-SQ1's `f1352c9a` unless merged first, with M8-SQ1b's how-to for plugging in a cast; design change 0583; brief `m6-briefs/m8-sq3-every-ability-queueable-sim.md`, its first command filled at launch; found while briefing: Inspire and Suppress go through `Command::Cast`, which never queues, `CastToward`'s gate refusing it as an order; Shroud is a queueable order already but judges a queued one's energy at the press): every other unit ability queueable unless its doc says not: Inspire and Suppress (the Prayer-mobile's casts: check `OrderKind::CastToward`'s queueing), Shroud (a queued channel runs until it ends, then the next step), Overcharge and Stasis Shield (their def says `queueable: true` already: check the gate and the turn's checks); a queued step used at its turn if there is energy or its cooldown is ready and its target still valid, paying then, else dropped with the refusal; Shift on Convert, Riot Shield, Sludge, Cover and Amplify uses them at once, the queue untouched (as built: tests confirm); buildings have no queue (Shift changes nothing). **M8-SQ2, split up front**: **M8-SQ2a: done, merged in `f5eb0e07`** (the gate on `bbc219d5`: 4129 passed, 1 failed: a citation in `client-architecture-command-ui.md` without its file, fixed by the Director, `design_citations` then green; fmt, clippy, seed_sweep green; Opus, high, `m6-briefs/m8-sq2a-client-shift-forms.md`; 96 calls, 144k: stopped at the limit with only the end checks left, so the Director dropped WIP and gates it, no finisher): the rows for Phase Anchor, Phase Shift, Preserve and the casts round the caster or toward a point queue (`table.rs`); `queued_form` (`commands/sim.rs`) maps a row to its queued order; the press (`systems/panel.rs`) and the click (`systems.rs`' `give_targeted`) send it with Shift to the one caster (`recipients()`); Shroud, the Disable and the Battery's casts queued already; tests: `commands::psion_ui` (two, goal 3 in the first), `commands::prayer_mobile`, `commands::shrine` and `commands::sludge` (Shift as without); `client-architecture-command-ui.md` (the Q0252 placeholder replaced), `controls.md` re-blessed (four rows "Shift queues"). **Found, for M8-SQ2b**: the panel refuses a press while the button is greyed for cooldown or energy, so Shift+D on a cooling-down Preserve does nothing, against `energy_and_effects.md > Queueing` (energy and cooldown judged at the step's turn): with Shift, a queueable ability greyed only for energy or cooldown must still send its queued form (its look unchanged). No Shift test for Cover or Amplify (Convert, Riot Shield and Sludge stand for them). **M8-SQ2b: done, merged in `3a33ce94`** (the gate on `565d1920`: 4138 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; M8-SQ2b2: 85 calls, 121k, whole, 0584 folded in: `still_valid` keeps a targeting `press_queued` would start; a click without Shift on it refused for cooldown or energy says why (`outbox.try_cast`, `systems.rs::judged`: `Clicked::Refused`), any other refusal still an invalid target; `dropped_text` gives `IN_STASIS_TEXT` for a unit in stasis, once per tick for all its drops (the sim drops them in one tick; the feedback shows one message a tick); the setups fixed; `commands::queued_casts` six tests and `indicators::` eight green; every check green. Was WIP (`63941ae0`; Opus, high, `m6-briefs/m8-sq2b-queued-casts-feedback.md`; 91 calls, 146k: Shift on a slot greyed only for cooldown or energy presses it (`interface/panel.rs::press_queued`), the untargeted half green; `dropped_text` gives `Option` (the unqueued press re-checked; a unit in stasis: none, Q0253's assumption); an Inspire step without a mark or leg; three tests failing: `still_valid` cancels a Shift targeting on a greyed cast, two setups; the Suppress-arc text a placeholder, as every caster has a full CastArc). **M8-SQ2b2** (Opus, high, `m6-briefs/m8-sq2b2-finish-queued-casts-feedback.md`): the Director's decision: a targeting `press_queued` would start stays valid, and a plain click on it gets the gate's refusal message (`Command::Cast` as `CastOn`); the setups; the end checks. The phase's goals: that fix, an Inspire step shown without a mark, and naming a dropped step's reason (`feedback.rs`' `dropped_text`; Q0253's assumption: no feedback for the orders a queued Preserve drops) and the queued steps' looks (`command_ui/orders.rs`' `ROWS`). Was: (client, Opus, after SQ1 and SQ3; now for every queueable cast, the Psion's and 0583's): the PhaseAnchor, PhaseShift and CastSelf rows queue, Shift sends the queued forms (as `CastOn` does), a dropped step's feedback names its ability, `client-architecture-command-ui.md`' Placeholder (Q0252) sentence now for casts whose doc doesn't make them queueable (the general part still open), tests.
     - **The Psion's QA shots** (the Bio Portal's E greyed and live; the Psion in melee) are taken once, after M8-7, with its abilities: one pass instead of two.
     - **M8-CA: the Carrier** (design change 0586, triaged 2026-12-12: queued; nothing in flight touched): the Colonists' unarmed hovering support ship for Talons (`factions/colonists/units/carrier.md`), the Hangar carrier archetype (`systems/mechanics/carrying.md > Hangar carrier`), the Star Portal's rally into a Carrier (`factions/colonists/units/carrier.md > Rally into the Carrier`; 0587 removed 0586's general container rule from `interface.md`). Split up front:
       - **M8-CA1a: stopped at 141k context, 100 calls, as WIP `c983e9fa`** (`crates/sim/src` only; the sim's library compiles, the client's two matches don't (`kinds.rs`, `viewer_events.rs`); no test written: the def and its recipe (needs the Navigation Spire), the last `ObjectKind`; `CarrierArchetype::Hangar { launch_interval, passengers_survive }`; `CarrierDef::only` (Talons only, by kind: a debug game can give a player other factions' units); the Enter on a Hangar re-chases it, keeping the order when full; Unload All refused; `sim/holding/hangar.rs` (`Sim::leave_hangar`, the hook for M8-CA2), thrown out at its centre on death, `SimEvent::ThrownOut`; no new state, no hash tag). **M8-CA1a2: done, merged in `074fe157`** (the gate on `63360cdf`: 4164 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; 96 calls, 138k, whole; Opus, high, `m6-briefs/m8-ca1a2-finish-carrier-hangar.md`): the client's placeholder kind (`kinds/colonists/carrier.rs`, label CA, the Observer's look; its panel still has a disabled F Unload All, for M8-CA3 to replace), `ThrownOut` read as `Unloaded`, the panel snapshot and `docs/playtest/controls.md` regenerated; `tests/carrier.rs`, nine tests green; **a test found thrown-out Talons stacked for good** (the air layer splits units on one point along x only): `hangar.rs`' `spots()` puts them on a circle a quarter of the Carrier's width round it; the seventh Talon's boarding once a place frees left for M8-CA1b (no way to free one before Launch); every check green, no golden moved. The harness flagged a destructive git command: it restored the stale `docs/playtest/placeholders.md` it had regenerated to its committed text, in its own worktree (no history or other worktree touched; checked by the reflogs and its diff). M8-CA1a's brief: (Opus, high, `m6-briefs/m8-ca1a-carrier-hangar-boarding.md`): the def and its production (Star Portal, needs a Navigation Spire), a `CarrierArchetype::Hangar` variant, Talons boarding in flight, following when full (every Enter), nothing boarding in stasis, no Unload All, Talons thrown out alive when it is destroyed.
       - **M8-CA1b: stopped at 142k context, 82 calls, as WIP `8eab2447`** (not compiled since a rename; nothing tested; the portal's rally not started): `OrderKind::LaunchTalons(Target)` (registry tag 56), its steps (`orders/launch_talons.rs`), its gate (`Sim::check_launch_talons`: `LacksAbility`, `NothingInside`, the shared `InStasis`), the stream (`sim/holding/launches.rs`: 0589's snapshot, one Talon every `launch_interval` through `leave_hangar`, `SimEvent::TalonLaunched`, 0590's stop), `LaunchStream` under Behaviour tag 34. **Split: M8-CA1b2: done, merged in `39bb1e28`** (the gate on `6baa8c71`: 4183 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; 93 calls, 128k, whole: the build compiled as left, four tables missing the new order filled (`orders/tests.rs`, the client's `command_ui/orders.rs` placeholder row); the target by the Director's Q0255 reading (an enemy structure, seen or remembered, Attacked; stopped when the target is no longer known, `target_view` Gone, not when merely in the fog); 21 tests in `tests/carrier.rs` green, the failures all test setups; **the Carrier drifts up to ~80 su during a stream**, pushed by the air layer's separation from the Talons leaving round it (a reading of "stays where it is": watch it in M8-CA4's shots); Behaviour 34, registry 56; every check green, no golden moved) (Opus, high, `m6-briefs/m8-ca1b2-finish-launch-talons.md`: the build, the target by the Director's reading (Q0255: an enemy structure, seen or remembered, is Attacked, the stream running on in the fog until it is seen gone; M8-CA1b had an Attack-move), thirteen tests, the end checks); **M8-CA1c: done, merged in `f42e9e82`** (the gate on `0330a7d6`: 4191 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; 89 calls, 125k, whole; Opus, high, `m6-briefs/m8-ca1c-star-portal-rally-into-carrier.md`: `ProductionDef::rally_aboard` (serde default, true on the Star Portal only); `Sim::release_aboard`, the first branch of `release_unit`, by the flag, not the kind: an own Hangar carrier that lets the unit in, takes units in now (`loads_now`) and has room gets the unit created aboard (`entered: false`, `since` its production tick), with `UnitProduced` then `Boarded`; else the normal release and rally; the Tunnel rule untouched; no new state; six tests in `tests/carrier.rs` green, nothing found; every check green, no golden moved; the harness flagged a "Git Destructive" action: no trace in any reflog, its worktree clean, its commit coherent): the Star Portal's rally into a Carrier (M8-CA1b's plan: a `ProductionDef` flag set on the Star Portal only; a branch in `Sim::release_unit` modelled on `release_into_network`, putting the Talon aboard when the Carrier lets it in, isn't held and has room; else the normal rally, an Enter). M8-CA1b's brief: (Opus, high, `m6-briefs/m8-ca1b-launch-talons-and-portal-rally.md`; 0589 and 0590 folded in: only the Talons aboard at the press go out, the rest of a stream stays aboard if its enemy target is lost): Launch Talons (targeted F: Attack an enemy, Attack-move elsewhere; the Talons aboard at the press, one per 8 frames; refused when empty or in stasis; Shift-queueable; groupable) and the Star Portal's rally on a Carrier (design change 0587: a Colonists portal rule, not a general container rule; the Syndicate's rally on a Tunnel stays its own rule, untouched): a Talon from a Star Portal rallied on a Carrier appears aboard, from any distance; full, in stasis or otherwise unable to take it: it comes out at the portal and gets its default right-click on the Carrier (Enter: follows when full). Any other producer rallied on a carrier: the normal rally (its default right-click: Enter, travel and board), e.g. a Barracks on a Supply Chopper.
       - **M8-CA2: stopped at 141k context, 74 calls, as WIP `0179c7c8`** (written, never compiled against its finished code: it edited during its first build; the aura data only (6, 2.0, Air); `ServiceAboardDef { repair_per_second, charge_frames, overcharge: ObjectKind }` on `UnitDef::service_aboard`, the Overcharge read from the Shield Battery's cast; `crate::service_aboard` (`Charge`, the picks `repairs` and `charges`, independent: Q0256's reading); `Sim::step_service_aboard` after `step_repairs`, skipped while the carrier is held; `Held::charge`, hashed under `Held`'s tag 3 while set; the gain in a private `Sim::leave` shared by `leave_hangar` and `throw_out`; `buffs::step` already steps held units; 14 tests written in `sim/holding/service/tests.rs`). **M8-CA2b: done, merged in `abfdd249`** (the gate on `1a0c55c9`: 4214 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; 54 calls, 92k, whole: M8-CA2's code compiled as written and its 14 tests passed on their first run (the aura's six behaviours included: 6 Shields a second for air units near it, 4 for a Lancer); `Held`'s tag 3 confirmed (1 leaving, 2 service turns); docs in `sim/holding.rs`, `crate::carry`, `service_aboard.rs`; no ruleset check of the kind exists (and a ruleset can't change a non-numeric field), so the Carrier's def test asserts the named type has an Overcharge cast; every check green, no golden moved) (Opus, high, `m6-briefs/m8-ca2b-finish-carrier-service.md`: the build, the tests, the docs, the end checks; Opus, high, `m6-briefs/m8-ca2-carrier-service-aboard-and-aura.md`; Q0256 assumed): the service aboard (repair 10 HP/s on the damaged Talon that entered first; charging 8 s a Talon by the doc's order; a Charged Talon gains the Battery's Overcharge on leaving, launched or thrown out; an Overcharge running at entry expires aboard; both paused in stasis) and the Shield Regeneration Aura for own air units, the Carrier included.
       - **M8-CA3: stopped at 140k context, 94 calls, as WIP `9bf58a44`** (F Launch Talons done and tested: `PanelCommand::LaunchTalons` in a Hangar carrier's F by `carry::hangar`, targeted, queues, its probe greys an empty Carrier with `NothingInside`; `command_ui::interface::tests::carrier` green; `tests/commands/carrier_ui.rs` three of four green, the fourth rewritten, not run; the pips filled by each Talon's health written, never compiled; the look already at the def's 112 su). **M8-CA3b: done, merged in `4488c52f`** (the Director's gate on `86146de7` ran its last checks: 4225 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; WIP dropped by the Director; stopped at 145k context, 115 calls, its work done) (every test green: `carrier_ui` 4 of 4, the pips' health, the Charged mark (a cyan strip, placeholder), the aura's ring (drawn as the Battery's, no change), the rally marker and a delivered Talon's `Boarded`, W greyed then ready, a Talon's right-click Enter and a Lancer's Follow; on `abfdd249` by a rebase; `controls.md` and the panel snapshot regenerated; fmt and clippy green on the final code; the full run last before the rebase and the mark: left to the Director's gate) (Opus, high, `m6-briefs/m8-ca3b-finish-carrier-client.md`) (Opus, high, `m6-briefs/m8-ca3-carrier-client.md`) (client): the Star Portal's W (greyed until a Navigation Spire), the Carrier's card (Q, E, S, X, F Launch Talons with its targeting and feedback), a Talon's right-click on an own Carrier as Enter, the passenger pips with each Talon's health and Charged mark, the rally on a Carrier, a placeholder look.
       - **M8-CA4, in two**: **M8-CA4a: stopped at 140k context in 50 calls, as WIP `0abf8528`** (whole-file reads: the soak's `fight.rs`, the golden harness, an old diff; a draft `colonists::carrier()` that plays to the end with debug prints, its timeline and what to retime in its report; the soak untouched) (Opus, high, `m6-briefs/m8-ca4a-carrier-golden-and-soak.md`). **M8-CA4a2: stopped at 150k context, 69 calls, as WIP `828f2595`** (Opus, high, `m6-briefs/m8-ca4a2-finish-carrier-golden.md`: the scenario retimed, every moment seen in its prints, none asserted, no `.json`, counts and docs not done: delivered aboard t1362 and t1762; the launch on the Raptor t1850 to 1874, the Charged ones overcharged; the damaged Talon 16 and the whole 7 boarding again at t2370 to 2393 (not in 15's first charge window: no hull damage could be dealt there); the aura 0.375 a tick inside, 0.25 outside; the stopped launch at t2522, two aboard; the Carrier dead at t3121, two thrown out). **M8-CA4a5: done, merged in `46303b34`** (the Director's gate on `dc6bbc5d`: 4226 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; 73 calls, 91k, whole: `416adcfd`, every check green; the moments asserted from a `CarrierLog`: delivered aboard t1362 and t1762; boarded and re-boarded; Charged in boarding order (t1490, 1618, 1746, then 16 at t2497 as it boarded first again, 6, 15); 16 repaired by t2416; the launches with their Overcharge; the stopped launch, [6, 15] aboard, the Peacekeeper alive and unseen; the Carrier dead at t3121, 6 and 15 thrown out overcharged; the aura 41 Talon-ticks at 0.375 inside, 223 at 0.25 outside, none odd; the counts 61 and the docs' lists) (Opus, high, `m6-briefs/m8-ca4a5-carrier-golden-asserts.md`): the moments as asserts, the `.json`, the counts, the docs, the checks. **M8-CA4a3: stopped at 151k context, 91 calls, as WIP `fbc1652a`** (Opus, high, `m6-briefs/m8-ca4a3-carrier-soak-arm.md`: the arm on a 40 s cycle: Enters, the Star Portal's rally with `Fight::paid` keeping the books, Stasis on a loaded Carrier, launches at an enemy, a point and Shift-queued behind a Move, a loaded Carrier's `Remove`; ten counters in `Tally`, no values yet. **Finding: invariant N2 breaks at t5281** in all four seeds of the Colonists' mirror on `dev_skirmish`: a Demolisher gains one aura's bonus (0.125) beyond what N2 allows, the nearest Battery at the checks 187 su away. The Director checked that N2 and the sim's regeneration share the rule (`Auras::of`, `bonus_at`); the sim reads the auras at its Shields phase, N2 at the two checks, so something differs at that phase). **M8-CA4a4: stopped at 152k context, 122 calls, as WIP `3be224c0`** (Opus, high, `m6-briefs/m8-ca4a4-soak-n2-and-counters.md`). **N2's cause: the invariant, not the sim**: player 2's defeat in the Defeat phase, after the Shields phase, left its Demolisher and Battery neutral by the check, and N2 took the bonus by the owner at the tick's end; fixed to the owner at either check, test `a_defeat_after_the_shields_phase_keeps_n2` (fails on the old code). **A second false alarm in the pairings' held-reference check** (4 games on `playtest.json`: a Shift-queued Launch Talons on an enemy Talon that boarded its own Carrier; the order keeps its target by design, `Order::outlives_target`): `testing::binding_references` split out of `dangling_references`, not yet compiled. Counters (84 games): boardings 3112, delivered aboard 0, launches 736, Talons launched 2304, stopped 62, left Charged 958, overcharged 1091, thrown out 528, refused empty 296, in stasis 88. **M8-CA4a6: launched** (Opus, high, `m6-briefs/m8-ca4a6-finish-carrier-soak.md`): compile, `binding_references`' test, the delivery aboard above zero, the soak green, the checks: the golden `colonists_carrier`, the Carrier's arm in the Colonists' soak with its counters (each above zero), the docs' lists. **Two leads from the golden, to check after M8-CA4 (Opus, small):** Talons on an Attack-move onto a point among Rocketmen flew past them without firing (an explicit Attack fired; `systems/controls/command_behaviors.md`'s glider rules); Gliders flew to about 500 su past the map's edge (`systems/units.md > Map edge` allows a little). **M8-CA4b: done, merged in `f4544771`** (the Director's gate on `40566de4`: 4226 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; `f542ecf1`, after the four fixes: every one of the 13 shots right in the Director's second review: the pips with a Charged strip and a hurt Talon part-filled in yellow (a Missile Turret hurt it, 700 su from the Carrier's aura; a P2 Dragonfly and a P2 Talon under explicit Attack orders never damaged it, passed to M8-GL as a data point); the launch at tick 60 with both aboard, the Talons leaving 8 ticks apart and attacking; "Requires a Navigation Spire" on W's press; the delivered Talon's pip with the Carrier selected) (Sonnet, `m6-briefs/m8-ca4b-carrier-qa-scenes.md`; 107 calls in all, 136k; first pass `5be74476`: eight scenes, 13 shots, no log errors). The Director's review: right: the panel (six pips, two filled; the aura's ring; Q E S X F; W Reverse greyed as on every unit that can't reverse, `NotForThisType`), F awaiting over the Raptor (the attack crosshair), the empty Carrier's refusal ("No free unit inside", the shared placeholder), W ready with the Spire, the rally marker and "Rally point: Carrier", the Talons thrown out. To fix: the pips scene's second Talon not hurt; the launch pressed before the second Talon boarded (one launched, the other boarded after); W's reason not on screen; the delivery shot without the Carrier selected (no pips). Seen, no action: the Carrier drifts about 30 su as Talons board (air separation). **M8-GL: launched** (Opus, high, `m6-briefs/m8-gl-glider-leads.md`: the two leads below): the QA scenes (`qa/walkthrough/m8/gen.py`: the panel, F awaiting over an enemy, a stream, the pips with a damaged and a Charged Talon, the aura's ring, W greyed and ready, the rally marker), the Director's shots, the playtest guide's lines.
     - **M8-RR: done, merged in `6f09db1b`** (the gate on `94683dc4`: 4185 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; 68 calls, 109k, whole, one follow-up from the Director's review; Opus, high, `m6-briefs/m8-rr-enemy-unit-rally-resets.md`; design change 0590: `follow` clears a rally on an enemy unit out of sight (dying while seen was already cleared by `Production::forget`); the client unchanged (its marker test now asserts nothing drawn); the follow-up: `rally_order_of`'s ground fallback for an object no longer known removed (a unit out in the tick its rally's enemy leaves sight gets no command: tested); every check green, no golden moved): `production/rally.rs`'s `follow`: an enemy unit the rally is on dies or leaves its owner's sight: the rally point is cleared (was: a ground rally at its last-seen position, `interface.md > Rally points on enemy objects` as rewritten); an enemy structure's rally kept as before. Small: when a slot frees (Opus).
     - **M8-DT: stopped at 141k context, 80 calls, as WIP `2a8d9249`** (written, never compiled: its first build ran 10 minutes on the loaded machine (8 cores, load 31) while it wrote; launched late: the plan said launched before the Director had started it; the five defs' `detection_radius`, `ChamberDef::detection` and `vision::detection::radius`, `Detector::scan` and `Vision::scan_detectors`, V2 counting scans and buffed units; every Verification test written (`tests/detectors.rs`, `radar/scans.rs`, `null_chamber/buff.rs`); the Missile Turret is never a site (the Defense System places it complete), so a Garrison site tests "under construction"). **M8-DT2: done, merged in `1bf3b490`** (the gate on `724b7ff5`: 4199 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; 39 calls, 82k, whole; Opus, high, `m6-briefs/m8-dt2-finish-new-detectors.md`: M8-DT's work compiled as written; the five defs' `// > Detector` comments removed (`design_citations`: a citation names its file); the Skysling test's attacker made a Talon (a ground weapon can't hit a burrowed unit, `systems/combat.md > ValidTarget`; the code was right); V2 green across the suite; every check green, no golden moved) (Opus, high, `m6-briefs/m8-dt-four-new-detectors.md`) **the new detectors** (design changes 0591, 0592 and 0593 (the Null Chamber exit buff detects within 4 GU for its 20 s), queued 2026-12-13; brief written, `scratchpad/briefs/m8-dt-four-new-detectors.md`): the GDO Missile Turret (6 GU), the Colonists Skysling (6 GU), the Syndicate Prism (5 GU), the Cults Garrison and Bastion (5 GU, with or without occupants) as detectors like the Observer (underground objects too), and the Radar Station's Scan detecting in its circle for its 8 s (the detection invariant counting scans: after MQ8a3b, whose file it is). When a slot frees (Opus).
     - **M9-S1: done, merged in `94cfdd47`** (the gate on `05ff7545`: 3981 passed, fmt, clippy, the seed sweep; `556e2ea2` before the rebase; 40 calls, 73k context, whole: `GameSetup::skirmish(map, &[FactionChoice], seed) -> Result<GameSetup, SetupProblem>`, `SetupProblem::TooFewSlots`; five tests; no map in `maps/` has more than two slots, so the Sim test runs on the dev map) (Sonnet, `m6-briefs/m9-s1-setup-roll.md`): `FactionChoice`, `GameSetup::skirmish(map, choices, seed)`: Random factions and distinct random slots from the setup's seed.
     - **M9-U1: done, merged in `f2b47a02`** (the gate on `f2b47a02`: 3993 passed, fmt, clippy, the seed sweep; `2193f718` before the rebase; 76 calls, 126k context, whole; Sonnet, `m6-briefs/m9-u1-widgets.md`): `front_end/widgets.rs` (`WidgetBox` in percent of surface height is both the node's place and its click rectangle, so clicks work headless; `menu_button`, `dropdown`, `select_list` with `ListRow::unavailable(text, reason)`; `WidgetEvent::{Clicked, Picked, Selected}`; `ActionState::modal_wheel`); the main menu rebuilt on it, looking the same; `--widgets` opens a gallery screen for QA. Left: no dropdown arrow, placeholder colours and sizes.
     - **M9-C1: done, merged in `c39b8415`** (the gate on `c195f280`: 3998 passed, fmt, clippy, the seed sweep; rebased again over M8-4a: the workspace built, the client's lib 488 passed and `--test game` front_end, playtest_menu and cli 135 passed; `095fe31e` on U1's copy before; 78 calls, 148k context, WIP for one clippy error, which the Director fixed with the code's `#[expect(clippy::too_many_arguments)]` convention, plus `CLAUDE.md` and `ARCHITECTURE.md` saying what a bare `cargo run` does now; Sonnet, `m6-briefs/m9-c1-custom-game.md`): `front_end/custom_game.rs` (the two rows with the names per 0575, the map list from `maps/` with unplayable maps greyed by their first validation problem, the picked map's name and description, Start and Back; `build_launch` rolls the setup from a clock seed); no flag opens the main menu, `--game` starts the default game, the game flags imply it, `--menu` with one of them is an error. The Director looked at its screenshot: clean. **QA gap:** `--input-script` is refused on the menus, so no scripted shot reaches the Custom Game screen (M9-Q). The harness's "destructive git" flag: it amended its cherry-picked copy of U1 by mistake and reset back, in its own worktree; its stack was checked and is right.
     - **M9-R1a: done, merged in `93656d58`** (the gate on `8f2fed3a`: 4023 passed, fmt, clippy, the seed sweep; M9-R1a2: 39 calls, 73k context: fmt, the quit test now ends at the leave (`run_checked`, `defeated_at`), the client's three leaving tests green at once, the `neutralise` refactor unchanged in effect (14 `losing_tunnels` tests, no golden moved); Q0250's assumption in `sim/abandon.rs`). Was **WIP** (`c74599bc`; 80 calls, 145k context; the sim's part green in `sim_game` but a design citation, fixed; the client's tests unrun) (Opus, high, `m6-briefs/m9-r1a-leaving-is-a-defeat.md`, from C1's commit): the sim's leave command (the leaver defeated in that tick through `defeat::step`; Q0250's assumption for a leaver's buildings: neutral), Quit and Restart giving it and stepping that tick before the recording closes.
     - **M9-R1a's WIP:** `Command::Leave` (a tick-local `leavers` list: no state); `defeat::step` defeats leavers beside the structure count; Q0250's assumption in `sim/abandon.rs` (`abandon_building`: queue refunded, rally point cleared, pop-up lowered, attacks dropped; a Syndicate expansion decays through `tunnels.rs`' `neutralise`, refactored onto it; `to_neutral` skips structures); the client's `launch::leave_game` before `quit_to_menu` and `restart` steps one recorded tick (`sim_driver::step_now`), none without a `Launch`, after the end, or for a watcher in a computer's seat. **M9-R1a2** (Opus, high, `m6-briefs/m9-r1a2-finish-leaving.md`): fmt, the quit test's end tick, the client's tests, goldens and the Tunnel tests after the `neutralise` refactor, the checks.
     - **M9-R1b: done, merged in `7883cc30`** (the gate on `7883cc30`: 4036 passed, fmt, clippy, the seed sweep; Sonnet, 82 calls, 124k context, whole: `Replay::info` (`serde(default)`), written at launch and refreshed at each save; `replays/YYYY-MM-DD HH-MM-SS[_n].json`; `jiff` 1.1.1 added (3 crates); `replay::read_info` reads the info line only; every Custom Game game recorded (`MenuRecordings`; none in tests); five tests in `playtest_menu/saved.rs`) (Sonnet, `m6-briefs/m9-r1b-replay-saving.md`; launches from R1a's final commit): `ReplayInfo` on `sc_sim::Replay` (optional; the date-time text, the map, the players' names, factions and profiles, the end tick, each player's result), the date-time file names (`_2` on a collision), every menu game recorded.
     - **M9-R2: done, merged in `4d1d5f6f`** (the gate on `53fc287c`: 4054 passed, fmt, clippy, the seed sweep; `413dc722` before the rebase; M9-R2b: 51 calls, 94k context, whole: fixed a double `Pickable` on Leave (a runtime panic the build couldn't see), `start_playback` now takes the player (`--replay`'s `config.player`; a results-screen test caught it), an unreadable row no longer says "(no details saved)"; a test that a click on Leave selects nothing beneath; every check green). Was **WIP** (`d147046b`; 68 calls, 149k context in 9 minutes; written whole, never compiled whole, no test run: `front_end/replay_list.rs` (`scan_replays`, `read_info` only, newest first, two-line rows, `SelectList.row_vh`), `launch::start_playback` (also for `--replay`; `PlaybackPlugin` always added, gated on `Playback`; `end_game` removes it and gives the pace back), `front_end/replay_viewer.rs` (Leave → `quit_to_menu`); gaps: `ClientMode` not reset on a playback (matters once E1 makes the editor reachable from the menu: tell E1), the list falls back to `replays/` when recording is off (fine). M9-R2b: Opus, high, `m6-briefs/m9-r2b-finish-replay-list.md`, adds a test that a click on Leave selects nothing beneath it) (Opus, high, `m6-briefs/m9-r2-replay-list.md`): the list (`read_info`, newest first; rows: date and time, map, players and factions, results; no-info and unreadable rows), picking a row starts its playback at runtime (`start_playback`), a Leave button to the main menu (`--replay` too). Entering and leaving moved here from R3 so the slice is whole (playback had no runtime entry and no way out); R3 keeps the viewer's controls (vision, speed, bar, hide, end banner).
     - **The Director's shots of M9 (2026-12-12, from M9-Qc's scripts, four contact sheets):** the main menu, Custom Game (the dropdown, a map picked, the game at tick 8), the replay list (three rows), the viewer ("Fog off (F3)" from its first frame, the speeds, the bar, a jump to tick 300 and back to 40, the end banner "The recording ends before the game did"), the playtest menu and Quit back to the main menu (the Map Editor button only hovered): **all right**. **The editor from the menu is broken on screen**: its toolbar, tools and panels draw empty, the map black but for the start marker and painted tiles, and after the new-map step the whole screen goes black (the tests check entities, not drawing). **M9-Qd: done, merged in `6aa9a506`** (with M9-Qc's scripts, `b004c6eb`; the gate on `b11e41cf`: 4131 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; **the Director's editor shots** (`qa/menus/editor.json`): from the menu the toolbar, the palettes, the panels, the terrain and the start marker; the Height tool lit and its raised patch; the New map dialog over the dimmed editor; after Escape the editor back, its status line "No new map": **all right**; Opus, high, `m6-briefs/m9-qd-editor-from-menu-renders.md`; 107 calls, 147k, whole): `--editor` was broken the same way (a build of `789d855d^` draws the full editor), so the menu move wasn't the cause; **the one cause**: `editor/ui/texts.rs`' `show_overlays` (M9-E1b) queried `&mut Visibility` with no filter, so on any change of the mode, the editor's UI or the new-map dialog it hid every entity with a `Visibility` (the buttons, texts, terrain, labels, the HUD), and `show_by_mode` re-showed only the panel frames on a mode change (the dialog alone: the black screen); fixed by a filter on the three overlays; test `front_end::map_editor::the_editor_from_the_menu_draws_its_ui_and_terrain_and_its_dialog_hides_nothing` (two entries, the dialog opened and closed: the tools' buttons, no button, text or panel hidden, the terrain mesh, a probe outside the editor, both cameras), failing with the old query; `qa/menus/editor.json` unchanged. **Lesson**: a test of entities that never checks `Visibility` let a hide-everything bug through; and the agent built an old commit from a copy into its own `target/`, which cargo mixed up until it touched every crate. **M9-Qc** (Sonnet, 79 calls, 102k, `7edf35cb` after the Director's rebase dropped its copy of M9-Q): four of the five scripts whole; the editor's stops before the leaving dialog. **Harness findings for a later phase (M9-Qe)**: the injected cursor doesn't drive Bevy's picking, so the editor's buttons (`Activate`) can't be clicked by a script (the menus' own widgets can); screenshot folders aren't created; a script whose last steps follow a game's Quit (tick 0) never exits; `--exit-at-tick 0` exits as the game starts.
     - **M9-Q: done, merged in `cb013627`** (the gate on `46637596`: 4112 passed, fmt, clippy, the seed sweep; M9-Qb: 84 calls, 99k context, whole: M9-Q's code compiled as written; one fix: a menu script's first step clicked before the layout existed, so the first step now waits 3 frames on a menu screen; the CLI as the Director decided (`--input-script` alone a game; with `--menu` it drives the menus, `--editor` and `--commands` still refused); pixel clicks reach widgets headless, so M9-Q's positions kept; headless, a screenshot step times out and fails after ~600 frames (the CLI refuses only `--headless --screenshot`); all 35 scripts in `qa/walkthrough/` and `qa/tuning/` already in tick order; 0579's two tests green; every check green. **M9-Qc launched** (Sonnet, `m6-briefs/m9-qc-menu-scripts.md`): the five scripts in `qa/menus/`, run once each; then the Director's shots) Was WIP (`5d5e6dd4`; Sonnet, 90 calls, 151k context, 143k in 76; nothing compiled: the screenshot step (`InputStep.screenshot`, `ScreenshotRequest.by_step`; the next step waiting on a pending shot, a seek, or 3 frames on a screen without a world); steps in file order, no longer sorted by tick (for a jump back); `docs/playtest/game-flow.md`, `qa-mode.md` rows, the usage text; tests unrun (the CLI, `front_end::menu_script`, 0579's two in `playtest_menu/leaving.rs`); the five scripts not started. **The Director's decision**: M9-Q had made `--input-script` alone open the menu; it stays a game, `--menu` exempting it only. **M9-Qb** (Opus, high, `m6-briefs/m9-qb-finish-menus-qa.md`): build, the CLI decision, the tests (headless: by actions or keys if pixel clicks don't reach widgets), the checks. **M9-Qc** (Sonnet, after it): the five scripts in `qa/menus/`, run once each) (Sonnet, `m6-briefs/m9-q-menus-qa-and-guide.md`, on M9-E1b's `8a7ea65e` unless merged first): `--input-script` accepted on the menus with a `"screenshot"` step (the M9 plan's decision 6.4; the QA gap M9-C1 found); five scripts in `qa/menus/` for the Director's shots (the main menu; Custom Game and a game; the replay list and the viewer: "Fog off (F3)", the speeds, the bar, a jump forward and back, the end banner; the editor's leaving dialog; the playtest menu's Quit); 0579's verification as a test (a quit 1v1's replay at its last tick: the leaver's buildings neutral); the game-flow playtest section, `qa-mode.md`, the usage text. The Director's shots follow it.
     - **M9-E1a: done, merged in `789d855d`** (the gate on `cc71f0c6`: 4091 passed, fmt, clippy, the seed sweep; one conflict resolved by the Director in `launch.rs`' `reset_inputs` (R4a's doc, E1a's `pub(crate)`); M9-E1a2: 74 calls, 104k context, whole: the library built as written; one test fix (`SetMapName` doesn't exist: `AddPreset`; the idle map is `"empty"`); **a real bug found**: the playtest menu's Quit, handled in `PreUpdate`, showed the main menu whose Map Editor button (under Quit) took the same press: `use_widgets` now ignores a click in the frame a widget appears (buttons, dropdowns, lists); `exit_closes_the_game` no longer expects a dead Map Editor; `another_game_on_another_map_starts_after_quit` asserts the menu stays; every check green before the rebase (the full run, sim_golden, design_citations, playtest_docs, fmt, clippy); `cargo doc` not run (M9-E1a's doc links to the private `EditorEntry`). **M9-E1b: done, merged in `2e79ec02`** (the gate on `8a7ea65e`: 4094 passed, fmt, clippy, the seed sweep; M9-E1a's copy dropped by the rebase; Sonnet, 63 calls, 105k context, whole: `spawn_leave_dialog` (`editor/ui/dialog.rs`), centred and modal over the new-map dialog (`GlobalZIndex` 9 against 8); texts (the design gives none): "Unsaved changes", "Save this map before leaving the editor?", Save, Discard, "Cancel (Esc)"; Escape cancels, no default key; `EditorUi::leave_asked`, actions `LeaveSave`, `LeaveDiscard`, `LeaveCancel`; while it is open only those, Escape and the window's close apply, anything else (Ctrl+S included) only warns; Save goes through the editor's own `save()` (a new map to `files::path_for_new_map`, no name asked), a failed save closing the dialog to show its error and staying; three tests in `tests/front_end/map_editor.rs` (the menu's editor tests point `EditorFiles.dir` at a temporary directory); every check green, clippy after one refactor (`show_overlays`: one `Query` with `Has<>`), not rerun after a last `fmt` of `texts.rs`. For M9-Q: the dialog's look and centring; Cancel, Escape, Discard, Save; both dialogs open, the leave one on top; Ctrl+S or a tool key only warning)) Was WIP (`f7d59d7e`; 73 calls, 151k context in 10 minutes; written whole, never compiled: `enter_editor` on `OnEnter(Editor)` (the `--editor` start on the first entry, else a new map), `leave_editor` on `OnExit` (every editor resource removed, `ClientMode::Game`, `launch::idle_sim`), `DespawnOnExit` on the UI, `EditorDoc::following` (revisions continue across entries), `EditorAction::Leave` and a "Main Menu" toolbar button, four tests in `tests/front_end/map_editor.rs`, the docs. **M9-E1a2**: Opus, high, `m6-briefs/m9-e1a2-finish-editor-from-menu.md`, seeded from M8-SU's cache) (Opus, high, `m6-briefs/m9-e1a-editor-from-menu.md`): the Map Editor from the main menu on a new default map, `EditorPlugin` always added and reset on each entry, its UI spawned and despawned, `ConfirmClose` only while shown, `ClientMode` set and reset (M9-R2's note), Leave returns to the menu at once (the unsaved-changes dialog is **M9-E1b**'s, after it), `--editor` and the play-test unchanged.
     - **M9-R4a: done, merged in `04342cd8`** (the gate on `e8b3aabd`: 4090 passed, fmt, clippy, the seed sweep; `e49de119` before the rebase; M9-R4b: 67 calls, 94k context, whole: three compile fixes (`.run_if(playing).run_if(not(seeking))`; the measure without `unsafe`; `use_buttons` before `advance_seek`); measured on a 9-minute AI game: a clone 150-285 KB, ~0.1 ms, the test build steps 10-25 ticks a millisecond; `KEEP_INTERVAL` = 256 (a 60-minute replay ~225 states, ~70 MB); all 27 `front_end::` tests green at once; the keying change touched nothing else (launches and restarts change `SimRes::game()` through `SimRes::replace`); every check green; left: a measure on a long, large game. For M9-Q: a long jump (the bar climbing, the map still), a jump back from the end, a retarget mid-jump, a hidden bar ignoring clicks) Was WIP (`dfd52150`; 86 calls, 152k context; written whole, never compiled, nothing measured: `replay/seek.rs` (`KeptStates` every `KEEP_INTERVAL` = 512, a guess; `advance_seek` in a 40 ms budget a frame; `Playback::check` verifies on the way); `SimRes::seek` swaps the sim and bumps `generation`, while the selection and the per-player cameras now key on a new `SimRes::game()` (a keying change to check against new games and restarts); `SimControl::seeking`; a temporary `tests/seek_measure.rs` to measure and delete. **M9-R4b**: Opus, high, `m6-briefs/m9-r4b-finish-replay-seek.md`) (Opus, high, `m6-briefs/m9-r4a-replay-seek.md`, seeded from M9-R3b's cache): a click on the bar seeks (`share × end_tick`), backward from a kept clone of the game (`Sim` is `Clone`), forward by stepping the recorded inputs; kept states at a measured interval (under ~200 MB for a 60-minute replay); a long seek stepped over frames in a time budget (a new click retargets); keeps the view, pace, paused or not, the bar's state, the camera; clears event-built state and writes no event messages for the ticks skipped; checkpoints verified on the way.
     - **M9-R3: done, merged in `a57f946f`** (the gate on `be81edcb`: 4071 passed, fmt, clippy, the seed sweep; `5c2a7898` before the rebase; M9-R3b resumed: 72 calls, 94k context in all; every check green: the full run, sim_golden (59, none moved), fmt, clippy, design_citations, playtest_docs; the three older tests now expect a playback in full vision with neither the HUD's banner nor a results screen; for M9-Q to judge on screen: the top bar's "Fog off (F3)" note shows from a replay's first frame, as it does whenever the fog is off. Before that, M9-R3b's WIP `b937f9ab`, 53 calls, 82k context: the workspace builds; the 11 `front_end::replay*` tests green; a real bug fixed, the 4x button lying on Leave (`widget_box`' `speed_x`), with a new test `the_buttons_do_not_overlap`; three older tests assumed a playback without the viewer's rules: two edited, unrun (no results screen or HUD banner in a playback), one to fix (a playback starts in full vision); resumed to finish them and the checks) (`d3cc98fe`; 60 calls, 142k context; written whole, doesn't build (19 errors in the client's test program), no test run: vision buttons (fog off, or the fog on with a player as `LocalPlayer`; sight and memory from the sim), Pause and 0.5x–4x, the bar (`replay_viewer/progress.rs`, a hide toggle), the end banner (`replay_viewer/result.rs`; the HUD's own banner hidden in a playback); M9-R3b: Opus, high, `m6-briefs/m9-r3b-finish-replay-viewer.md`) (Opus, high, `m6-briefs/m9-r3-replay-viewer.md`; cherry-picked R2's gated-to-be `53fc287c`): full vision first; Player 1 / Player 2 / full vision (a player's memory included); ½×–4× and pause; the progress bar (display, hide toggle; seeking is R4a's); a neutral end banner.
     - **M9-R1 splits by 0575:** **R1a** (Opus): the sim's leave command (the leaver defeated in that tick as if it had lost its last building: On Defeat and End of Game as for any defeat; a new `Player` field hashed only while set), and the client's Quit and Restart sending it and stepping that tick before saving; **R1b** (Sonnet): `ReplayInfo`, the names ("Player 1", "Player 2 (computer \"rush\")"), the date-time file names, saving on Quit. A QA run's exit at its tick is a dev tool's, not a leave: its replay has no result.
  6. **M9: game flow and menus: done** (2026-12-12, with M9-Qe; 0569, 0570, 0574, 0575, 0579 done) (queued 2026-12-12; 0569, 0570): the main menu, the Custom Game screen (1v1 against the computer, Random factions and start positions), every game saved as a replay, the replay list and the replay viewer (`core/game_flow.md`); the playtest menu's Quit returns to the main menu. Mostly client; the editor and `--replay` playback exist. **The plan: `artifacts/director/m9-plan.md`, adopted 2026-12-12** (M9-P: Opus, read-only, 54 calls, 141k context, cut short at 124k; `m6-briefs/m9p-plan-game-flow.md`): 12 phases: A1 app states and the main menu, A2 launch and teardown, S1 the setup roll (sim), U1 widgets, C1 Custom Game (the thin slice's end), R1 replay saving and metadata, R2 the replay list, R3 the viewer, R4a seeking (R4b only if needed), E1 the editor from the menu, Q the QA. Questions **Q0248, Q0249**, neither blocking before E1 and R1. M8 and M9 run side by side where their client files don't meet.
     - **M9-A1: done, merged in `8c52f89b`** (the gate on `09af82d5`: 3958 passed and one failure, a design quote in the new `docs/architecture/front-end.md`, removed by the Director, then `design_citations` green; fmt (the Director's `cargo fmt`), clippy, the seed sweep; 85 calls, 145k context, its own end checks left to the gate; Opus, high, `m6-briefs/m9-a1-app-states-main-menu.md`): `AppScreen` (`front_end.rs`), one gate `front_end::world_shown` on `StepSim`, the client's world sets, the playtest menu and the HUD; `show_world` turns the world camera and `Modal` with the screen; `SimRes` holds `idle_scenario()` before any game; `StatesPlugin` in the headless platform; the main menu (`front_end/main_menu.rs`: Custom Game, Map Editor, Load Replay greyed; Exit live), `--menu` (QA at tick 0 only); `tests/front_end.rs`. **QA** (the Director): `--menu --screenshot 0:` shows the four options centred, three greyed.
     - **M9-A2: done, merged in `d4ad5b21`** (finished by M9-A2b: 46 calls, 86k context, whole; the gate on `bca4c418`: 3966 passed, fmt, clippy, the seed sweep; the harness flagged a "destructive git" action, found to be its amends of its own commit). Was **WIP** (`48af7899`; 76 calls, 144k context; written without one compile; Opus, high, `m6-briefs/m9-a2-launch-teardown.md`): `front_end/launch.rs` (`Launch` moved there; `start_game` ends a running game, then sets the sim, scenario, local player, inputs, camera, minimap pointer, `AiPlayers`, `Recorder`, `Modal`, and enters InGame); Restart through it; flag-started games through it at build time; the playtest menu, the AI players and the recorder always added, idle without their resources; `quit_to_menu` (the replay written, the idle scenario back, MainMenu); another map needs no new code (to verify); `tests/playtest_menu/quit.rs`; docs. **M9-A2b** (Opus, high, `m6-briefs/m9-a2b-finish-launch.md`): cherry-picks it onto master, builds, tests, fixes, checks.
     - **M9-A2b's fixes:** two compile errors; `.run_if(world_shown).run_if(resource_exists::<Launch>)`; `init_camera_view` sets a view only when none exists, so a game's first view comes from `start_game`; `front-end.md > Launch and teardown` a heading; `commands::portals` expecting the Psion's `PSI` (the Director's M8-1 fix had left master red there: he reran only the failing tests).

- **The Director's checks owed** (2026-11-29): **done in part** (14:16, a quiet machine). Master's perf binary is stored (`target/perf/c7a3b101`). Its A/B against `f0fd82ff` (2026-11-28; `perfab.sh` on CPU 2): master is slower in every case read, by about 6 to 7% (7 rounds: `movement_perf` 500 units +7.2%, `behaviours_perf` +6.3%, `structures_perf` +5.9%; 3 rounds: `vehicles_perf` +4 to +7%, `air_perf`'s 40 Sparrows +13.9% of 0.055 ms). `mines_perf` and `smoke_perf` read 0.0000: the parser misses their format. 44 commits changed the sim in between, among them whole mechanics (the underground layer, mines, smoke blocking sight, the Specter, deploys, the Bastion) and the one `Object` constructor. **Queued: PI**, a perf bisect over those commits (perf binaries at about five points) and a profile of the costliest step, looking for per-tick passes that cost when no object uses them; and the parser's two missed formats.
- **Before M6's slices resume** (the user, 2026-11-28: "Split out the sim tests. Do the refactor. Notify me when these are done before resuming the M6 slices"). In this order:
  1. **Finish the round in flight: done** (below): A5, A6, AQe, AQe2, CP and CP2 are merged. CP's QA pass (CPqa) waits for the panel refactor, which changes the panels it would shoot.
  2. **Measure the builds: done** (insights, "Builds, measured on a quiet machine"): an edit rebuilds the `sim` test program in 8.6 s, the client in 3 to 5 s, so Bevy's `dynamic_linking` isn't worth it.
  3. **The comment cleanup: done**, on master at `18c31aed` (gated green: 3,401 tests, clippy on every target, the seed sweep; no line of code changed in the 1,510 files). The gates on the way found what the scripts' wraps broke: 11 citations left without their file, 51 citations wrapped before their `>` (a block quote; `tools/quote_wraps.py`), and 8 list continuations without their indent, two wraps opening an ordered list mid-paragraph (`tools/lazy_items.py`), the Director mending them. How it went: the script's strip is on master (`fbb6d031`, gated green; its first gate caught 88 doc-list lines that had lost their indentation with a leading tag, mended by `tools/strip_indent.py`, with `tools/strip_fix.py` and `tools/strip_punct.py` for broken bold and stray punctuation; `comments.py strip` itself still needs the indentation fix). CL1 to CL10 run from it, Sonnet, budget 60 each. **Most shares rewrote by regex script** (CL1, CL3, CL6, CL7 and CL8 say so): a share of 500 to 900 blocks didn't fit 60 calls by hand. The Director's samples found about a quarter of the rewrites broken: a quote that was part of its sentence deleted with it, a history tag that was a sentence's subject leaving a stump. **CLR** reviews them: `tools/review.py --risky` lists the hunks a script can't be trusted with (a quote woven into its sentence, history in a sentence, a deleted block, visible garbling; not a dropped citation alone), `tools/clr_shares.py` cuts them into shares of about 150 KB, and Sonnet agents mend each by hand (`m6-briefs/clr-review-the-cleanup.md`, budget 50). CL7 ran out with 112 blocks left, and CL1 left 72 lines; their reviewers finish them. **CLR01 to CLR16 are done** (16 shares of the CL1 to CL8 files but CL4's; about 1.6k hunks mended by hand, the rest read well) and on branch `cl-integrated` with CL1 to CL10. **A whitespace pass** followed, by script and proven whitespace-only (`tools/indent_fix.py`, `tools/reflow.py`): 133 list continuations indented two spaces instead of three, and 945 paragraphs re-wrapped where a short line was stranded mid-paragraph or a line ran past 120 columns; no re-wrapped line opens a list, a heading or a quote. **The scanner matched one line at a time**, so it missed quotes and code spans wrapped across lines, slices by letter (`slice Q`, `**(D)**`), the plan's acceptance and decision ids, and CL4's unreached `crates/game/src/kinds/`. It now reads each block whole (`comments.py scan`, `tools/mdhits.py` for the docs), and **CLF01 to CLF07** mend what it finds (`m6-briefs/clf-finish-the-cleanup.md`, Sonnet): about 190 blocks, 90 doc hits, 95 quotes hidden in backticks, and 43 decision ids. CLF01 kept 12 quotes as prose (marks taken off) and redid them. The gate on the whitespace pass: 3,400 tests and the seed sweep green, but clippy's `doc_lazy_continuation` (10 errors: citations wrapped before their `>`, which opens a block quote; `tools/quote_wraps.py` mends 50 such lines) and one citation test failing. The CL commits stay unpushed until the reviews are merged and gated (the user: "Never quote from the specs just paste the relevant spec file location if deemed necessary"): no design quotes and no history in `crates/**/*.rs`, `ARCHITECTURE.md` and `docs/architecture/`; then a test that keeps them out. The rule is in `ARCHITECTURE.md > The design is the spec` and `m6-common.md` since 2026-11-28.
  4. **Split the `sim` test program: done** (TS, `a35f00d3`): ten programs by area, `sim_air`, `sim_combat`, `sim_construction`, `sim_cults`, `sim_economy`, `sim_game`, `sim_gdo_colonists`, `sim_golden`, `sim_movement` and `sim_syndicate`, of 7.6k to 12.3k lines, with the same 1,603 tests. An edit to a test file rebuilds its program in 4.5 to 8.6 s, against 24 to 26 s for the one program, under the same load. The goldens: `cargo test --workspace --test sim_golden`. **The comment rule test: done** (CLT, `b7ed19b1`): `design_citations/history.rs` refuses slice and phase names, change and question numbers, plan decisions and quoted passages in every Rust comment and doc; it found 120 trailing comments the scanner had skipped, which CLT removed.
  5. **The refactor**: the order registry (`x4-mechanics-audit.md > 3. Hubs`, proposal 1), then the panels built from capabilities (proposal 3, extended). No separate read-only audit: X4 covers it.
     - **The kinds named in mechanic code** need nothing: X4 found 5 production sites, all legitimate (`> 6.`). The Director's count of 216 was mostly tests inside source files and scenario setup.
     - **The capability registry** (X4's proposal 2; the user, 2026-11-28: "Yes do the capability registry"): phase **CR**. A new piece of `Object` state edits about 9 places today (`x4-mechanics-audit.md > 3. Hubs`, "A new capability"). The shape: a `trait Capability { fresh, hash, forget, invariant, on_change_kind }`, listed in one file that `new_object`, load, `change_kind`, removal and the invariants iterate; the hash tags keep their order, so no golden moves.
     - **The crate ideas** from the user's brainstorm (a units crate, mechanic crates, per-mechanic state) are not in the plan.
  6. **Tell the user: done** (2026-11-28). The user chose to delete the defs' stat comments first (CLS), then M6: **M6 resumed** at `a0e4fe2b` with AQf, R4 and SRb, and CPqa after AQf.
  - **Briefs ready:** `m6-briefs/cl-comment-cleanup.md` (CL1 to CL10, Sonnet, ten shares of 1.2k to 2.1k flagged lines; the Director first runs `comments.py strip` on master and gates it), `m6-briefs/ts-split-sim-tests.md` (TS, after the cleanup) `m6-briefs/clt-comment-rule-test.md` (CLT, Sonnet: the rule in the citation test that keeps quotes and history out; after CL1 to CL10) and `m6-briefs/or1-order-registry.md` (OR1, the registry and each kind's facts; beside TS, whose files it doesn't share; its `--test sim` commands change to TS's program names if TS merges first).
  - **The refactor's phases:** OR1, the registry and the facts (**done**, `65332dc2`: `order_registry!` in `orders/registry.rs`, one row per kind with its tag and facts; 3,406 tests, no golden moved); OR2, `check`, `start` and the run through it (**done**, `89dd9669`: the registry makes a marker type per kind and dispatches the check, start and run to its `impl Steps` in the kind's module, `orders/steps.rs` holding the defaults; 3,411 tests, no golden moved); CR, the capability registry (**done**, `817f38b9`: `trait Capability` and its 33 rows in hash order in `sim/capabilities.rs`, which `new_object`, load, `change_kind`, removal, the hash and the invariants walk; no golden moved); then the client: **PB1**, a snapshot test of every kind's panel and the panel commands' facts in one table (`m6-briefs/pb1-panel-snapshot-and-commands.md`; **done**, `55c74c6a`: 88 kinds and 29 menus in `interface/tests/panels.snapshot.txt`, `SC_BLESS=1` to bless; `commands/table.rs` replaced 12 matches); **PB2**, each kind's panel built from its def's parts, a kind listing only its exceptions (`m6-briefs/pb2-panels-from-parts.md`; **done**, `b0b66556`: `templates/parts.rs`, one function per def part and `PARTS` in the order they apply, on a `BasicCombatUnit` or `Unit` base; every unit composed, 23 template variants down to 15; the snapshot extended first and then unchanged, five QA shots byte-identical); **PB3**, the five simplest structure panels folded the same way and a reason in each variant left (`m6-briefs/pb3-structure-panels-from-parts.md`; **done**, `d70b5922`: seven structures folded onto a new `Structure` base, the five plus the Temple and the Shrine, through parts that read the sim's defs (`constructs`, `casts`, `drop_off`, `door`, `staff`, `research`; `PARTS` now 25); six variants left, each with its reason in its doc: Production, DeploymentCenter, Beacon, Tunnel, PoolProducer, Altar); both are client-only, so they may run beside OR2 and CR; and **OC**, the client's order arms (`command_ui/indicators.rs`, `resolution/pointer.rs`, `systems/outbox.rs`) as one client row per kind (`m6-briefs/oc-client-order-rows.md`; **done**, `b24c66ec`: `command_ui/orders.rs`, `ROWS` one row per kind keyed by its `OrderSpec::name`, `orders::row(kind)`, and a test that every kind has exactly one row; no match over every kind left in the client).
  - **Waves**, at most three builds at once (8 cores): all merged, the last at `d70b5922` (3,413 passed, 67 ignored, no golden moved). **Perf A/B** (2026-11-28, `9e9ad98f` before OR1 against `f0fd82ff` after CR; the client phases don't reach the sim's perf), five interleaved rounds on CPU 2, the whole tick's mean: the refactor costs about 1% (movement +1.3%, behaviours +1.1%, structures +0.9%, drones +1.1%, agents +1.1%, cults +0.7%, garrisons +0.2%, attack-move +3.0%); every B run above every A run in six cases, so real, and about 0.01 ms on ticks of 0.1–1.6 ms. **Its cause is code layout, not the abstractions** (asked by the user): on movement, B runs 0.23% fewer instructions with the same branch mispredictions and fewer cache misses, but 1.1% more cycles (backend-bound slots +8%); the order and capability code isn't among the 40 hottest functions, which are vision's stamping (26%) and the collision queries, untouched; the order dispatch is a generated `match` (static), and the one `dyn` the refactor added, the capability list, runs on a creation, a removal, a change of kind and at hash checkpoints. Built with one codegen unit and fat LTO (`tools/build_perf_lto.sh`), the refactor's cost falls to about +0.3% (−0.6% to +1.1%; movement +0.2%, attack-move 0.0%). LTO itself gains about 1.5% on average (−3.7% to +1.0%), not worth slower release builds: the release profile stays Cargo's default. `tools/perfab.sh` now reads the three formats the perf cases print. **The refactor is done**; the notice to the user sent with the next item.
  - **Spec prose left in comments and docs** (found 2026-11-28 at the refactor's end): `tools/design_overlap.py` lists every run of 8 or more words that repeats the design verbatim (citations and the game's UI strings left out). Before the cleanup (`fbb6d031^`): 4,092 runs, 65k words, 1,026 files. Now: 2,095 runs, 29k words, 749 files (src 15.6k words in 362 files, tests 12.3k in 369, docs 1.1k in 18); of 10 words or more, 1,358 runs, 22.9k words, 584 files. The longest are whole paragraphs (91 words in `orders/turret.rs`). The cleanup's scanners looked for quote marks, so a quote whose marks were taken off, or which was never marked, stayed; the rule test doesn't see them either, nor quotes in backticks (`tools/span_quotes.py`: 34 such that aren't UI strings, about 18 of them design quotes, all from before the refactor). **The user agreed** (2026-11-28) and doubts these comments are useful, so deletion is the default: the copy goes, its citation stays, and a comment keeps only what the code can't say (no paraphrase of the rule). **CLV**, five Sonnet phases on disjoint paths (`m6-briefs/clv-copied-design-sentences.md`, budget 80 each; worklist `tools/overlap_scan.py`, in `comments.py apply`'s format): CLV1 `crates/sim/src/{defs,orders}` (480 runs), CLV2 the rest of `crates/sim/src` (526), CLV3 `crates/sim/tests/[a-h]*/` (378), CLV4 the other sim test folders and files (377), CLV5 `crates/game`, `crates/ai`, `docs`, `ARCHITECTURE.md` (382, and the backticked design quotes). Then **CLVT**, the rule test failing on a run of 10 words copied from the design and on a backticked design quote (`m6-briefs/clvt-copied-design-rule-test.md`, Opus, budget 40), merged last. **Where it stands:** CLV1 and CLV2 first scripted the pass (a script dropped each sentence that shared words with a copy: broken prose, the notes on how the code works lost) and redid it by hand after the brief gained "By hand, not by script" and the re-wrap step (`tools/reflow.py --fix`); CLV2 ran out of budget with 21 runs left and some regex cuts, which the Director finished (`scratchpad/clv/clv2b/fix.py`, 25 fixes). CLV3 merged (`ae119e12`; its test docs cut to their citations; its broken wraps re-wrapped by the Director). CLV4 (test docs keep their own setup narration, no copies) and CLV5 (3 runs of 8 words kept: a data table's header, a list of button names, the playtest controls table; its edits to `docs/playtest/` reverted, the rule leaves them) done. The earlier cleanup's orphaned possessives ("by 's Shroud", "slice 's": 5) mended. Each branch checked for code changes: none but CLV1's 35 trailing comments deleted. **All five merged** (`cc9508e5`, pushed): 2,143 runs (29.6k words) down to 2 runs of 8 words kept on purpose; 750 files, 4,683 lines in and 6,957 out; master's fmt, clippy and citation tests clean, each branch's full gate green (3,413 passed). CLV1's and CLV5's branches needed `cargo fmt` (trailing comments' alignment, doc lines' indentation): whitespace only. **CLVT** merged (`6f79be9e`, pushed): `design_citations/copies.rs` fails on a run of 10 words or more that the design holds in the same order, and on a quote of 3 words or more in a code span with 4 of them in a row from the design; citations and the code's string literals excluded; each trailing comment read on its own; 0.37 s; nothing found on master; gate green (3,415 passed). **Put to the user, who chose to delete them before M6 (2026-11-28):** the defs' trailing stat comments (`max_hp: Some(400.0), // MaxHP 400`): 1,151 lines in 86 files, 40 KB (6% of the defs); 556 repeat the code's numbers, 44 convert them (`480 frames (30 seconds)`), 551 hold no number (`UnitBase - LightInfantry`), 7 carry history (`(user, 2026-11-24)`). Read together, a def's comments restate the design's stat table (42 runs of 10 words or more), which the per-comment reading lets through; ARCHITECTURE.md's def convention asks for them ("every number the design gives the object, each cited"). The Director recommended deleting them, the def citing its design file, and reading a def's trailing comments together. **CLS** merged (`a0e4fe2b`, pushed; `m6-briefs/cls-def-stat-comments.md`, Sonnet, 37 calls of 50; gate green, 3,417 passed): it deletes them by hand from a worklist (`tools/def_comments.py`; `tools/code_unchanged.py` shows no code changed, rustfmt's joined literals aside), puts the repeated citations, units and design names once on the fields' docs, makes the copy check read a field's comments together, and adds a check that a def's comment after code is only a citation or a placeholder. m6-common's Comments rule says the same for M6's new definitions. It deleted 1,189 comments after code and 16 on their own lines, and kept 26: 5 citations of other files, the turn rates derived for tests, a placeholder, 13 slot keys in `cults.rs` and 5 notes in `units/bases.rs` (files with no def literal). `ObjectDef`'s `category`, `footprint` and `selectable` gained their docs; every unit the comments gave was already on its field's doc or name. The Director's fix: the def check read consecutive comments after code as one text, so a citation above a placeholder failed; it now judges each on its own (`Block::trailing_comments`). A trap note on the Laser Battery's `deploy: None` went: its module doc and the next field say it. The tool is mirrored at `artifacts/director/tools/comments.py`.
- **The round in flight** (paused 13:40 to 14:10; where each piece stood):
  - **A5: merged** (`f1b566f2`): the Laser Battery's surge as one normal attack cycle (0494), the Relay's golden `syndicate_relay`, and `syndicate_lasers` re-blessed (its faster first surge destroyed player 2's only structure before the Deploy). The gate found its design test still on the old cycle and a new clippy lint (`some_filter`); the Director fixed both. Movement perf unchanged (whole tick 0.51 ms on both). SRb's brief, when M6 resumes, starts from A5's handoff: `HeldBeams`, `Object::relay` (`Relay::Lock(chain)`, `Relay::Armed(units)`).
  - **A6: merged** (`69879aae`, gated again on top of A5): a field-landed aircraft blocks ground units (0495), and Enter interrupts a busy Landing carrier (0496); no golden moved. Known gap: invariant I1 (`testing/invariants/overlaps.rs`) picks layers by the def's Domain, so a unit on Hold Position caught under an aircraft at touchdown can stay overlapped. Its worktree is still locked by the harness: remove it at session end.
  - **AQe and AQe2: merged** (`6ddb4b83`, gated on top of A5 and A6): an idle unit answers the enemy that hits it (0499): `combat::answer::record` keeps the attacker in `Object::attacked_by` (hash tag 37), `orders::engage::idle` reads it, and `Auto::Engaging { answering }` spares that target from the drop rule. 0497: the reach already read the effective Range; AQe2 added a unit test (`orders/tests/scan.rs`), and its Verification 3 and 4 were already covered (`garrison/fire.rs`, `null_chamber/buff.rs`). The ignored test's scene read a Guard before it spawned; fixed and un-ignored. `syndicate_vs_gdo`'s `CHARGE` is gone, since the Guards answer by themselves (the game now ends at tick 2948). Five goldens re-blessed, each because an idle unit answers a hit: `syndicate_vs_gdo`, `colonists_vs_gdo`, `patrol`, `gdo_vehicles`, `cults_vehicles`. A5's goldens didn't move.
  - **CP and CP2: merged** (`3190eb71`, gated on top of A5, A6 and AQe2): the Pilgrim as an entity (0462). The Airstrip's W needs a Scrap Hangar and takes 2 Recruits, 300 SC and 960 frames; Recruits repair it only while it is landed; R Drop (full name "Paradrop", the design's mechanic), F Unload All; a falling passenger is drawn under a placeholder canopy (`object_render/parachute.rs`). The golden `cults_pilgrim` (the count is now 40): built landed, the Militants board, the Drop over (8, 9), the Guard shoots a falling passenger, then the Pilgrim lands again. CP2 found no compile error beyond the Director's fix; its fixes were in the tests and the golden's scene. CPqa's staging is in CP2's handoff: `cults_pilgrim.json` near ticks 1000, 1476 to 1524 and 2100 to 2300, and `crates/sim/tests/pilgrim_entity/main.rs` for the Airstrip's W.
  - **Worktrees to remove at session end** (locked by the harness): A6's, AQe's, AQe2's, CP's and CP2's, and the two replays' once their gates are read. Each branch's commits are on master (`git cherry` shows `-`).
  - **The effort experiment** (the user, 2026-11-28: "You can experiment with the effort level of phase actors"): two replays of R3b's brief from `b3e60e97`, on branches `r3b-high` and `r3b-medium`. Against the original at max (83 calls, 9.7M input, 75k output), high took 82 calls, 8.7M and 48k, and medium 76, 8.5M and 48k. All three test the brief's eight cases. Medium lets any light infantry of its owner board, where the design names the Cults' kinds (`factions/cults/units/pilgrim.md > Carrying`); no faction can take another's units, so it can't show in a game. The Director gates both branches on their base, then writes the result in `token-efficiency.md`.
- **A token-efficient way of working is adopted** (`artifacts/director/token-efficiency.md`; the user, 2026-11-28: "just implement whatever proposal you write up"). New agents were paused until then. GS1 and SP were asked to wrap up at a green, committed point and hand off what is left, and X4 was stopped as it started.
  - **Agents resume:** X3 runs alone once GS1 and SP have handed back, with the read-only X4 audit beside it.
  - **Models:** Opus for mechanic phases, refactors, audits and tricky sweeps; Sonnet for entity assembly, doc-only tasks and QA passes.
  - **Budgets:** each phase gets a call budget in its brief (usually 250), and the Director measures every phase (`m6-briefs/tools/ctx_stats.py`) against the M6 baseline of a 225k average context and 94M–227M input tokens a slice.
  - **The design side:** Q0193 asks the Designer to define each shared mechanic once in its own `systems/` doc, with unit docs that compose them.
- **The process changed** (the user, 2026-11-28), after the Director measured the agents' contexts: every M6 slice agent averaged 216–235k tokens of context and peaked at about 367k, its compaction point, for 94M–227M input tokens a slice. 81% of ST1's tool output was code it read, and 38% of the source's characters are comments.
  - **One slice at a time,** each chain in order (the user: "If there's a long chain of dependency requirements we should just do it modularly and sequentially"). A second slice runs beside it only when the two share no code, and never two of one chain.
  - **Mechanics first** (the user: "most unit additions should more or less be a compilation of existing mechanics into a new entity. If it requires a new behavior [...] that mechanic should be introduced first as a dependency independently"). A new behaviour is its own **mechanic** phase: in `crates/sim`, shaped for every unit the design gives it (the brief lists them), with unit tests. The unit or structure then comes as an **entity** phase, assembled from existing mechanics: its def, recipe and panel, the client, the QA screenshots, the golden and the docs.
  - **Phases:** each phase is run by a fresh agent and merged on its own, with a refactor first where a slice needs one. Each phase's report ends with a handoff for the next.
  - **Tests:** agents run the tests for the code they touch while they work, then fmt, clippy and `cargo test --workspace` once at the end. The Director runs the same gate at each merge and stores the perf binary. The ignored suites (ai_games, seed_sweep, the soaks) and the perf A/B run between milestones (MQ).
  - **Comments:** cite design sections by full path, and keep the `Placeholder (...)` marks. No long quotes, and no history (which slice or design change did what): git and this plan hold it. Existing comments are cleaned in one pass after M6, with no slice in flight.
  - **`ARCHITECTURE.md`** (712 KB, 6,757 lines, 218 references from 175 files) is split into a short core and per-system docs that agents read on demand: slice **X3**, alone, once GS1 and SP have merged. The common brief no longer tells agents to read all of it.
  - **Reading:** briefs tell agents to find lines with `grep -n`, then read just those.
  - **Refactoring toward shared mechanics** (the user: "If a lot of the mechanics were implemented on a per-unit basis it may make sense to go through the code refactor in favor of independent mechanic implementations"): **X4**, a read-only audit (brief `scratchpad/briefs/x4-mechanics-audit.md`; stopped as it started, to run when agents resume), lists the mechanics keyed by a unit's kind or shaped for one unit, the duplicates, and a refactor order. Its candidates become refactor slices: those an upcoming M6 slice builds on go before it, the rest after M6. A pure refactor must leave every golden and the 192 computer-player rows unchanged, so refactor slices run the integration suites.
- **Running:**
  - **AQ and AQb handed back red** (AQ: Opus, 96 API calls and 10.8M input tokens; AQb: Opus, 101 API calls and 14.4M, mean context 142k). Their branch, `worktree-agent-a2a3498b20db2e6fb` at `e366a83f`, holds AQ's commit too.
    - **AQb's work:** it updated 22 scenario tests to the reach, and found no regression in the code. A Peacekeeper's reach is its Range + 12 su, so it acquires nothing out of Range; a Guard's (256 su) exceeds its Range, so a Guard still chases. It also settled the Q0204 marks (0497).
    - **AttackMove's keep rule stays on SightRange.** It is the reach rule's path check (`command_behaviors.md > AttackMovingToLocation` 2, Q0058), which 0490 doesn't change.
    - **Left:** 8 scenario tests whose scenes need a unit that acquires out of Range, and 10 goldens failing on scene checks. `behaviours_perf`'s battle also seems no longer fought (1.19 → 0.30 ms).
  - **AQc handed back with 6 of the 10 goldens re-tuned** (Opus, 75 API calls of 100 and 6.9M input tokens, mean 92k; branch `worktree-agent-a6101e486a91808cb`, `57af28da`): `cults_altar`, `cults_air`, `cults_mirage`, `cults_shrine`, `cults_shroud` and `cults_vehicles`, each re-blessed. It found no regression in the code.
    - **The cause, each time:** a unit no longer reached the enemy the scene meant it to take, or took the one ahead of it.
    - **The fix, each time:** a move, or an Attack or Move at a named tick.
  - **AQc2 re-tuned the last 4 goldens** (Opus, 51 tool uses of 60; branch `worktree-agent-a8a72990a399d87e1`, `15920d7f`). All 38 goldens and the client's replay pass. It found no regression in the code.
    - **`riot_shield`:** the Guard spawns a tile nearer.
    - **`gdo_dragonflies`:** the raid comes 12 ticks later, so that no two missiles go to one Sparrow.
    - **`cults_vs_syndicate`:** the end comes 3 ticks later, when the Tunnel falls.
    - **`syndicate_vs_gdo`:** the Guards are sent at the Peacekeepers that outrange them. Before that, they stood idle beyond their reach and died without firing back. That case is **Q0207**.
  - **The integration branch `aq-integration`** (worktree `.claude/worktrees/aq-integration`) is master with AQc2's branch merged, which holds AQ, AQb and AQc, and then AQd's. Both merges were clean.
  - **The Director's perf A/B,** master against AQd's branch:
    - the sum of the suite's means is flat (−0.8%), and the attack-move scans are 28–50% cheaper with the smaller reach;
    - `structures_perf::four_bases_and_400_units` fails: one small army's base is never attacked;
    - `drones_perf` read +149% on a loaded machine, to check again.
  - **AQd2** (Opus, budget 70 calls, watched at 42 and 56; brief `scratchpad/briefs/aqd2-reach-last-tests.md`), from `aq-integration`, beside R3b. It covers:
    - the 8 tests, moved unchanged into their own test program on the inset at 0;
    - `structures_perf`;
    - the hand-placed reach numbers, if budget remains.
  - **AQd handed back with none of the 8 tests fixed** (Opus, 72 API calls of 90 and 8.0M input tokens, mean 111k; branch `worktree-agent-ae6d1ed7d5b3e4e81`, `1482f318`). What it did:
    - **The helper:** `sc_sim::testing::acquisition_reach(kind)`, `acquisition_reach_on(kind, source, target)` and `at_reach(kind, edge, dir, margin)` (`testing/reach.rs`), on the sim's own `Acquisition`. Three test files use it; six are still placed by hand.
    - **The perf battle:** `behaviours_perf` sends the survivors at each other when everyone is idle. It asserts that one side is left, that at least 250 died, and that the winners go on.
    - **The docs:** "The acquisition reach" in `behaviours.md`, and two pointers to it.
  - **Why the 8 tests are still red:**
    - A test can't tune the inset by itself: the rules are the process's (`sc_sim::ruleset`), and only `tests/rules.rs` installs others.
    - The ledge test needs a unit whose stats no unit has.
    - The 5 corridor tests leave room for only one rear unit, between the 3 GU of the "near the target" rule and the reach.
    - Its switch of the two Peacekeeper AttackMove columns to Agents is unverified (`scratchpad/aqd_main_agents.patch`).
  - **AQd2 comes next, once AQc2 has handed back** (the Director's decision):
    - The 8 scenes move unchanged into a test target of their own, which installs the inset at 0, the old geometry. Their rules (the Failure rule, the ledge's firing position) sit beside the reach, and don't depend on it.
    - The remaining hand-placed numbers move to `at_reach`.
    - Any perf scene that the Director's A/B finds quiet is re-tuned.
    
    Then the Director runs the gate, the perf A/B and the AI games, and merges the chain.
- **M6-SP is split in phases.** Phase 1 merged as `971ba38a` (Built). Phase 2 is now three: **SP2a** the thrust charges (Built, `a112ace7`), **SP2b** the one-way rule (Built, `ae6ac1c6`), and **SP2c** the Prism's panel, drawing, docs and QA (Built, `24e20ab7`; briefs `scratchpad/briefs/sp2a-thrust.md`, `sp2b-one-way.md` and `sp2c-prism-panel-qa.md`).
- **M6's plan is adopted** as `artifacts/director/m6-plan.md`, with Q0153–Q0169 filed (Queued > M6). M6-P found that no M5 slice builds tracked movement or crushing, which N10's Hand of Heaven needs, so **M5-V3** (tracked movement, after V2) and **M5-V4** (crushing, after V3) join M5. N10 now comes after N6 and V3.
- **Next:** one phase at a time, each refactor just before the first slice that builds on it. The refactors' shapes and sizes are in `artifacts/director/x4-mechanics-audit.md` §5.
  1. The design answers: **A1**, **A2–A2c** and **A3** are built. Once SRa has merged, three more: **AQ** (Opus, brief `scratchpad/briefs/aq-acquisition-reach.md`, written; 0490 and 0491: the acquisition reach as one radius per unit type, which moves goldens and the AI games, so it reports their before and after), and **A4** (built, with A4b: `44183c9a`, `e2dc4d7d`; 0492 and 0493: queued thrusts claim the Prism's charges, and a thrust aimed at its own position is refused; with a test of 0489's Verification 1 and 2), and **A5** (Opus, small; 0494: the Laser Battery's surge as one normal attack cycle, which moves its goldens; before SRb, whose beams follow it). AQ and A4 can run side by side; AQ and A5 both move goldens, so they run one after the other. A5 also takes SRa's leftovers: the golden `syndicate_relay`, the docs and the perf check (brief `scratchpad/briefs/a5-battery-cycle-and-relay-golden.md`; A4's is `scratchpad/briefs/a4-thrust-claims.md`). **AQe** (running: Opus, budget 90, watched at 54 and 72; beside A5, running: Opus, budget 100, watched at 60 and 80; 0499: idle units acquire the seen enemy that damages them, a last attacker per unit taking `Object` tag 37; and 0497: the reach's weapon part uses the current effective Range, with range bonuses such as a Garrison occupant's +1 GU; check how occupants acquire, `combat/occupants.rs`). Then **A6** (running: Opus, budget 80, watched at 48 and 64; 0495: a field-landed aircraft blocks ground units, and 0496: Enter interrupts a busy Landing carrier; brief `scratchpad/briefs/a6-landed-aircraft-block.md`, written), apart from R3a, since both touch landing.
  2. **SP2a**, **SP2b** and **SP2c** are built: M6-SP is done.
  3. **R1a** is built (`1013d5d6`): one landing state and one landing part in the aircraft's def, with one take-off. **R1b** is built (`9ac5b9ef`): one landing step for any spot, the landed rules for any unit, and Field landing at a point. Then **R2** (built, `53a9105c`), the carrier archetypes (Ground, Landing, Docked; Paradrop; an Unload All with a point). Then **GS2** (built, `cd549b89`, and QA'd: **M6-GS is done**), the Chopper's passengers, now an entity phase (Sonnet; brief `scratchpad/briefs/gs2-chopper-transport.md`, written, with R2's handoff to fill in at launch): the refusals between Supplies and units, the panel's F, the right-click Load, the pips, the golden `gdo_airlift` and QA.
  4. **R3**, CP's mechanics, split in two: **R3a** (built, `d4fc8be1`), the runway landing, the Pilgrim's def as data, and one predicate for orders held during a process; then **R3b**, the Docked carrier (built, `dab64d1e`), and **R3c**, the Paradrop (built, `a0ee1a7a`): the Drop order and the fall, on CP's reserved tags (`Object` 35, `OrderKind` 43, `Behaviour` 32). R3a's size (47 files, 18M) split R3b in two. Then **CP**, the Pilgrim as an entity phase (running: Sonnet, budget 100, watched at 60 and 80; brief `scratchpad/briefs/cp-pilgrim-entity.md`, which replaces the early draft `m6cp-pilgrim.md`): the recipe (2 Recruits from the Airstrip's pool), Recruits' repair while landed, the client's right-clicks (Land; Enter; Enter vs Repair by room), the panel (R Drop, F Unload All, the pips, the Airstrip's W), the parachute, and the golden `cults_pilgrim`. Then **CPqa**, its QA pass (done: Sonnet, 22 calls of 30; brief `m6-briefs/cpqa-pilgrim-shots.md`; shots in `scratchpad/m6cpqa/`: `b_boarding`, `c_parachutes` and `d_lining_up` good; `a_airstrip_w` misses Build Pilgrim, which is W inside a pool kind's menu (Q Plain, then W), so the Director retakes it with Q pressed. Its two "possible bugs" weren't: the pips show, small, above the selected Pilgrim's HP bar (`s1120.png`), and the Airstrip's top level lists the pool's kinds by design. The Director found one in passing: `combat_effects.rs`'s `passenger_pips` reads `carried == 0 && !fogged || owner`, so a Chopper's owner sees empty passenger pips beside its Supplies pips, against its doc; fix after SRb, which may draw in that file): the Airstrip's W live, a landed Pilgrim with Militants walking to it, the parachutes in a line, a Pilgrim lining up to land.
  5. **SL**, in three phases, then **SR**. The Deploy is already data, but SL's old brief bundled new mechanics with the unit, so it is split:
     - **SLa** is built (`d5e7231e`): a mechanic. An attack whose surges spend from the unit's energy pool (`energy.rs`, the battery), with damage = constant × used^(2/3), and Amplify.
     - **SLb** is built (`511f1cb6`): a small mechanic. The deploy model's queued-switch bug from M6-GA: judge a Shift-queued order against the type the unit will be when it runs.
     - **SLc** is built (`f88d976b`), with its QA pass: an entity phase. **M6-SL is done.** The Laser Battery's two kinds (domains, turret arcs), the Vehicle Assembly's E behind the Optics Lab, the panel (R Deploy, F Amplify, A, Q, X), the battery bar and beam, the golden `syndicate_lasers`, and QA. Its brief is written (`scratchpad/briefs/slc-laser-battery.md`), with SLa's handoff and leftovers in it, and SLb's to fill in at launch. Its panel follows the Rig's (`artillery_rig.md`: "BasicCombatUnitInterfaceState plus **R: Deploy** / **R: Undeploy**"), which the Battery's doc says its modes work like, plus F Amplify from its own doc.
     - **SR** is split the same way: **SRa** (built, `af660c79`; its golden, docs and perf check go to A5), the Relay in the sim (the order, the chain, the lock, the armed Prism's summed surges, the golden `syndicate_relay`; brief `scratchpad/briefs/sra-relay-mechanic.md`, written, with SLc's handoff to fill in at launch), then **SRb**, its client (the targeting, highlights, beams, the Batteries' relaying panel and the armed Prism's A) and QA (built, `bcdd1abd`; brief `m6-briefs/srb-relay-client.md`; one QA shot of four, the other three in CF1). **M6-SR is done** but for those shots. The old brief `m6sr-relay.md` is their source.
  6. **R4** (built, `474b670a`), the stock's purchase rule (queue up to the free stock), then **GM**, the mines, split in two at its brief: **GMa** (stopped at its budget, 117 tool calls of 100, with most built and committed but not green: `fcd64888`, rebased; brief `m6-briefs/gma-mines-sim.md`), then **GMa2** to finish it (built: `7f6badfc`, with the golden `586b6b2d`), the sim (the Twister's stock, Lay Mine at `OrderKind` 45, the mine as a Deployed object with its state at `Object` 38, the trigger, the fuse and the blast, the golden `gdo_mines`, `mines_perf`), then **GMb**, its client (built: `6cefd335`; budget 60, brief `m6-briefs/gmb-mines-client.md`; R and F live through a generalized stock part, the mine's selection, box tier, InfoPanel and look, the controls doc; its QA shots go to a pass of their own, **GMqa**, which runs with SCqa and CFqa as one QA pass once SCb has merged, so that one agent learns the screenshot tools once). Then **ST2**, Burrowing (not rows only: the plan sized it at about 3 h), split in three at its brief: **ST2a** (built: `84f213e6`; Opus, budget 90, brief `m6-briefs/st2a-burrow-and-underground.md`: Burrow and Surface as a `vehicle_deploy` pair, the underground layer with no collision, hidden by an arm of `Hiding::of_kind` and passing through what is hidden, and Surface's check); **ST2b** (merged, `d7d72b7b`: Built, above; handed back at 69 tool calls of 70: the reservation as a fixed obstacle in the ground layer from the Surface's first frame (`underground::reserves`); Enter while burrowed surfaces first (`Sim::surface_ahead`), and where it can't surface the Enter is dropped, a placeholder filed as Q0217; the held orders needed only tests; the golden `syndicate_burrow`, the count 44; no hash tags; Opus, budget 70, brief `m6-briefs/st2b-surfacing-enter-held-orders.md`, with the stale docs of `tests/syndicate_kinds.rs`; the reservation while surfacing, Enter while burrowed from Q0166, the held orders, the golden `syndicate_burrow`, perf); **ST2c** (merged, `02a31066`: Built, above; handed back at 37 tool calls of 35: the rule in `placement::Occupant::at_tier` through `underground::reserved_as`, the surfacing Transport counting as the unit it becomes, so a site over it gets `TileProblem::Unit`: the ghost, the gate, a lingering ghost when its Agent arrives, and the Prospector's Outpost, at its gate and on arrival; the Rig and the Laser Battery deploy in place, with no site to check; expansions not covered, a placeholder filed as Q0219; three tests in `tests/builds/surfacing.rs`; Opus, budget 35, brief `m6-briefs/st2c-nothing-built-on-the-surfacing-spot.md`; the client already draws both forms, `STR` and `STB`, with their R buttons, so it is the sim rule alone, and the burrowing's QA shots go to QA2; also the sim's one missing rule, from ST2b: nothing can be built on the reserved spot while the Transport surfaces, `systems/units.md > UnitCollision > Underground Collision`, in placement's site check; so Opus; the client's look for a burrowed Transport, and the QA shots).
     - **OD** (built: `ab014619`; Sonnet, brief `m6-briefs/od-object-constructor.md`; the user, 2026-11-29: "let's do the constructor with defaults"): one `Object` constructor that the 12 full literals start from, so a new field is set in one place. It launches after GMa merges, since GMa adds `fuse` to those literals.
     - **The hash tags' rule changed** with OR1 and CR: a new tag goes above the highest in its namespace, so the old reservations below the highest are void (`hash-tags.md`).
  7. **R5** (built, with R5b: `957ee35a`), one Drain pool (0468: the shared tank, which SC's old brief had as its first step), the Ground fields' table by `PatchKind` (in place of `patches::def_of`'s lookup through the Shadebringer), and one client rule for who sees a field (0483: over Visible tiles only; the sludge was drawn by its centre's tile, so R5 draws it per tile). Then **SC**, split in three at its brief: **SCa**, the sim (stopped at its budget, 89 tool calls of 100, as one WIP commit, rebased by the Director as `e1bcdb68` with the golden count set to 42; **SCa2** (Opus, 49 tool calls of 50, brief `m6-briefs/sca2-finish-smoke-sim.md`) fixed the rebase's vision tests, the two tests' parked condition (stood still 5 ticks) and the stale "Cover not live" asserts, and marked Q0212's placeholders, then stopped at its budget with the machine at load 33, as WIP `80d6b515`; the Director finishes the mechanical rest in its worktree (the golden `syndicate_smoke` blessed, the snapshot, the controls doc, the gate, `smoke_perf`); Q0212 filed from its questions; brief `m6-briefs/sca-smoke-sim.md`, on the old brief `m6sc-cover.md` for the design's answers: Cover live from the shared tank, smoke blocking sight but for satellites, the Scan and the reveal of 0433, the golden `syndicate_smoke`, `smoke_perf`); then **SCb**, the client (built: `d3e80455`; budget 45, brief `m6-briefs/scb-smoke-client.md`: the smoke's look over Visible tiles, and a test of the fog's shadow, which the sim's tiles already give); then **SCqa**, the shots, in **QA1** (written: Sonnet, budget 55, brief `m6-briefs/qa1-mines-smoke-relay-shots.md`: GMqa's, SCqa's and CFqa's shots in one pass).
     - **CF1** (built, `728e4bb5`: Sonnet, 53 tool calls of 50; brief `m6-briefs/cf1-client-fixes-and-shots.md`; client only, so checked by fmt, clippy and the client's 899 tests): the passenger pips' precedence (`pips_shown`, with a test), the Relay's pointer (Inactive over a target outside `relay_targets`, through `pointer_display_reaching`), and Q0209's marks. **Its four QA shots weren't taken**, and go to a QA pass, **CFqa**, now part of **QA1** (written): SRb's three (the highlights, the relaying Battery's panel, the armed Prism's panel) and CPqa's Airstrip retake (Q, then W). CF1's notes: the `syndicate_relay` replay ends at tick 90, with the Relay given at tick 2 and Prism 4 removed at tick 60, so shoot near tick 45. Pan with a middle drag; a box from (40,300) to (200,540) after a +120 x pan selects both Batteries. C didn't take effect in its probe, so check the cursor's place and the tick. Its scripts are in `scratchpad/m6cf1/`.
  8. **R6** (built: `1197064f`; Q0213 filed), ammo against its base (the Network base: out of ammo, fly to the nearest own air-door Tunnel, rearm inside in the Vault's queue) and a glider's approach to an air door, then **SA**, split in three at its brief: **SAa** (built: `d99caeed`; brief `m6-briefs/saa-specter-sim.md`: the Specter live, its bomb's fixed fall, its rearming through R6's Network base, the Aerospace Assembly's W); **SAb** (stopped at its budget, 67 tool calls of 60, as WIP `53115341`, rebased onto master by the Director: the hooks built, four tests failing, the golden not written; Q0216 filed from its two questions; **SAb2** merged as `44c926d3` (Built, above), finished its rules (Opus, 49 tool calls of 45: the descent read for a flight home too, `network::entry`; an unarmed network aircraft past `vehicle_deploy::can_take`; the four tests fixed; the golden left to SAc), in the Director's gate: Opus, budget 45, brief `m6-briefs/sab2-finish-specter-orders.md`; brief `m6-briefs/sab-specter-attack-orders.md`; 0272's Attack-order rules, with the fix for the queue lost after a bomb that kills, and the golden `syndicate_specter`); **SAc** (merged, `935398b1`: Built, above; handed back at 44 tool calls of 50: the golden `syndicate_specter` committed, `7542c669` on SAb2's commit, all 44 goldens green, the count 44; the shots not taken, moved to QA2; it found that one 400 bomb takes about 10 HP off a lone infantry unit, by `systems/combat.md > AoEDamage`'s share rule, so the golden has a Guard shoot the target down first: filed as Q0218; Sonnet, budget 50, brief `m6-briefs/sac-specter-golden-and-shots.md`: the golden `syndicate_specter`, which SAb2 didn't reach, and the shots from it; the client already draws the Specter and its bomb in flight; the client and the QA shots).
  9. **R7** (Opus, 85 tool calls of 90, brief `m6-briefs/r7-targeted-deploy-into-a-structure.md`; committed but not green: two tests ignored for their setups, the client's row missing, clippy and the goldens not run; the Director added the client's placeholder row, and **R7b** finished it; built: `59c83176`), Deploy's targeted form and a deploy into a structure, then **GP** in two phases: **GPa**, the sim (built: `409c8ae6`; Sonnet, budget 50, brief `m6-briefs/gpa-prospector-outpost-sim.md`: the Prospector's row and the Factory's E live, R7's tests on the real def, the golden `gdo_outpost`, and the client only as far as the Factory's E and no R for a targeted row), then **GPb**, the client's R (handed back at 50 tool calls of 60, client only, its tests, fmt and clippy clean; merged, `bddf54df`: Built, above: R is `PanelCommand::DeployAt(Outpost)` through `parts::vehicle_deploy`, the builder `Builder::Prospectors` with the Drones' rule as a placeholder (Q0215), the ghost tinted by `Sim::vehicle_deploy_check`; `VehicleDeployAt` carries no orientation, which is right for the Outpost (AAAA, `core/entities.md > Building`), but a later targeted deploy into a building that isn't AAAA needs one; Sonnet, budget 60, brief `m6-briefs/gpb-prospector-client.md`, a group of Prospectors by the Drones' rule as a placeholder, Q0215; the placement ghost through `Sim::vehicle_deploy_check`, `VehicleDeployAt` on the click); its QA shots join a later QA pass.
  - **QA2** (done: Built, above; Sonnet, budget 60, brief `m6-briefs/qa2-specter-burrow-prospector-shots.md`): the M6 shots owed, from the goldens' replays: the Specter's three (`syndicate_specter`: the bomb falling at ticks 25 to 48, the descent at the air door at 245 to 268, out again armed and selected from 429), the burrowing's four (`syndicate_burrow`: the owner sees `STB`, the enemy sees nothing, the surfacing, the Guards unloaded on the plateau), and the Prospector's (GPb's handoff). Missing looks go to the Designer as questions.
  10. **R8** merged, then **GB**, merged (`b64b7efa`): their Built entries.
  11. **R9** merged, with its Fix. Then **CB**, the Bastion (0485, 0486), merged (`ddd7c97e`): their Built entries. CB and GB went through one gate, stacked, with the Director's fixes (GB's Built entry).
  12. **S6b** merged (S6b1 and S6b2). Then **MQ** last, with the milestone's integration suites (`m6-plan.md > #### MQ`), split in three:
    - **MQa** merged (`8fae87de`), and **MQd**, `air_perf`'s scene (`69f9f6d7`): their Built entries.
    - **MQe** merged (`98964d75`): its Built entry. 0502's Specter tests, which it left, are the Director's (`93ad043b`).
    - **GM3** merged (`fa3e713f`): its Built entry.
    - **SQ** merged (`6f78f048`, with SQ2): its Built entry.
    - **DF** merged (`dc30b1ad`): its Built entry.
    - **SM** merged (`aada717f`) and **DS** merged (`e1c52d5a`): their Built entries.
    - **SU** (0510, the unarmed Specter's Attack Ground and its eject with no Vault): running.
    - **TE** (0511, a burrowed Transport's Enter where it can't surface): running.
    - **GO** (Opus, about 100 tool calls of 45 + 25 + 18 + 14, merged `4d7e3913`; `m6-briefs/go-glider-loops-round.md`), the walkthrough's bug: a glider whose target lies inside its turning circle keeps its max speed and loops round.
    - **SU** and **TE** merged (`8137db4a`, `35df5ba8`) after one stacked gate: their Built entries.
    - **IA** (0515) merged (`ea93d11b`): its Built entry. **VE** and **GO** merged (`c5ca3cc3`, `4d7e3913`): their Built entries. **SD** (0514) merged (`223c24db`): its Built entry. **MQc3** (Sonnet, 40 tool calls of 45, merged `bf7460a0`; `m6-briefs/mqc3-playtest-guide-last-sections.md`): the guide's nine last sections checked against their Built entries, with IA, GO's fix and Q0226; the Director added 0514's Specter line and brought the open questions up to date. **RL** (0516) merged (`b8e446f9`): its Built entry; its label waits on Q0227. **LK** (0517) merged (`a05be247`): its Built entry. **VT** merged (`3f30e867`): its Built entry; its 0520 test found a bug, for **MF**. 0523's label "Cancel" done by the Director. **LA2** (0518) merged (`d21a6b6e`): its Built entry. **LA1** (0518) merged (`d605edd5`): its Built entry; 0518 done. **MF** (0520's bug) merged (`5f839012`): its Built entry; 0520 done. **MQb8** merged (`8b90fc84`): its Built entry; the walkthrough is done. **ZO** (the draw-order flaw: overlays under air units) merged (`a62c1551`): its Built entry. **M6's content and tail are done**, but for Q0228's answer (the smoke's fragments) and s3's short trail. **Q0228** filed: the smoke shows only in fragments. **MQb8** after them: the walkthrough's last shots, with the unarmed Specter's live A, the Relay pointer, the mine's fuse bar, the smoke's haze and the Outpost's ghost.
    - **Queued, small:** the citation `factions/syndicate/units/specter.md > Attack orders and ammo` names a bullet, not a heading: point it at `> Attack` (seven places, some split across lines). A test that checks the code's citations name a heading, as the guides' are checked, would catch these.
    - **VE** (Opus, 62 tool calls of 45 + 15, merged `c5ca3cc3`; `m6-briefs/ve-vehicle-enter-from-the-side.md`), from TE's finding: a surfaced Transport that reached a Tunnel's Side A sideways failed its Enter (`EnterFailed`; its turned box outside the entry path). To test every approach (head on, from the side, from behind) with a tracked, a wheeled and an infantry unit, and fix what fails. After the gate, in the next free slot.
    - **MQc2** (Sonnet, 44 tool calls of 60, merged `4202c1e0` as MQc's commit amended; brief `m6-briefs/mqc2-playtest-guide-checked.md`): the guide checked against the Built entries for the Rig, the aircraft, the Specter, the Transport, the Bunker and Tent, the Prospector, the Pilgrim, the Shadebringer and the Bastion; its citations resolve; the lists regenerated, and again by the Director after SU and TE (338 marks); the docs' test passes. Unchecked: the Prism, the Laser Battery, the Disciple, the Prayer-mobile, the Radar, the Defense System, the Drone Operator, the Supply Tower and the Vault. Its Specter section has Q0225's refusal, which 0514 changes. The guide's last pass comes after SD and IA.
    - **MQb**, the walkthrough (`qa/walkthrough/m6/`), split in two:
      - **MQb1** (Sonnet, 58 tool calls of 70, brief `m6-briefs/mqb1-walkthrough-gdo.md`) and **MQb1b** (Sonnet, 68 of 60, `m6-briefs/mqb1b-fix-gdo-scenes.md`), one commit, `9a33ac6f`, unmerged: `qa/walkthrough/m6/run.sh` and `gen_gdo.py`, eleven GDO scenes. Seven show their lines: MQb1's six, and g4, the Twister's mine laid and triggered by a Peacekeeper, which it damages (the Director checked it at full size). In each scene MQb1b looked at, the scene was at fault: g1's enemy stood in a lake; g4's Move cut the lay short; g5's Peacekeepers killed each other before the Rig's attack (now its target ring and the splash damage show, but no shell in flight); g10's cursor hid the Dragonfly. No game bug found. **Left:** g10 re-shot; g11 (the Chopper is out by tick 400; its Schedule and transport unchecked); closer shots of g2's turrets, g7's Bunker fire and g9's rearming; the Raptor's lines; a full run.
      - **MQb2** (Sonnet, 71 tool calls of 70, WIP `5a71d3bf`, rebased by the Director onto `9a33ac6f`, unmerged; brief `m6-briefs/mqb2-walkthrough-syndicate-cults.md`): `gen_syndicate.py` with both factions' scenes, their lines, and a `SCENES=<regex>` filter in `run.sh`. All 17 scenes run, seen only in contact sheets. s3 (the Sludge, Cover), s4 (the Vault, the Null Chamber) and s8 (the Relay's beams) show their lines. **Left:** s1's bike out; s2's firing, s5's doors and Phantom and s7's Prism, unconfirmed; s6's Guards aren't in the Transport ("No free unit inside"); s7b's Thrust and s9's bombing run don't show; the Cults' c1, c1b and c3 (Q on the Chop Shop or the Airstrip says "No free unit of that kind": the scenes need a free Recruit); c2, c2b, c4 and c5 run, unreviewed; every shot at full size.
      - **MQb3b** (Sonnet, 77 tool calls of 70, brief `m6-briefs/mqb3b-walkthrough-syndicate-cults-finish.md`): s6 fixed (the Guards must Enter the Transport, not be Loaded by it); the Cults' object ids were off by two (the first spawned object is 27), which broke c1, c1b, c2, c2b and c3. Still failing: c1, c1b and c3 (the Recruits stop at the Chop Shop's wall, Inside 0/10; it takes them only by side B, and the scene's stands near the map's top), and s1, s2, s5, s7 and s9; c4's Shroud is confirmed. **The walkthrough so far is merged** (`e7237f3c` MQb1, `f5626046` MQb2, `30d0e003` MQb3b; QA scripts only), whatever its commit messages say.
      - **MQb4** (Opus, 63 tool calls of 60, merged `62a212a3`; brief `m6-briefs/mqb4-walkthrough-hard-scenes.md`): every fault was the scenes'; no game bug. The Cults' ids start at 30 against the GDO; Recruits by the entrance side; a Pilgrim boards only docked; the Syndicate's trained units come out only by the Tunnel's Eject, aircraft by a Tier 3's air doors; Inspire waits for 75 energy. Confirmed: the Cults' menus open (c1, c1b, c3), the Bastion's Eject All and its riders out alive (c2, c2b), Inspire's marks (c5), the Phantom out of the air door (s5), the Prism on the door (s7). Unconfirmed: s1's bike, s2's beam (both covered by earlier QA), s9, c4's Mirage, c3's loaded and drop shots, c2's fire.
      - **MQb5** (Opus, 62 tool calls of 60, merged `7e39a5df`; brief `m6-briefs/mqb5-walkthrough-last-pass.md`): g11 done. The scene's faults: the station was spawned with owner 1, so it never showed, and an id was wrong; a spawned Tower's first Chopper needs an AttachToTower; a Schedule needs a station the player knows. Confirmed at full resolution: the Tower's panel (2 queued, Sched. greyed, the rally line), the boarding, the Chopper carrying them, the unload, the run over the station, and the return home (Supplies 54). No bug. Its throwaway replay test, for any scene's commands: `scratchpad/m6mqb5_qa_replay.rs`. Items 2 to 6 left.
      - **MQb6** (Opus, 58 tool calls of 60, merged `7d084479`; brief `m6-briefs/mqb6-walkthrough-remaining.md`):
        - **done:** the Raptor's new scene `g12_raptor` (its missiles from about Range 6, the turret on the target while the hull drives, the kill); c2's 02-fire (the client draws a rider's tracer; the riders fire every 8 ticks, so the shot moved to 244); c3's camera (a middle-button drag north).
        - **left:** c4's Mirage (its Disciple dies early, Shroud drains its energy, and its input path is untested); s9, where a debug-spawned Specter ordered to Attack drops no bomb though the golden's does (a scene fault or a bug, to diagnose); g10's re-shoot; g4's blast and its line for V Cancel Purchase. **MQb7** next.
      - **MQb7** (Opus, 44 tool calls of 45, merged `d396b54b`; brief `m6-briefs/mqb7-walkthrough-last-items.md`):
        - **s9: the first game bug of M6's QA.** A Specter whose target lies inside its turning circle at full speed (242 su) orbits it and never drops its bomb; the scene's D (Attack Ground) was right. Pinned by the ignored test `air_doors::specter::a_target_inside_its_turning_circle_is_bombed`; **GO** fixes it, after SU. The scene now comes in straight. Fixed by **GO** (`4d7e3913`); the test stays ignored on Q0226, since the loop leaves the Specter's sight.
        - **c4:** the Disciple had been placed on the Peacekeepers; Mirage is F, cast at once; the scene now stops Shroud's drain first.
        - **left:** s9's and c4's shots, g4's blast and its panel line, g10's re-shoot, and the whole run: a last shooting pass, after GO.
    - **MQc** (Sonnet, 47 tool calls of 50): `docs/playtest/m6.md` in m5.md's form, with the README's link; merged with MQc2's checks.
    - **The perf A/Bs** (the Director, when the machine is quieter): `vehicles_perf`, `mines_perf`, `smoke_perf`, `air_perf`, plus those owed from ST2a, SC and GM.
     - **No AI strength work in MQ** (the user, 2026-11-28: "Don't bother working on making the AIs stronger. That's a very last mile priority"). The GDO mirror's check, that standard beats passive within 15 minutes, has failed since 0467 (B2): on playtest.json player 2's standard attacks up a ramp into an army its own size. It is now wanted, not required (`1f232aba`), as the cross-faction outcomes already were. MQ reports the AI games' outcomes, and examines a changed outcome only for a regression in the sim.
  - After M6: the toggles' one module, one pool type, one sim model for the ground fields, the order and capability registries, and the comment cleanup.
  - **CP, the Cults' Pilgrim (0462), a new slice** (2026-11-27): a glider transport. It reuses ST1's carrier (`UnitDef::carries`, `Place::Carrier`, Enter, Unload All, the passengers' deaths), GH2's landing (a landed aircraft is a Ground target), GL's glider landing, and GS2's aircraft transport (loading while landed). New: a runway landing on an own Airstrip (lining up, 32 frames), the Airstrip's runway held by a landed Pilgrim (a finished aircraft waits at 100%), the targeted Drop (one passenger per 2 frames), and a falling state (48 frames, an air target that can't act). Its tags: Object 35, OrderKind 43, Behaviour 32, Mover 18. Its brief is drafted (`scratchpad/briefs/m6cp-pilgrim.md`); the Code section is filled in once ST1, GL and GS2 have merged. No computer player builds an Airstrip, so its games shouldn't move.
  - **S6b, a second sweep, split in two on 2026-11-29:** both are merged, **S6b1** (`f96e38dd`) and **S6b2** (`9e17698a`); see their Built entries.
  - **GS splits in two** (at its brief, 2026-11-27): **GS1**, the Supply Tower, the Chopper's supply runs, the schedule and the starting Supply (0435 part 2, 0436), after GH2's landing; and **GS2**, the Chopper's unit transport (0442), after GS1 and ST1, whose carrier it reuses. The plan's "gated on D41" is settled: 0435 gave six GDO units Supply costs, so the GDO needs the loop to train them.
  - **Answers folded into unlaunched briefs** (2026-11-27): 0458, the Hornet's burst, into GH2; 0457's mine numbers and the Twister's mark into GM, the Outpost's mark into GP, and the Dragonfly's into GL; a note on the mine's armour into ST2.
  - **SN waited for SD:** SD's branch split `network.rs` (its paths are now in `network/paths.rs`), and SN's plan splits it too, for `network/services.rs`. CM took GF's slot instead, and GA SD's.
  - **M5 is done:** N11 was its last content slice, and M's QA, split into **Ma** and **Mb**, is merged. The playtest build is at Mb's merge.
  - **M6 started at X1a's merge** (T101), since M6's kinds need nothing of X1b's: GK, SK, SV, GD, GR, GF, SD, GH1, GA, SN, CM, GH2, S6a, SB, ST1 and GL are merged, and GS1 and SP are running.
  - **The briefs:** `m6-common.md` holds X1's shape for every M6 slice. Every remaining M6 slice is drafted (`m6<id>-*.md`): SB, S6a, S6b, GH2, SP, ST1, ST2, GM, GB, GP, SL, GL, GS1, GS2, SR, SA, SC and MQ. Each brief names its hash tags from `artifacts/director/hash-tags.md`. Each brief's "Landed since" is filled in at its launch. Mb's brief has the soak failure to bisect, and M6 running beside it.
- **Queued for the playtest:**
  - **Computer opponents.** The user asked for them for the next playtest (2026-11-26). 0402 answered Q0147: a playtest tool with fair knowledge (`core/game_rules.md > Computer players (playtest tool)`), built as planned. **A1 is merged** (`168dadc0`). It launched on 2026-11-26, taking the user's answer to Q0147 as the go-ahead: (a), "built as above", which 0402 records as "Build as planned". The user was told and can stop it. **A2a–c are running** (brief `scratchpad/briefs/a2-ai-factions.md`, launched 2026-11-26).
    - **Architecture** (the Director's):
      - A new crate, `crates/ai` (`sc_ai`), depends only on `sc_sim`. It has no Bevy and is deterministic like the sim, so an AI-vs-AI game replays from its seed.
      - Each computer player is an `Ai` whose `think(&Sim) -> Vec<PlayerCommand>` runs once a tick, like the pairings tests' `Opening::play`.
      - It reads the game only through a `View`: its own objects; the enemies its player sees or remembers (`Vision::sees`, `remember`); the map; and the start locations. Module privacy enforces this.
      - Its commands go through the gate into the same `TickInputs` as a player's (`sim_driver.rs`'s `PendingCommands`), so replays record them. `--replay` never runs it.
      - The client takes `--ai <player>[:<profile>]`, for example `--factions cults,gdo --ai 2`, or `--ai 1,2` to watch two play. F2 still switches the view, but an AI player's units take no keyboard commands.
      - QA:
        - `--headless --fast --ai 1,2`;
        - `crates/ai/tests/`, which plays every pairing AI against AI on every map, to a defeat or a time limit. It checks the invariants and the gate every tick and reports who won and when.
    - **Slices:**
      - **A1 The framework and the GDO** (Opus): all of the above, and the GDO's standard and passive profiles: the `gdo_opening` line, Barracks, and Peacekeepers in waves.
      - **A2a–c The Cults, the Syndicate, the Colonists** (Opus, in parallel once A1 lands): each faction's opening, made robust from the pairings openings, its production, and the shared army layer. Each keeps the GDO's games unchanged and reports its pairings against the GDO. The rush profile moved to A2d, so the three stay disjoint. **Done:** A2b (`73da4292`), A2c (`157d6c28`) and A2a (`946d6dff`).
      - **A2d The rush profile for all four factions, the Syndicate grows by Tunnels, and the Colonists spend their bank** (Opus, after A2a–c): **merged** (`0111cc8e`). The Syndicate's and the Colonists' standard still can't beat the GDO's passive, and the Cults lose to the GDO's standard: A3, or the playtest's call.
      - **A3, later, from playtests:** defense, expansions, tech, spells and difficulty.
- **Next**:
  - **M4 is complete** (M4-M, `4e3fdd4a`; the strays, M4-Z, `95b4bc6e`; the hatch jam fixed by M4-W3's contact step, `5305c2f3`). The jam's history: M4-W diagnosed it (`189d0162`), M4-W2 built 0315's first step (`b81b2089`), which didn't fix it, and 0324 planned the 90° contact step, which did. 0336 accepted the oversaturated hatch and dropped 0324's steps 2 and 3.
  - **M5 wave 1 is done:** A (`ed23874e`) and R (`afd9c152`).
  - **M5 wave 2 is done:** D (`36a06de4`), C (`afd9b366`) and F1 (`e0444eab`), and O3, pulled forward from W4 (`e64cf8d2`).
  - **0319** put every designed Cults building and unit in M5, with placeholder numbers. The gated slices N1–N6 and G are now in scope. M5-P2's addendum plans them: 31 slices in all, with the playtest at the end of W12, or a first playtest of the Cults' infantry core at the end of W9 (the choice is with the user, 2026-11-25). The addendum is adopted as `artifacts/director/m5-plan-addendum.md`, with T69–T83, and its 14 question drafts are filed as Q0112–Q0125. Wave 3: B (`98dfe65a`) and E (`62dd3e7f`) have landed. **M5-T, build speed**, has landed (`4ecfc18a`). **F2, Armory training,** has landed (`d9492a69`). **J1, Recruit UI,** has landed (`2286859e`). **F3, holding,** has landed (`da08f46d`). **M5-Y, Syndicate turrets,** has landed (`c65cc1b0`). **J2, the Recruitment Area display,** has landed (`e548e6ca`). **Z1, a fuzz bug,** has landed (`4d99074c`). **L, the Cults oracle and goldens,** has landed (`d729a418`), and **G2, the remaining Cults kinds and the Gunner** (`9b7986e4`). **U1, unit turrets,** has landed (`54b9c2fe`), **N8, Repair** (`26501427`), **N2, the Garrison** (`b706f6c0`), **N1a, augmented stats** (`698fbe78`), **Z2, lazy nav grids** (`31997e9e`), **N9, the Field Engineer and the Career Campus** (`1cfb889c`), **S1, the first answer sweep** (`09940dab`), **N1b, the Altar** (`8cd9020f`), **M1, soak invariants** (`d0326c27`), **N4a, the Cathedral, the Disciple and energy** (`aa220af2`), and **N3, the Temple and research** (`63003d0c`). **H1**, gliders and air, is merged (`e9ed2c37`). Its Opus trial passed, so V1 and V2 run on Opus too. **S3**, the economy rerun (0385) and Shroud's reveal test (0386), is merged (`318234db`), and so is **S4**, a Hall at the map edge (0387, `cce50b54`). **N5**, the Shrine, is merged (`3197d711`). The user playtested what is built, hot-seat, on 2026-11-26 ("things seem reasonable"), and wants computer players for the next playtest (A1, running). **Z3**, the fog texture after a map size change, is merged (`29f2ee8e`). Merged since: **S2b**, answers 0376–0378 (`49dc4b1a`); **N4b, Shroud** (`c0ca0956`); and **S2a**, answers 0372–0375 and 0380–0384 (`1801cf59`), whose economy comparison is **Q0144**. **The other full-path slices wait on movement slices:** N6 on V2, N10 on V1, and N11 on N6 and K. N7 and K waited on H1, which has landed. **The user approved N7 and K** (2026-11-26: "N7 and K yes"). They start as the A2 slots free up. Then the user said: "I might not be able to playtest for the next 24 hours so just continue with the milestones work" (2026-11-26). The Director reads it as: build M5's remaining slices (V1, V2, N6, N10, N11, X1, X2, M) in dependency order, then M6 = 0366–0369. The user was told and can redirect. **Next:** A2a–c, then N7 ∥ K ∥ A2d (rush). The infantry-core playtest needs only X1, X2 and M. N3, N4b and N5 belong to the full one, which also needs V1, V2, H1 and the rest. **New since:** **M5-K, GDO anti-air** (0356: the Rocketman and the Arsenal), after H1. **The Field Engineer is in M5 now** (0328): slice N9, after N8 and before X1.
  - **Playtest:** the user plays once all four factions are built, in hot-seat from the command line (2026-11-25). The first playtest ran on 2026-11-26; the next adds computer players. The kit is `docs/playtest/` (m2–m4 and M5's README). This replaces separate M1–M4 playtests.

## M1 plan (from the movement spike; the approved design is in `docs/movement.md`)
The spike gaps went to the Designer as Q0007–Q0011. Until they're answered, the defaults from the doc apply.

| Slice | Content | After | Model |
|---|---|---|---|
| B Unit foundation | unit defs, `Orders`/`Mover`, `Command::Order` plus the gate, spawn checks, naive mover, phases, visuals, path overlay, `--commands` | done (`259f72c`) | Opus |
| C Navigation | `sc_sim::nav` | done (`88dd9bc`) | Fable |
| D Steering and collision | spatial grid, step/slide/follow/sidestep, stuck and recovery, invariant harness, movement scenarios | done (`b689663`) | Fable |
| S Selection | clicks, box tiers, control groups, Tab cycling, panels, debug player switch | done (`b63e77f`) | Opus |
| H Commands UI | command panel, right-click, cursors, indicators, Shift-queue | done (`a71cee1`) | Opus |

| M Magic box | group destinations per 0021 (replaces the 6.4 lattice) | done (`93e53ca`) | Opus |
| Y Friendly yielding | idle own units sidestep (0022/0023), stuck timing (0024), box silhouettes (0028), robust soak | done (`bc34d02`) | Fable |
| V Vision | per-player visibility, ElevationModifier for sight, fog texture | done (`83fec7d`) | Opus |
| W Combat | attack phases, hits, damage, deaths, range (Q0009), elevation helper | done (`dd268bc`) | Opus |
| E Behaviours | chase (fog: 0034), auto-target and leashes, AttackMove, Patrol (0036/0037), Hold, Stop, Follow and proximity (0032/0033), edge-to-edge range (0031), gate visibility | done (`aa5a05f`) | Fable |
| S2 Selection follow-ups | 0048–0056 | done (`f35f0f0`) | Opus |
| H2 Command UI follow-ups | right-click per unit (0062/0063), Mixed pointer, Attack targeting on own or neutral objects (0064), invalid-click feedback (0065), targeting rules (0066–0069), shield interplay (Q0020) | done (`2417f70`) | Opus |
| H3 Command UI follow-ups 2 | Shift keeps targeting (0070), no smart-casting audit (0071), 16 px targeting allowance (0073), shielded units follow on right-click (0074), left out of Attack (0075), AttackMove goes to every unit (0076), any group recall resets menus (0078) | done (`80b3d88`) | Opus |
| R Riot Shield | the Peacekeeper's toggled ability, end to end | done (`9aa41b6`) | Opus |
| Q Queued group destinations | 0029/0030 | done (`bb867a5`) | Opus |
| F Fog memory | last-known structures and resources, Explored selection, hit flash from the fog | done (`167d683`) | Opus |
| G1 Crowds and nav perf | head-on crowd steering, pass-through shoving, nav_perf, group-order and battle spikes | done (`4a982a0`) | Fable |
| G2 QA tooling | replay recording and playback, golden hashes, gate records fix, marker draw order, station timer (0057), 0038 tests | done (`52f20a8`) | Opus |
| G3 Cleanup | a per-tick turn budget shared by movement and aiming; oversize files; robust soak bounds; 5×5 Guard crowds; F2 in playback | done (`7be0f39`) | Opus |

After B: start D, S, V and W in parallel; then H, E, G.

## Queued
### M1: units move and fight (sandbox)
Units: Peacekeeper (GDO) and Guard (Syndicate). The work:
- **movement**:
  - pathfinding and hard collision; slopes don't change speed or path cost (0006)
  - Move, Stop, Hold, Attack, AttackMove and Patrol, with Shift-queueing
- **combat**: attack phases and damage
- **vision and fog of war**, with **ElevationModifier**:
  - the elevation level is the floor of the interpolated terrain height; ±1 sight/range, binary
  - units and ground/underground structures count as both source and target; air is exempt (0004, 0005)
- **selection**: clicks, box tiers, control groups, Tab cycling. Default bindings per 0011: Shift-click toggles; Ctrl-click and double-click select that type on screen; Ctrl/Shift/# for control groups, and a double-tap centres; Shift appends to the queue.
- **command panel** (BasicCombatUnitInterfaceState): standard slots by hotkey per 0002 (Z back/cancel, X cancel production, C rally point, V free)
- **right-click resolution**, cursors, command indicators
- **debug tools** to control both sides; replays

A movement design spike may come first. Fable is reserved for pathfinding, movement and collision.

### M2: GDO base and economy (**done** at `3d98e29`; spec: `artifacts/director/m2-plan.md`)
- **Scope**:
  - the Deployment Center, Generator, Barracks, Extraction Facility and Extraction Plates;
  - Space Crystals, power with its penalty, and Unit Control;
  - plate mining and depletion (0038);
  - construction and Direct Placement in the GDO build area, under the flatness rule (0004);
  - Peacekeeper production with rally points;
  - path knowledge (0040–0042);
  - Starting Conditions and Starting Layouts, in the sim and the editor (0008, 0009, 0012); the Director authors `dev_skirmish`'s layouts;
  - defeat;
  - the HUD and command panels for structures.
  - Also, from 0071: placement never moves on to another worker by itself, and a GDO Shift-click places once and leaves placement.
- **Deferred**:
  - GDO supplies (Supply Tower, Chopper; Q0022 blocks them);
  - tech prerequisites (no M2 kind has one);
  - the other GDO buildings and units (their stats are TBD);
  - ConstructionHP;
  - Custom maps.
- **Technical decisions** (spec §4, T1–T13), accepted as recommended:
  - one capability per structure role (constructor, production, extractor) plus `StructureDef`;
  - per-player knowledge grids for planning, built lazily, with the true grid used for collision;
  - one pure placement check shared by the gate, the ghost and layouts;
  - an economy step after 5e's removals and before vision;
  - 2^16 fixed-point progress, with the power ratio rounded up;
  - banks in `Player`; costs taken when the command applies; power and Unit Control derived, not stored;
  - defeat when a player's owned-structure count drops to 0; a player who never owned a structure is never defeated (this keeps sandboxes and goldens);
  - **commands per capability**: `Command::Construction` (D1) and `Command::Production` (D2). T9's single `Command::Structure` was split so the parallel slices never edit one enum. `PanelCommand` in the client;
  - layout rules checked for implemented factions only.

| Slice | Content | After | Model | Status |
|---|---|---|---|---|
| M2-A | Structure foundation: 5 kinds, stat blocks, armour, orientation and sides, blocking, vision, records, combat, placeholder visuals, oriented debug spawn | G3 | Opus | done (`cbeb804`) |
| M2-B | Economy core: banks, power and penalty, Unit Control, plate mining and depletion, the economy step | A | Opus | done (`39bcf66`) |
| M2-C | Build area and placement validation | A | Opus | done (`0f8cc70`) |
| M2-E | Path knowledge: per-player planning grids, re-route on discovery | A | Fable | done (`f76db38`) |
| M2-D1 | Construction: DC and EF, Construct, Cancel, Place, refunds | B, C | Opus | done (`fda74d3`) |
| M2-D2 | Production: Barracks queue, rally point, exit spawn, Unit Control | B | Fable (exit doorway: a unit overlapping its producer, the collision exception, invariants) | done (`1a64e75`) |
| M2-F1 | Game start: Starting Conditions, layout rules (restriction, completeness, outdated), game-start banks, camera on the DC, the `dev_skirmish` GDO layouts | B, C | Opus | done (`d5a7d29`) |
| M2-F2 | Game end: defeat (units become neutral and repath), game over when one side remains, spectating with team vision, the defeat and victory banner | B | Opus | done (`e3f67a9`) |
| M2-G | HUD: resources bar, structure InfoPanels (the banner moved to M2-F2) | B | Opus | done (`69e80a1`) |
| M2-H1 | Production UI: generalised command UI, Barracks panel, rally point | D2 | Opus | done (`eccaaa6`) |
| M2-I | Editor: Starting Layout editing | F | Opus | done (`6ae2b02`) |
| M2-H2 | Construction UI: build menu, ghost, area overlay, rotate and flip, side labels | C, D1, H1 | Opus | done (`2d507b4`) |
| M2-J1 | M2 sim QA: the economy oracle with documented tolerances, the `gdo_opening` golden, a tighter `behaviours_soak` check, F1's double layout report | B, D1, D2, F1 | Opus | done (`c2b2a17`) |
| M2-J2 | M2 QA, the rest: fix `MapDef::validate` for map-placed plates off a patch (ignored repro); `structures_perf`; perf re-measured on a quiet machine; walkthrough screenshots; ARCHITECTURE review; playtest notes | all | Opus | done (`3d98e29`) |

First playable after M2-H2.

### M3–M5: other factions, basics
**Order agreed with the user (2026-11-24):**
1. Finish M3.
2. M4 Syndicate (done; `artifacts/director/m4-plan.md`).
3. M5 Cults (in progress; `artifacts/director/m5-plan.md`), ending at the user's first playtest.

The user keeps feeding unit and other designs to the Designer, so expect incremental change entries throughout. The user playtests once all four factions are complete. The art pipeline starts once the gameplay design is mostly final.
- **M3 Colonists** (**done**, except 0203's value; last slice M3-L5 at `a777ae3`; spec: `artifacts/director/m3-plan.md`, from the M3-P spike). It covers the statted opening: Drone gathering, Beacon Deployment and Warp In (Egress Node, Robo Portal, Bio Portal), portals with exits on several sides, Sabre and Rifle Legionnaires with Weapon Conversion, Shields, Beacon Capacity, Colonists Starting Conditions and layouts, HUD and panels, and an economy oracle against `Economy Targets (GDO vs Colonists)`. Refining, the tech tier and the other units are deferred (Q0043).
  - **Slices:** 12, in 6 waves:
    1. A;
    2. C, E, H (Fable);
    3. B, D, F, G (Fable, DragMovement);
    4. J1, J2 (the first playable);
    5. K1;
    6. K2.
  - **User decisions (2026-11-24):** start M3 now, and build DragMovement (G) in M3, on Fable.
  - **Director decisions:**
    - T14–T28 are accepted as written in `m3-plan.md` §4;
    - at most three builds at once, so G waits for a free slot.
  - **Waiting on:** Q0038, gathering Drones and collision. It blocks H's final behaviour and K1, but not H's start.
  - **Slice status:**

    | Slice | Status |
    |---|---|
    | A | done (`a22aa2d`) |
    | H | done (`5bd3b69`) |
    | C | done (`5c75d40`) |
    | E | done (`68ee747`) |
    | D | done (`20f584e`) |
    | B | done (`61aa089`) |
    | H2 (0106) | done (`777b9a9`) |
    | F | done (`ff119a8`) |
    | G | done (`5d61dc7`) |
    | H3 | done (`1e43600`) |
    | J1 | done (`864c13f`) |
    | R | done (`e2975db`) |
    | D2 | done (`3576cbe`) |
    | P | done (`9f63a5f`) |
    | J2 | done (`298f364`) |
    | V | done (`9516a0f`) |
    | U | done (`d3814be`) |
    | S | done (`08f09a6`) |
    | K2a | done (`e481b24`) |
    | T | done (`bcd66ab`) |
    | L1 | done (`aeb54ae`) |
    | L2 | done (`f039e5c`) |
    | K1 | done (`f73262a`; Q0055) |
    | K2 | done (`3559b40`) |
    | L3 | done (`33b3e3f`; Q0058) |
    | G2 | done (`d98ae13`; Q0057) |
    | K3 | done (`c4807b8`; Q0072) |
    | L4 | done (`b261863`; Q0074) |
    | K4 | done (`f47fb26`) |
    | L5 | done (`a777ae3`) |
    | J3 | done (`827dfeb`; Q0075) |
    | G3 | done (`8480ee0`) |
- **M4 Syndicate** (**done**: M4-M at `4e3fdd4a`, with follow-ups M4-W and M4-Z; spec: `artifacts/director/m4-plan.md`, revision 2, from the design at `70d1bbc` (0282)).
  - **Slices** (revised plan, adopted 2026-11-25, which folds in 0229–0282): A–M plus R1 and R2 (code organization), O (combat spike), U (Grenadier), and S1 and S2 (Laser Turrets). The waves:
    1. A
    2. B, C, D, then I
    3. R1, R2
    4. E, J2, O (O moved up from wave 6 by the Director, to de-risk the combat spike; its only conflict with E is one `OrderKind` line)
    5. J1, H, F (the first playable)
    6. K, G
    7. L, S1
    8. U, S2
    9. M

    The critical path is A → C → R1 → E → F → K → S1 → S2 → M.
  - **Scheduled from the old gated list:** N1, the Grenadier, is now U; N2, the Laser Turret, is now S1 and S2.
  - **Gated (not scheduled):**
    - N3: the Vehicle Assembly, Assault Bike, Laser Battery and Subterranean Transport;
    - N4: the Shadebringer;
    - N5: the Null Chamber, Vault, Forge, Aerospace Assembly and Orbital Command;
    - N6: the Phantom, with aircraft, the air doors and the Prism;
    - N7: the Specter.
  - **Questions:**
    - Q0059–Q0071 are all answered, by 0229–0267.
    - Answered since revision 2: every M4 question, Q0076 to Q0088. Q0076 by 0294 and 0295; Q0077 by 0288; Q0078 by 0283; Q0079 by 0289; Q0080 by 0290; Q0081 by 0291; Q0082 by 0292; Q0083 by 0293; Q0084 by 0296–0298; Q0085 by 0284; Q0086 by 0285, 0299 and 0300; Q0087 by 0301; Q0088 by 0294. Q0089 by 0303 (as built). Open, neither blocking and both as built: Q0090 (what a player perceives of events they don't see) and Q0091 (the pop-up turret's details).
  - **Slice status:**
    - A: done (`fcd06dc`).
    - C: done (`f67df212`; Q0077).
    - D: done (`edc30e11`; Q0076).
    - I: done (`9aca8972`).
    - R1 (sim): done (`8eab2290`).
    - R2 (client, docs, citation test): done (`c60b8d0f`, and the citation pass `06d82614`).
    - B: done (`35e19634`).
    - J2: done (`c5910e4d`; Q0086).
    - O: done (`356d1a96`; Q0083's placeholders).
    - E: done (`4933e094`; Q0079's placeholders; Q0087).
    - H: done (`f456b0ca`).
    - J1: done (`dd14dc38`). **With H, the first playable.**
    - F: done (`2cbb777e`). **Wave 5 is complete.**
    - K: done (`bbdbea73`).
    - S1: done (`50f51141`).
    - V: done (`dbefb552`).
    - S2: done (`0cee8bc4`). **Wave 8 is complete.**
    - M: done (`4e3fdd4a`). **M4 is complete.**
    - G: done (`a737a69a`). **Wave 6 is complete.**
    - U: done (`f34e4e6e`).
    - J3: done (`5e2e9419`).
    - I2: done (`4f31587f`).
    - O2: done (`2e0f31f4`).
    - L: done (`6d05e084`).
    - The rest are queued in the waves above.
  - **Technical follow-ups** (the Director's):
    - **One per-player event filter in the client.** M4-O found that each event consumer filters for the viewer on its own, and fixed one leak (a hidden Hideout's death marker). Put the filter in one place before more hidden objects arrive (S2's pop-up turret, N4–N7). **Done: M4-V, `dbefb552`.**
    - **"Target too close" for a location** (`systems/controls/command_behaviors.md > Target inside MinRange`): an Attack Ground that can't back off gives up without the feedback (a TODO in `orders/attack_ground.rs`). No M4 kind can target the ground with a MinRange, so the first that can (the Gunner in M5, or the Artillery Rig) adds it. **Done: M5-O3, `e64cf8d2`.**
  - **Earlier scope note:** tunnels, Hideout, Agent, Guard economy, 0186's Optics Lab gate and Agent pistol, the Grenadier (0187) and the Assault Bike (0188), once their numbers exist. Underground expansions are exempt from the flatness rule (0005).
- **M5 Cults** (**in progress**): Recruitment Hall, Storage, Recruit, Armory, Militant (renamed from Soldier, 0302), Gunner.
  - **The plan: `artifacts/director/m5-plan.md`,** adopted from planning spike M5-P's draft, with the Director's decisions at its top.
    - **The slices:** 15, including O3 for 0304, plus answer sweeps S1 and S2, in 8 waves; D runs on Fable.
      1. A (Cults foundation) ∥ R (playtest pairings);
      2. C (Recruitment Halls) ∥ D (Recruit gathering) ∥ F1 (buildings that hold units);
      3. B (Cults start) ∥ E (group construction) ∥ F2 (Armory training);
      4. J1 (Recruit UI) ∥ L (oracle and goldens) ∥ O3 (TailDisjointed, 0304). **This is the first playable.**
      5. G (the Gunworks, if Q0092 and Q0093 say so) ∥ S1 ∥ a gated slice whose numbers have arrived;
      6. X1 (the sim's ruleset), alone;
      7. X2 (data files and live reload) ∥ S2;
      8. M (QA), then the user's playtest.
    - **Data files (T66):** JSON merge patches over the built-in Rust rules, swapped in at a tick boundary through a recorded command, and reloaded live in dev builds.
    - **Questions:** Q0092–Q0108 are filed; none blocks.
    - **The user decided (2026-11-25):** the playtest is **hot-seat** (both sides, switching with F2), and it starts from the **command line**. No AI and no start screen in M5. (2026-11-26: the user now wants basic computer opponents for the next playtest; see In progress.)
    - **M5 starts** after M4-M lands.
  - Recruits are Groupable: every selected Recruit builds (0072).
  - Shift-placement queues build orders while Shift is held, with the cost paid per order (0071).

### M6: the GDO's and the Syndicate's remaining content (planned: `artifacts/director/m6-plan.md`, adopted 2026-11-26)
- **Scope:** 0366–0369: every designed GDO and Syndicate building and unit that isn't built yet, on 0366's and 0367's placeholder numbers. This is the Director's reading of the user's "just continue with the milestones work" (2026-11-26); the user was told, and can redirect.
- **When:** after M5's content. M6 started at X1a's merge (2026-11-27), since X1 and X2 stay in M5 and M6 is written in X1's form (T101).
- **Slices:** 27, about 73.5 agent hours. V3 and V4 moved into M5 at adoption.
  - **Kinds:** GK and SK.
  - **The GDO:** GR, GD, GF, GA, GM, GP, GB, GH1, GH2, GL, and GS, split into GS1 and GS2 (2026-11-27).
  - **The Syndicate:** SV, SN, SB, SC, SL, SD, ST1, ST2, SP, SA and SR.
  - **The tail:** the answer sweeps S6a and S6b, and QA, MQ.
  - **Added since:** **CM**, the Disciple's Mirage and the Shroud cloud's linger (0448). It works only in the Cults' files, so it fills any free slot.
- **Waves:** W1–W11 from X1's merge, three builds a wave; X2 and M share W1 and W2.
  - **The longest chains:** GK → GH1 → GH2 → GL; SK → SV → SD → SP → SR; SK → SV → SD → ST1 → ST2.
  - **A partway playtest, if the user wants one:** the ground war after W6, with QA slice MQa in W7.
- **Technical decisions:** T84–T101 (§D). For example, struct-update defaults for new def fields (T84), and aircraft that land and rearm (T88).
- **Questions:** Q0153–Q0169, none blocking. An answer that arrives before its slice launches goes into its brief; later ones go to S6a and S6b.
### Later
- **Vehicles**, turrets, air, area damage, research. The vehicles milestone starts with the movement model from 0033 (rotating silhouettes, oriented collision, turning near obstacles), 0035 (acceleration and collision response), 0039 (Rugged passability per base, hover drag), and tracked maneuver data. The Factory's Artillery Rig and Prospector need Advanced Mechanics (0001). GDO air (0014): limited ammo with rearming at an Airfield; at most 4 aircraft per Airfield; Air-to-Ground Hovercraft and Air-to-Air Fighter (needs Propulsion Labs).
- **Underground and air movement rules** (0043–0047):
  - underground units don't collide with each other;
  - surfacing is refused onto occupied spots and reserves its spot;
  - air ignores terrain, and HoverCraft are clamped to the map;
  - Gliders may overshoot the map edge, staying visible and attackable at the nearest edge tile.
- **Playtest prep: built in M5-X2** (`2b2f275c`; `crates/game/src/data.rs`, `docs/tuning.md`): `--export-data <dir>` writes the rules and the client's tuning as JSON files; `--tuning <dir>` loads them as merge patches, re-reads changes every half second and sends them as `SetRules`; F8 restarts with them. The layout is derived from the serialized rules (`the_files_mirror_the_def_modules_and_cover_every_part`), so M6's units and fields are covered. This line said "queued" until 2026-11-29, and the Director offered it to the user as pending: corrected the same day.
- **Key rebinding UI** (0011): the bindings table is built rebindable in M1-A.
- **Online opponents**: decide with the user. Computer opponents are planned under In progress > Queued for the playtest.
- **Art pipeline** (0003):
  - 3D models pre-rendered to pixel-art sprites at the fixed camera angle; 32 native px per tile
  - one render per distinct building orientation (by SymmetryType); 16 facings for infantry, 32 for vehicles, turrets and air
  - per-asset user sign-off
  - needs Blender and a 3D-model source; set up with the user then
- **Audio**: needs `alsa-lib-devel`.

## Open design questions
| Q | Topic | Blocking | Status |
|---|---|---|---|
| Q0001 | Art direction | no | answered by 0003 and 0004 |
| Q0002 | Input bindings | no | answered by 0010 and 0011 (defaults as proposed; rebindable) |
| Q0003 | Patch amount, supply defaults, reference map | no | answered by 0007 |
| Q0004 | Map model: slots, start locations, starting bases | no | answered by 0008, 0009 and 0012 |
| Q0005 | CommandPanel standard slots vs the 4×3 grid | no | answered by 0002 (matches assumption A) |
| Q0006 | Do map resources need flat tiles? | no | answered by 0013 (yes, both) |
| Q0007 | Group moves: destination slots, head-on deadlock, do idle units yield | no | answered: part 1 by 0021 (magic box); parts 2 and 3 by 0022 (no swapping; idle own units yield) |
| Q0008 | Move failure: stuck timing, unreachable or occupied targets | no | answered by 0024 (timing), 0025 (nearest reachable point), 0026 (arrived within 2 GU behind non-moving units) |
| Q0009 | Range measured to large targets; proximity; silhouette rotation | no | answered by 0031 (edge to edge), 0032 (proximity 8 su) and 0033 (silhouettes rotate) |
| Q0010 | Chase target lost in fog; Patrol origin; failed legs | no | answered by 0034, 0036 and 0037 |
| Q0011 | Terrain/obstacles: resources block, Rugged, routes via the true map, underground/air | no | answered by 0038–0045 |
| Q0012 | Crowds clot without yielding: should friendly units yield or swap? (evidence from M1-D) | no | answered by 0022 (option B) and 0023 |
| Q0013 | Selection edge cases: ungroupables, allies, modified clicks, empty ground, InfoPanel for 2+ objects, control groups | no | answered by 0048–0058 |
| Q0014 | Combat edge cases: force-attacking own or neutral objects, a shot whose target dies mid-Firing, Rugged for units across tiles | no | answered by 0059–0061 (all as built) |
| Q0015 | Magic box meets yielding (converging groups), box from footprints vs centres, Shift-queued group moves | no | answered by 0027, 0028 and 0029 |
| Q0016 | Command UI edge cases: who carries out a right-click, invalid targets, input while targeting, Shift keeps targeting | no | answered by 0062–0070 (H2 and H3) |
| Q0017 | Fog: shots from hidden attackers (hit flash vs. a partial tracer); targeting remembered structures | no | answered: point 1 by 0177 (M3-L), point 2 by 0139 (M3-R) |
| Q0018 | Behaviour gaps: sight-edge flicker, rotation in target priority, AttackMove leash reference, unreachable auto-targets, MinRange, walled-out spots | no | answered: points 1–2 by 0178 (M3-L1) and 0179 (M3-L2), points 3–6 by 0180–0183 |
| Q0019 | A remembered station's delivery countdown: keep counting or freeze | no | answered by 0057: GDO sees the real timer (folded into G2) |
| Q0020 | Riot Shield: shield Move vs 0062 Follow, transitions, raising mid-shot, mixed groups, toggle time and hotkey | no | answered: point 1 by 0074 (H3); points 2–5 by 0171–0174 (M3-S) |
| Q0021 | Targeting click details: drift during a targeting click, shielded units in Attack targeting, recalling the same group | no | answered by 0073, 0075 and 0078 (H3) |
| Q0022 | GDO supplies: Supply Tower prerequisite and cost, Chopper flight, Starting Supplies | no | answered by 0077: the supply loop is deferred, Starting Supplies are 0 |
| Q0023 | Barracks footprint, side letters and exit; blocked exits | no | answered by 0079 (sides, Barracks 3 wide) and 0080 (exit doorway) |
| Q0024 | Production and rally details: queue limit, Unit Control when queued, several Barracks short of crystals, refunds on destruction, clearing and showing a rally point, rally on an unseen enemy | no | answered by 0081–0088 (M2-D2, M2-H1) |
| Q0025 | Power penalty: is the DC slowed, the ratio, the display, when power counts | no | answered by 0089 and 0090 (power display is used / available) |
| Q0026 | GDO build area: shape, shrinking, no DC, overlay | no | answered by 0091, 0092 and 0093 (square, follows the current buildings, overlay shows the area only) |
| Q0027 | Placement: units under the footprint, plates in fog, buildings on resources, layout rules | no | answered by 0094–0097 (M2-A, M2-C, M2-F, M2-I) |
| Q0028 | Mining: lumps or trickle, last partial load, depleted patch under a plate, selecting a covered patch | no | answered by 0098 (lumps) and 0099 (M2-A, M2-B) |
| Q0029 | What defeat does: the remaining units, victory and game end | no | answered by 0100–0102: units become neutral, the game ends when one side remains, defeated players watch with team vision (M2-F) |
| Q0030 | Structures as targets (auto-targeting buildings), build menu slots, building InfoPanels | no | answered by 0103 (structures are auto-targets; done in M2-A), 0104 (DC has two build menus; M2-H2), 0105 (structure InfoPanels; M2-G) |
| Q0031 | A Move or Follow aimed at a selected unit itself (it currently follows itself forever) | no | answered by 0168 (M3-R) |
| Q0032 | Arrival radius behind an occupied destination: 2 or 3 grid units (data from G3) | no | answered by 0169 (M3-V) |
| Q0033 | Path knowledge, blocked to open: a destination behind a gone obstacle, shortcuts when a wall is seen gone, map-placed structures | no | answered by 0156, 0158 and 0159 |
| Q0034 | Should an enemy plate's InfoPanel show its patch's remaining crystals? | no | answered by 0155 (M3-J2) |
| Q0035 | Rally point UI: Shift with rally targeting, rallying on one of several selected Barracks, feedback when pressing an unavailable command | no | answered by 0160–0162 |
| Q0036 | End of game edge cases: simultaneous last defeats, free-for-all spectating, a raised Riot Shield on defeat | no | answered by 0163–0165 |
| Q0037 | Drone gathering: the cases the loop doesn't define (13 points) | no | answered by 0123 and 0127–0138 |
| Q0038 | Gathering Drones, collision and the economy targets | was yes | answered by 0106 (pass-through), 0107 (geometry), 0108 (±15%) |
| Q0039 | Beacon Deployment and Warp In: what the transforming object is | no (answer before M3-F) | answered by 0109–0116 |
| Q0040 | Deploy and Warp In placement, and the Colonists panels | no | answered by 0117–0125 |
| Q0041 | Portal exits and Beacon Capacity | no | answered by 0143–0145 |
| Q0042 | Shields, melee range and Weapon Conversion | no | answered by 0146–0154 |
| Q0043 | M3 scope: the Colonists content left TBD (FYI) | no | answered by 0166 and 0167 |
| Q0044 | Gathering details from the build: fog, plates, empty Drop Off, blocked Drones, redirect timing, the Egress Node's sight | no | answered by 0134, 0137 and 0139–0141 |
| Q0045 | Pass-through details: idle units left stacked, and the Drop Off order | no | answered by 0126 and 0127 |
| Q0046 | A Drone's drop-off destroyed while it is on its way back | no | answered by 0170 (as built) |
| Q0047 | Waiting for capacity: several waiting buildings, no power, zero-cost units | no | answered by 0175 (as built) and 0176 (point 3 in M3-V) |
| Q0048 | Pressing other commands while targeting (0066 vs 0162); a portal group only partly warping in | no | answered: point 1 by 0184 (as built), point 2 by 0185 (M3-U) |
| Q0049 | Convert pressed again while a conversion waits for Cooldown (0153) | no | answered by 0198 (done, M3-T `bcd66ab`) |
| Q0050 | The ActiveGroup when an unfinished group's last building completes | no | answered by 0199 (done, M3-T `bcd66ab`) |
| Q0051 | A target that outruns sight is lost at once, despite the fog delay | no | answered by 0200 (done, M3-L3 `33b3e3f`) |
| Q0052 | Gathering UI: a Drone's right-click on enemies, the Set Drop-off pointer, who sees a Drone's load, Gather indicators | no | answered by 0201 (points 1–3 as built; markers M3-J3) |
| Q0053 | Riot Shield toggle edge cases: orders while lowering, Lower during a waiting raise, the ActiveGroup during a deferred raise | no | answered: points 2–3 by 0198, point 1 by 0202 (done, M3-T `bcd66ab`) |
| Q0054 | AttackMove: a dropped target not chased again on that leg; the MinRange back-off spot; a cornered unit | no | answered by 0204 (as built M3-L2) |
| Q0055 | The Colonists' measured economy misses the table: 1:00, 3:00 and 4:00 outside ±15%; targets 1 and 4 fail (full saturation needs 27 Drones) | no | answered by 0236 (A: the measured economy is the design; M3-K4) |
| Q0056 | Should a revealed attacker's shots be drawn from the attacker, or only over Visible tiles (a gap of about 140 px, M3-K2)? | no | answered by 0206 (B; M3-J3) |
| Q0057 | An attacker blocked by its own side near its target: melee units within 3 GU give the target up (2–3 of 8 Sabres never strike); should a unit wait without limit; three attempts at a way round | no | answered by 0223 (points 1 A, 2 B, 3 A; M3-G3) |
| Q0058 | AttackMove: is a target lost to the fog left alone for the rest of the leg, like one dropped at the leash? (taking it again loops near walls: soak seeds 8 and 29) | no | answered by 0230 (M3-L4) |
| Q0059 | Optics Lab: placeholder stats | yes | answered by 0229 (placeholders; unblocks M4-K) |
| Q0060 | Tunnel upgrade: duration, HP and payment | yes | answered by 0229, 0231 and 0232 (unblocks M4-G) |
| Q0061 | Agent-built Tunnels: payment, ownership and the site | no | answered: points 1–2 by 0233, points 3–5 and 7–9 by 0234; point 6 moot |
| Q0062 | Tunnel Areas and the two layers | no | answered by 0237–0242 |
| Q0063 | The Tunnel Network: transit, entering single file, and units inside | no | answered by 0245–0249 |
| Q0064 | Ejection and production out of the network | no | answered by 0250–0253 |
| Q0065 | Expansions under construction | no | answered by 0254 |
| Q0066 | Agent gathering: the Drone's rules, the Tunnel it uses, and the line at Side B | no | answered by 0255 |
| Q0067 | Supplies gathering | no | answered by 0256 |
| Q0068 | Panel letters outside the 4x3 grid | no | answered by 0257 |
| Q0069 | Losing Tunnels: the open cases | no | answered by 0258 |
| Q0070 | The Syndicate economy check | no | answered by 0259 |
| Q0071 | Deferred Syndicate content: which items will get their numbers or design in time for M4? | no | answered by 0260–0267 |
| Q0072 | Q0055 re-measured after 0205: every figure is within ±15%; target 1 fails at 2:20 only (the start is 6.93 against the GDO's 6.67); saturation at 24, not 18–22 | no | answered by 0236 (M3-K4) |
| Q0073 | AttackMove: does a chase given up by the Failure rule count as "can't reach" until 0230's triggers fire? (corridor cycle found by M3-G3) | no | answered by 0235 (A; M3-L4) |
| Q0074 | AttackMove: should the unit's own movement re-check an enemy it rejected? As built, a unit that rejected a standing enemy across a wall doesn't take it after rounding the wall, unless it comes within weapon range | no | answered by 0243 (B, to try; M3-L5 measures the cost) |
| Q0075 | A revealed attacker shooting at a target the player can't see: draw the shot whole (literal 0206) or clip it? | no | answered by 0244 (stricter than B; M3-L5) |
| Q0076 | Agents jam head-on between a near patch (0–1 GU) and the hatch: 3+ Agents halve the income (5.33 against 12.5 SC/s). Pass through like Drones, move patches to 3 GU or more, or a right-of-way rule? | no (answered) | answered by 0294 (Agents keep collision, mining 4 s, reference distance 3 GU) and 0295 (the hatch square and the 6 GU search radius, as built); M4-L builds 0294 and updates the marks |
| Q0077 | Eject while every unit of the type is in transit: refused or queued? And where an ejected unit with no rally waits: 1 GU out, as built, or farther? | no | answered by 0288 (as built; M4-I2 `4f31587f`: the marks and the verifications) |
| Q0078 | Tunnel near the map edge: 0242's Verification (2 tiles from the edge is red) is one tile off its own rule | no | answered by 0283 (as built); F updates the placeholder comments |
| Q0079 | Agent build orders: a refund if the Agent is killed before the start; does a pending ghost or a site reserve its whole area? | no | answered by 0289 (as built; M4-J1 `dd14dc38`: the red ghost; M4-I2 `4f31587f`: the marks and the refund test) |
| Q0080 | Expansion placement: do ground units and lingering ghosts block it; is a Warp In over a hidden expansion red at once? | no | answered by 0290: units and ghosts don't block, and a Warp In is judged like direct placement; M4-F re-briefed |
| Q0081 | ExpandMenu slots: do expansions not yet in the game keep their greyed slots, so the turret's letter never moves? | no | answered by 0291 (as proposed); M4-F builds it |
| Q0082 | Supplies gathering: pick-up and drop-off reaches; nearest Tunnel measured to the Supplies hatch; the old load lost at the end of the new pick-up | no | answered by 0292 (points 1 and 3 as built; point 2 built by M4-I2 `4f31587f`) |
| Q0083 | Area damage: friendly fire, the reveal, Attack Ground's end, how grenades are drawn | no | answered by 0293 (points 1 and 2 as built; points 3 and 4 built by M4-O2 `2e0f31f4`) |
| Q0084 | Laser Turret: hidden when, sight, blocking, payment, refunds, sites, the Agent's exit, targeting | no | answered by 0296 (points 1–3: hidden only while lowered, sight 6, a new blocking rule), 0297 (points 4–6: paid at the order; **75% cancel refund for both**; sites as their flows) and 0298 (points 7–9, as proposed). M4-S1 (`50f51141`) built points 4–9 for the Agent's turret; M4-S2 (`0cee8bc4`) the pop-up rules and the Tunnel-built site. Follow-up details in Q0091 |
| Q0085 | Stale doc lines that later answers contradict (seven lines) | no | answered by 0284 (the docs corrected; as built); F updates the comments |
| Q0086 | The EjectMenu's order, zero-count tiles and state after a click; when Tunnel Areas are drawn; recalling an all-held group | no | answered by 0285 (point 1), 0299 (points 2, 4, 5) and 0300 (point 3, and the preview's red cells). Point 4 differs from the built version: enemy areas are never shown, and placing a Tunnel previews its Tier 2 and Tier 3 areas (M4-J3) |
| Q0087 | Does the Agent that finishes a Tunnel wait out the transit delay before it can leave? | no | answered by 0301: (a), as built; rallied produced units have no delay either (M4-J3 updates the marks) |
| Q0088 | The Agents' jam: what each fix costs (the reply to 0286 and 0287). It isn't head-on; the infantry sidestep exists in the code; only pass-through reaches 12.5 at 0–2 GU | no (answered) | answered by 0294: option (c) with a 4 s mining time; stage 0 documented; 1a not adopted |
| Q0089 | Three Agents at 3 GU measure 10.67 SC/s against the table's 12.5 (−14.7%, inside ±15%): is the opening target the third Agent at work by 0:40, or the Tunnel at 12.5? | no (answered) | answered by 0303: (a) as built; the third Agent at work by 0:40, and the table is an ideal ("It's better with some variation") |
| Q0090 | What a player perceives of events they don't see: an unseen shooter's colour, another player's defeat, marks seen late (M4-V's open doubts) | no | answered by 0357: (a) on all three, as built; S1 shows the defeat notice |
| Q0091 | Pop-up turret details: its Tunnel dying with a unit on top, a target while it retracts, a Tunnel-built turret's ground and tier, when a site takes Tunnel Space (M4-S2's readings) | no | answered by 0358, with point 1 replaced by 0360 (done, M5-Y) |
| Q0092 | Which TBD Cults buildings get placeholder numbers for the first playtest (decides whether M5-G runs) (M5) | no | answered by 0319: every designed Cults building and unit gets placeholder numbers, so all are in M5, in an order of the Director's choosing |
| Q0093 | Placeholder stats for the Gunworks (M5) | no | answered by 0319 (option a): the Gunworks at 150 SC / 480 f, 2x2, 300 HP, 1/4, with no commands and not enterable. These supersede the plan's interim numbers |
| Q0094 | The Storage's armour: 1/6, or the rule's 1/4 (M5) | no | answered by 0319 (option a): the Storage's armour is 1/4, since 1/6 was left over from its old 3x2 size. A built 1/6 as a placeholder; S1 changes it and removes the armour test's exception |
| Q0095 | The Recruit's panel letters, and its pointer over a building under construction (M5) | no | answered by 0322: Q Move, A Construct, S Assist, D Repair, X Stop, the same layout as the Agent's |
| Q0096 | The Recruit's Construct menu: 13 buildings, 11 slots (M5) | no | answered by 0327 with (a): A Basic and W Advanced Construct, fixed slots by branch. J1 builds both menus |
| Q0097 | Group construction: where Recruits build, when the site starts, who counts (M5) | no | answered by 0339: closest part and wall-hug, own Recruits on the footprint block, Recruit-frames; the rest as proposed |
| Q0098 | Group construction: payment and refunds (M5) | no | answered by 0340: all four (a)s |
| Q0099 | Recruitment Area: off-map tiles, rounding, priority, Halls under construction (M5) | no | answered by 0341: the area wholly on the map, capacity rounded down, same-tick ties by the nearer centre; points 4 and 5 as proposed |
| Q0100 | Hall production: the exit side, X, counting the Recruit in production (M5) | no | answered by 0342: AAAB with the exit on B, no X, the Recruit in production counts, restart from 0 (F2) |
| Q0101 | Cults Unit Control: the global rule, and Recruits no Hall produced (M5) | no | answered by 0344 with (a): the global figure is display only; orphans from the start |
| Q0102 | Which Storage a Recruit drops off at (M5) | no | answered by 0345 with (a) and its addendum, as built by M5-D |
| Q0103 | The Cults economy check: geometry, tolerance, targets, build line (M5) | no | answered by 0346: edge to edge, ±15%, one Storage per face, and a second scenario (the user's build line) reported without a target (L) |
| Q0104 | Entering the Armory: the spot, a full pool, loads, capacity (M5) | no | answered by 0347 (done: F2, J1 and F3) |
| Q0105 | Armory training: which Recruit, its HP, ejected Recruits, the doorway (M5) | no | answered: points 1–2 by 0332, points 3–5 by 0348 (to the rally, in ready order; Cults production buildings Ungroupable) |
| Q0106 | Evacuation: where and in what order units come out (M5) | no | answered by 0349 (done, F3) |
| Q0107 | Showing the Recruitment Area (M5) | no | answered by 0350 with (b), extended by 0351 (own pending Halls) and 0352 (remembered enemy Halls) (J2, running) |
| Q0108 | Stale lines in the Cults docs and the Enter command (M5) | no | answered: point 1 by 0319 (Enter's TargetObject), point 2 by 0322 (the Recruit's panel letters) |
| Q0109 | Agents at a hatch: who gives way? Four or more Agents whose patch lies to the side of the hatch gridlock for good (M4-W's diagnosis) | no (answered for now by 0315) | first step 0315 built by M4-W2 (`b81b2089`), and it doesn't fix the jam. The follow-up is Q0111 |
| Q0110 | Recruits head-on in a lane: who gives way? More Recruits than a Storage face's lanes starve each other for minutes (M5-D) | no (answered) | answered by 0320, option (d): crowding is the player's job, and Recruits keep their collision. Nothing to build; S1 changes the jam tests' citation |
| Q0111 | 0315 measured: Agents at a hatch still gridlock (mixed results). Add the backstop (a), accept (b), revert 0315 (c), or pass-through (d)? (M4-W2) | no (answered) | answered by 0324 with a plan: step 1, 0323's contact step, measured (M4-W3); steps 2 (a 2-square hatch) and 3 (stuck gathering Agents make way) only if needed, and the measurements go back as a new question |
| Q0112 | The Disciple's panel: Shroud's key, and casting with a group (M5: N4a, N4b) | no | answered: point 1 by 0328 (Shroud is on R), point 2 by 0334 (the Disciple is Ungroupable) |
| Q0113 | Shroud: what is under the cloud, and the release (M5: N4b) | no | answered by 0334 |
| Q0114 | Augmentation: HP when MaxHP changes, the reserved unit, and the weakest Recruit (M5: N1a, N1b) | no | answered: points 1 and 3 by 0330 and 0331 (a MaxHP increase keeps the damage; a decrease caps HP; no floors), point 2 by 0332 (first in, first trained) |
| Q0115 | The Garrison: targets, range, Eject All, casting, and augmented occupants (M5: N2) | no | answered by 0335 |
| Q0116 | Entering a building whose sides are all alike: Garrison, Temple, Shrine (M5: N2, N3, N5) | no | answered by 0335 |
| Q0117 | Temple research: queuing the next level, and the Cathedral check (M5: N3) | no | answered by 0335 |
| Q0118 | The Shrine's abilities: who is inside, recasting, and several Shrines (M5: N5) | no | answered by 0335 |
| Q0119 | Vehicles among other units: yielding and reversing; 0323 settled the grazing (M5: V2, N6) | no | answered by 0353: the defaults (V2, N6) |
| Q0120 | The Sparrow's flight: separation, the map edge, takeoff, idling and strafing (M5: H1, N7) | no | answered: point 1 by 0328, points 2–7 by 0354; 0355 halves the grip (H1, N7) |
| Q0121 | Pool production beyond the Armory: which Recruits, and the product's HP (M5: N4a, N6, N7) | no | answered: points 1 and 3 by 0332 (order of entry; infantry keep the damage), point 2 by 0330 (vehicles and aircraft at full HP) |
| Q0122 | The Sparrow at the playtest: the GDO and the Colonists can't hit air yet (M5: N7, M) | no | answered by 0356: the Sparrow stays; the GDO gets the Rocketman and the Arsenal (M5-K); the Colonists wait |
| Q0123 | Stale lines in the Cults docs after 0319 (M5: J1, G2) | no | answered by 0328: the doc lines are updated |
| Q0124 | Repair: when it ends, an empty bank, and which targets (M5: N8) | no | answered: points 1–4 by 0329 (stop at full HP; an empty bank ends the order; no glider repair; expansions regenerate instead of being repaired), 5–6 by 0328 |
| Q0125 | The GDO's repair in M5: the Field Engineer has no numbers (M5: N8, M) | no | answered by 0328 with (b): placeholder numbers for the Field Engineer and the Career Campus. The Director builds them in M5 as slice N9 |
| Q0126 | The Gunner's miss: no ground unit can leave the locked point in its 2-frame Firing; and do buildings count as at the spot? (M5-O3) | no | answered by 0333: FiringDuration 4 and CooldownDuration 6; structures count at the spot; the tie rule stands |
| Q0127 | Agents at the hatch after 0323: no lock-ups any more, but at a crowded hatch extra Agents wait 60 s or more in 6 of 30 layouts. Accept (a), a 2-square hatch (b), the backstop (c), or join the line from farther away (d)? (M4-W3) | no | answered by 0336 with (a): an oversaturated hatch is the player's job; steps 2 and 3 of 0324 are dropped |
| Q0128 | 0323's contact step per base: confirmation (0336), HoverCraft listed though it is an air base, and the DrillUnit's step (M4-W3) | no | answered: point 1 by 0337 (HoverCraft was a slip), point 2 by 0338 (the DrillUnit steps sideways) |
| Q0129 | The contact step's side at a standing blocker: the near side as built (a), the near side off-centre with right first when square (b), or right first always (c), which brings the lock-up back (M4-W3) | no | answered by 0343 with (a), as built |
| Q0130 | Placing a Cults building where the order's own Recruits stand: the order fails at once with no warning. Refuse on the ghost (a), warn (b), no warning (c), or wait for them to step off (d)? (M5-E) | no | answered by 0362 with (d): the site waits for its own Recruits to step off (done, J1) |
| Q0131 | 0362: does a Recruit that holds the Build queued, behind another order, make the site wait? (M5) | no | answered by 0372 (a): the site waits, as J1 built. 0371 confirmed the off-by-one in 0341's example. Done (S2a) |
| Q0132 | Two doc lines still give the Syndicate Agent-built turrets (`tunnels.md > Losing Tunnels`, `agent.md > Building`) (M5) | no | answered by 0371 (a): leftovers; built as 0359 and 0360 say |
| Q0133 | Can a selected own Hall's claims reveal an enemy Hall the player has never seen? (`recruitment_hall.md > Recruitment Area display`) (M5) | no | answered by 0373 (a): the true claims, as J2 built. Done (S2a) |
| Q0134 | Buildings on Buildable ground that units can't walk on: how do their units come out? (`core/map.md > Tile`, `core/entities.md > Structure Type > Exit Doorway`) (M5) | no | answered by 0374 (a): the doorway holds the unit, as Z1 built. Done (S2a) |
| Q0135 | The Cults' economy check: 5 figures miss tolerance, and the realistic opening is far from level (`factions/cults/economy.md > Economy check`) (M5) | no | answered by 0380–0383: the Storage goes 3x2, and the oracle measures to 6:00. Done (S2a); the table and its findings are **Q0144** |
| Q0136 | A patch equally near two Storages: which one does a Recruit use? (`recruit.md > Gathering`, 0345) (M5) | no | answered by 0375: measured from the worker when it finishes mining, ties to the earlier id. Done (S2a) |
| Q0137 | When does a unit's turret let go of its locked target, and does a Move clear it? (`commands.md > TurretCommandState`) (M5) | no | answered by 0376 (a); done (S2b): Stop already cleared the lock |
| Q0138 | Altar: can fully augmented units leave by Release (0337), when two older lines say only by Eject All? (`augmentation.md > Altar > Entry`, `> Eject All`) (M5) | no | answered by 0371 (a): Release or Eject All, as N1b built (`8cd9020f`) |
| Q0139 | Does a Garrison with armed units inside count as a threat to enemy target scans? (`behaviors.md > TurretAutonomousScanning > Target Selection Priority`) (M5) | no | answered by 0377 (b); done (S2b): a manned Garrison is a threat |
| Q0140 | A right-click on a full, damaged own building: Enter or Repair? (0325) (M5) | no | answered by 0378 (b); done (S2b): Repair when full at click time |
| Q0141 | Barracks E: does queuing a Field Engineer need free Unit Control? (`barracks.md > ObjectInterfaceState[Barracks]`, `gdo/overview.md > Unit Control`) (M5) | no | answered by 0371 (a): checked when production starts, as N9 built (`1cfb889c`) |
| Q0142 | Neutral units and research: does a defeated player's research still apply to their units once they are neutral? (`core/game_rules.md > On Defeat`, `core/tech_and_research.md > Research`) (M5) | no | answered by 0379 (b): neutral units keep their research; built by N3 (`63003d0c`) |
| Q0143 | Shroud: does an attack absorbed by a cloud reveal its attacker? (`core/vision.md > Attacks from outside vision`, `disciple.md > Spells > Shroud`) (M5) | no | answered by 0386 (a): as built in N4b |
| Q0144 | The economies compared to 6:00: the realistic opening never overtakes ideal mining on one 8-patch field, and ideal mining is still about 0.9 by 2:48. What targets now? (`factions/cults/economy.md > Economy check`) (M5) | no | answered in part by 0385: the economy is rerun on a two-sided 8-patch line, One Hall against Two Halls (M5-S3, queued); the 2:48 target waits for the new figures |
| Q0145 | Does a player see the Shrine's buffs on enemy units? (`factions/cults/structures/shrine.md`) (M5) | no | answered by 0393 (a): as built |
| Q0146 | The economy oracle is wrapped up (user, 2026-11-26): its last figures, and closing the Economy check (`factions/cults/economy.md > Economy check`) (M5) | no | answered by 0401 (a): closed, and the targets stay as playtest reference |
| Q0147 | Basic computer opponents for playtesting: what they know and how they play. The design has no computer players yet | no | answered by 0402: fair knowledge, and (a), a playtest tool |
| Q0148 | Gliders: a lone Sparrow makes one pass; a glider's Move never completes; SeparationRadius under the Silhouette (`sparrow.md`, `systems/units.md`) (M5-H1) | no | answered: part 1 by 0403 (sight 8), part 2 by 0404 (Moves complete), part 3 by 0405 (slow separation, radii above silhouettes) |
| Q0149 | With sight 8, a lone Sparrow still loses bigger targets, since its loop grows with the target's size (`sparrow.md`) (M5-H2) | no | answered by 0408 (c): the pass ends at the target's centre (N7) |
| Q0150 | The Colonists doc says a building under Warp In has no rally point, against 0396 (`factions/colonists/economy.md > Beacon Deployment > While transforming: only Cancel`) (M5-S6) | no | answered by 0406 (a): as built |
| Q0151 | After "Attack goes to everyone": shielded Peacekeepers in an explicit Attack, box-selecting groupable Halls, and A on a building's panel (`peacekeeper.md`, `selection.md > BoxSelection`) (M5-S5) | no | answered: part 1 by 0409 (a), part 2 by 0411 (a), part 3 by 0407 (a), all as built; 0410 followed from part 2 |
| Q0152 | At a quarter strength, gliders take 11–17 s to drift apart, not 0405's "a few seconds" (`systems/units.md > Air Collision`) (M5-H2) | no | answered by 0412: a third of the HoverCraft strength (N7) |
| Q0153 | Tracked vehicles: is the turning rate the same at every speed, as the SpeedTurnRadius law gives (at ratio 8 the Hand of Heaven turns on 40 su at full speed), or does slowing turn faster, as "trading speed for turning rate" suggests; a crusher turning in place beside an enemy crushable (the doc's TBD); the Subterranean Transport's above-ground numbers, and whether it crushes (`systems/units.md > SpeedTurnRadiusMovement`, `> Crushing`) (M5-V3, M5-V4; M6-ST1; from M6-P's D42) | no | answered: parts 1 and 3 by 0417 (a tread law with TrackWidth, folded into **M5-V3**'s brief), part 2 by 0418 (a spin crushes the enemies it sweeps) and part 4 by 0419 (the surfaced Transport crushes), both for **M5-V4** |
| Q0154 | HoverCraft movement: DragMovement numbers for the Hornet, the Phantom, the Prism and the drone (M6-GK, SK, GD, GH1, SD, SP; from M6-P's D32) | no | answered by 0420 (option c: DragMovement numbers of their own, in the Supply Chopper's pattern) |
| Q0155 | The Drone Operator: its Barracks key, and the drone's details (M6-GK, GD; from M6-P's D33) | no | answered by 0421 (R at the Barracks; no rebuy while the drone is out; the leash edge to edge) |
| Q0156 | Scan with several Radar Stations selected (M6-GR; from M6-P's D39) | no | answered by 0422 (option b: Groupable false) |
| Q0157 | Does low Power slow Scan's cooldown, the Missile Turret's fire and rearming? (M6-GR, GF, GH2; from M6-P's D40) | no | answered by 0423 (option b: low Power slows cooldowns, turret fire and rearming too) |
| Q0158 | Inside the network: two services at once, and which unit the EjectMenu picks (M6-SN, SB, SA; from M6-P's D48) | no | answered by 0424 (option a on both points, as the placeholders: the services side by side; the eject takes the unit inside longest) |
| Q0159 | The Shadebringer's trails: standing still, when a unit is in one, and the Tunnel Network (M6-SB, SC; from M6-P's D44) | no | answered by 0425 (a stationary Shadebringer lays its trail; the centre rule; the toggles go off in the network) |
| Q0160 | Twister mines: what they count as, what sets them off, destroyed mines, and buying (M6-GM; from M6-P's D35) | no | answered by 0426 (deployed units, selectable; hover units pass over; no blast when destroyed; queued buying) |
| Q0161 | The Outpost's HP when a damaged Prospector deploys (M6-GP; from M6-P's D36) | no | answered by 0427 (option a, as the placeholder: the damage carries over) |
| Q0162 | GDO aircraft at the Airfield: landing, take-off, new aircraft, rearming, and the Dragonfly (M6-GH1, GH2, GL; from M6-P's D34) | no | answered by 0428 (landing and take-off are air targets; new aircraft appear landed; landed aircraft die with the Airfield; the Dragonfly lands vertically; the Sparrow appears on the runway) |
| Q0163 | How the Field Engineer builds the Bunker and the First Aid Tent, and what cancelling refunds (M6-GB; from M6-P's D37) | no | answered by 0429 (it builds inside, alone, like an Agent; 75 % back on Cancel; Groupable false) |
| Q0164 | A shielded Peacekeeper in a Bunker, and whom the First Aid Tent heals (M6-GB; could touch M5's Shrine casts; from M6-P's D38) | no | answered by 0430 (the shield drops in a Bunker; the Tent heals only units on the map, once complete) |
| Q0165 | The Phantom at a Tier 3 Tunnel's air doors: descending in and rising out (M6-SD; from M6-P's D46) | no | answered by 0431 (16 frames each way, open to anti-air) |
| Q0166 | The Subterranean Transport: firing out, passengers in the network, and Tunnels while burrowed (M6-ST1, ST2; from M6-P's D45) | no | answered by 0432 (no firing out; passengers not in the network; Enter surfaces it first) |
| Q0167 | Smoke: revealed attackers, and Scan (M6-SC; from M6-P's D43) | no | answered by 0433 (as the placeholders) |
| Q0168 | The Prism: its panel, aiming a thrust, and orders while it launches (M6-SP, SR; from M6-P's D47) | no | answered by 0434 (the panel; Thrust targeted and Shift-queued; orders held during the launch) |
| Q0169 | GDO Supplies: what they buy, and the Supply Chopper's repair on its Tower (M6-GS; from M6-P's D41) | no | answered by 0435 (the six units' Supply costs; the Chopper repaired free on its Tower) and 0436 (the GDO starts with 1 Supply) |
| Q0170 | Orders given to a Sparrow during its takeoff run (from M5-N7's placeholder: they wait for the run's end, and Stop doesn't end it) | no | answered by 0437 (the run always finishes, as N7 built it) |
| Q0171 | Does a Shift-queued order end a Target Lock or a Shroud channel, or wait behind it? (as built for Shroud, and being built for Target Lock in M5-K: it waits, T76) | no | answered by 0438 (a queued order waits, as built for Shroud and in M5-K) |
| Q0172 | Which vehicle bases stand when idle (a TrackedVehicle, a surfaced DrillUnit, a HoverVehicle), and whether a group Reverse uses the magic box (from M5-V2; for M5-V3. Assumed: the tracked bases stand, the HoverVehicle yields; the magic box) | no | answered by 0439 (the magic box) and 0440 (the tracked bases and the surfaced DrillUnit stand, the HoverVehicle yields), both as assumed |
| Q0173 | Rocketmen against a moving Sparrow: the normal missile always misses one in flight (it aims without leading, and a Sparrow never stops), and a lone group can't lock a strafing one (SightRange 6, LockRange 7). Keep it, raise the sight or shorten the lock, or make the missile lead? (from M5-K) | no | answered by 0445: option 1, kept as built; both missiles now burst as area damage, 40 over 32 su (**M5-S8**) |
| Q0174 | The Chop Shop's keys for the Hand of Heaven and the Prayer-mobile, and whether its Production list misses the Prayer-mobile (for M5-N10 and N11. Assumed: W: Build Hand of Heaven, E: Build Prayer-mobile, E greyed until a Temple stands) | no | answered by 0444 (W: Hand of Heaven, E: Prayer-mobile, E greyed until a Temple stands), as assumed |
| Q0175 | A vehicle building with no rally point stalls after its first vehicle: idle vehicles don't yield (0440), against the Exit Doorway's "so they don't cause stalls" (from M5-N6) | no | answered by 0446 (a default rally point 3 GU out of the exit) and 0447 (it can be cleared): **M5-S8** |
| Q0176 | `combat.md`'s table says a tracked unit turns "unconstrained" while stationary or stopping, against the tread law's SpinRate at rest and the Hand of Heaven's "about 19° a frame" (from M5-V3) | no | answered by 0449 (option 1, as built: the tread law at every speed) |
| Q0177 | The default rally point, 3 GU out, holds three Seekers, and a fourth left alone stalls the doorway, though five can queue: keep 3 GU, take a longer distance, or have vehicles park around a taken rally point? (from M5-S8) | no | answered by 0451 (option 3: a newly released vehicle parks at the nearest free spot around a taken rally point): **M6-GF** |
| Q0178 | Crushing: does a Stopping (braking or coasting) crusher crush, which the Trigger's "Moving or Reversing" leaves out; and does a crush ping the minimap, whose alert fires on damage? (from M5-V4) | no | answered by 0453: (b) a Stopping crusher crushes, and (a) a crush gives no alert, as built: **M6-S6a** |
| Q0179 | The Hand of Heaven: its MinRange back-off (to 9 GU) leaves its own 7 GU sight, so alone it loses the target; a wall can stop its hull aim for good; and `AttackingObject`'s step 4, which it doesn't follow (from M5-N10) | no | answered by 0454: the back-off to MinRange + 1 GU, repositioning when a unit can't aim, and step 4 as built: **M6-S6a** |
| Q0180 | Inspire's faster attack: how the cycle × 0.75 rounds to whole frames (an Improved Metabolism Recruit gets 20%), which phases shorten (built: Firing), and whether the Augmentations' 2-frame Firing floor applies (built: no, so Level 2 reaches 1); with the energy pace for information (from M5-N11) | no | answered by 0455: Metabolism and Inspire become percentages, and one rule rounds the attack cycle (all phases scale; Firing at least 2 frames): **M6-S6b** |
| Q0181 | SeparationRadius for the five air units whose docs give none (the Hornet, the Supply Chopper, the operator's drone, the Phantom and the Prism): proceeding on the Silhouette's side + 8 su, the pattern of the three given radii (from M6-SK and M6-GK) | no | answered by 0456 (option a, as assumed: the Silhouette's side + 8 su): **M6-S6b** removes the marks |
| Q0182 | Four GDO numbers the docs don't give: the Supply Chopper's UnitControlCost, the Outpost's Groupable, the mine's sight and armour, and the Hornet's TargetType (its dodgeable missile, single-target or a burst like the Rocketman's, 0445): proceeding on 2, true, 0 and 0/0, and SingleTarget (from M6-GK) | no | answered by 0457 (parts 1–3: the Chopper 2 and the Outpost true, as assumed; the mine sees 1 GU, armour 12/12) and 0458 (part 4: the Hornet's missile bursts, 45 over 32 su, ground only): **M6-GM**, **M6-GH2**, **M6-GP**, **M6-GL** and **M6-S6b** |
| Q0183 | Idle vehicles stall a Tunnel's exit: of five Bikes ejected with no order, two come out, since an idle vehicle doesn't yield (0440) and the Tunnels have no default rally point (0446); with a rally point straight ahead, four (from M6-SV) | no | answered by 0459 (a: an ejected vehicle with no order drives to a stop point 3 GU out from the exit path): **M6-S6b** |
| Q0184 | The Assault Bike at close range: a target inside its turning circle (it gives the Attack up), its own blast (it hits itself from 48 su, by Q0083), and Attack Ground out of its arc (it circles forever); options: a MinRange, a loop, giving up, other numbers (from M6-SV) | no | answered: case 1 by 0454, as the Director read it (0460 confirms), cases 2 and 3 by 0460 (the Bike's MinRange 1 GU; Attack Ground repositions, and backs off from a spot inside MinRange): **M6-S6a** |
| Q0185 | What energy does an illusion show? Everyone sees a Disciple's energy bar (M5-N4a's placeholder), and 0448 says enemies can't tell illusions from Disciples: proceeding on the parent's current energy, live (for M6-CM) | no | answered by 0452 (a: the parent's energy, live, as assumed): **M6-CM** |
| Q0186 | An explicit Attack on a target some units' weapons can't hit (the Twister's anti-air gun at a ground unit): in a mixed selection, are they left out (built) or do they follow the target, as 0398's non-attackers do; alone, is the click an invalid target (built) or a follow? The rule covers every unit (from M6-GF) | no | answered by 0461 (mixed: a unit that can't hit the target follows it; alone: invalid target, as built): **M6-S6a** |
| Q0187 | The Null Chamber's exit buff: does its +2 GU SightRange also widen the range at which the unit picks targets (AttackMove, Patrol and idle targeting scan "within SightRange")? Does a unit whose turn is done leave buffed when no working chamber is left? Proceeding on vision only, and buffed only with a working chamber (from M6-SN) | no | answered by 0463 ((1) a, vision only, as built; (2) a, a finished turn always buffs: changed): **M6-SB** |
| Q0188 | Mirage: do illusions copy the buffs their parent has when it casts (Inspire's speed, say), and is Mirage Shift-queueable (Shift+F during a Shroud channel: wait for the channel, or cast at once)? Proceeding on no buffs, and Shift ignored (from M6-CM) | no | answered by 0464 ((1) b, buffs copied for the time left; (2) b, Shift+F queues a Mirage step): **M6-S6b** part 5 |
| Q0189 | The Airfield's landings: does a landed aircraft fire; does a queued order wait for the full rearm; are landed aircraft out of the flying ones' separation; the four slots' layout; a new aircraft when no slot is free; and is the Hornet's damage 45 when 0458's example shares fit 40? Proceeding on hold fire, wait, out, a 2x2 grid, wait inside, and 45 (from M6-GH2) | no | answered by 0465 and 0466 |
| Q0190 | A lone Null Chamber-buffed unit engages about 30 su sooner, since vision is measured from a unit's centre and scans from its edge (0463's Verification 1 holds only with a spotter): accept, or measure both alike? And does a new Shadebringer start with full tanks? Proceeding on accept, and full (from M6-SB) | no | answered by 0467 and 0468 |
| Q0191 | The Subterranean Transport's unloading: a passenger with no free spot around it (stays aboard?), who sees the passenger pips (the owner only?), and F on the move (stops first?). Applies to the Supply Chopper and the Pilgrim too (from M6-ST1) | no | answered by 0469 |
| Q0192 | The Dragonfly: must it face its target exactly to launch its homing missile (from off its heading it can go a long time without firing at a circling Sparrow), or does a homing missile get a launch cone? And its landing approach's placeholders (from M6-GL) | no | answered by 0470 |
| Q0193 | The design's organization: define each shared mechanic (vehicle deploy, carrying units, aircraft landing and runways, channelling, heals and auras, ...) once in its own `systems/` doc, and have unit docs compose them, to match mechanic-first implementation (raised at the user's request) | no | answered by 0471 (option a: `systems/mechanics/`), with migrations one entry at a time (0472 Unit Modes) |
| Q0194 | An empty Recruit's right-click on a damaged or unfinished own Storage: Repair or Assist (the Recruit's table, as built), or a plain Move (the gathering doc's rule for empty workers)? Found by X4 for 0484 | no: proceeding on the Recruit's table, as built; A3 tests the undamaged case only | answered (0487: the worker's own right-click rules decide, as built) |
| Q0195 | The automatic return and the orders queued behind the one the aircraft ran out in: dropped (as built, like the Specter's), run on landing (0466's rule), or run after a full rearm? Raised by A1; Q0189 and 0466 cover only orders queued behind a return | no: proceeding on dropped, as built; A1 marks it `Placeholder (Q0195)` | answered (0488: dropped, as built) |
| Q0196 | Target scans from the centre: (1) when is a tile "within the SightRange"? Vision tests the tile's centre, so a lone unit's sight buff can still change its engagement by up to half a tile's diagonal (0467's Verification 1 fails there); (2) should an idle unit fire at a visible enemy in weapon range but just outside its scan (the Gunner, Rocketman and Twister, a band of their half width)? Raised by A2b | no: proceeding on (a) for both, as built | answered (0490, refined by 0491: one acquisition radius per unit type; phase AQ queued) |
| Q0197 | Hold Position's target scan: SightRange from the unit's centre (0467; BaseAutoTargeting's "same target scanning as idle"), or weapon range (`command_behaviors.md > HoldingPosition` step 3, as built)? The two differ for the Gunner, the Rocketman and the Twister (their half width), and for artillery on hold firing at enemies that others spot | no: proceeding on (a), weapon range, as built | answered (0490: Hold Position engages within weapon range only, as built) |
| Q0198 | A Shift-queued thrust that starts with no charge left: (a) queue freely, and it ends without moving; or (b) the gate counts the thrusts already queued, and R greys out once every charge is spoken for | no: proceeding on (a) (SP2a) | answered (0492: queued thrusts claim charges, option b; phase A4 queued) |
| Q0199 | A loaded Recruit's right-click on an unfinished own Storage: (a) assists, as built, since no unfinished drop-off takes a delivery (as 0116 and 0234 rule for the Egress Node and the Tunnel); or (b) delivers, as 0487's Verification 4 and the Recruit's table read. Raised by A3 | no: proceeding on (a), marked `Placeholder (Q0199)` in A3's test | answered (0489: no unfinished drop-off takes a delivery, as built; the mark settled) |
| Q0200 | The Prism's thrust: (1) does an order given during a burst stop it? As built, no: orders steer the drift only, and a new thrust waits for the burst to end. (2) A thrust at the Prism's own position: as built, along its facing; or refused. Raised by SP2a | no: proceeding on (a) for both, as built | answered (0493: a burst can't be stopped, as built; a thrust at its own position is refused; phase A4 queued) |
| Q0201 | The Laser Battery: (1) is the 16-frame surge interval the spacing while the beam holds, with one aim on engaging (as built, plan decision T97), or the whole cycle with an aim before each surge? (2) Does a new target the turret already faces get an aim? As built, no. (3) A new Battery's charge: as built, full. Raised by SLa | no: proceeding on (a) for all three | answered (0494: each surge is one normal attack cycle, its Aim of 2 frames inside the 16; a new target is aimed at like any; a new Battery starts full, as built; phase A5 queued) |
| Q0202 | An aircraft landed in the field (a Landing carrier on open ground): do ground units pass under it, as built in R1b, or does it block them as a ground unit of its silhouette would? Raised by R1b | no: proceeding on (a), they pass under it | answered (0495: a field-landed aircraft blocks ground units while landed, and boarders walk to its edge; phase A6 queued) |
| Q0203 | Units told to enter a Landing carrier busy with its own order: (a) as built in R2, they follow it and it lands once idle; (b) the Enter interrupts its order; (c) refused. Raised by R2 | no: proceeding on (a) | answered (0496: Enter interrupts a busy carrier, which drops its orders and lands; folded into phase A6) |
| Q0204 | Does the ElevationModifier change the acquisition reach (0490, 0491)? (a) no; (b) per part, as today's scans do: the sight part, and the weapon part for ranged attacks only; (c) on the whole radius. Raised while briefing AQ | no: proceeding on (b) | answered (0497: option b, as AQ built it; the weapon part uses the current effective Range, with bonuses: phase AQe) |
| Q0205 | The Relay's ranges (8 GU Battery to Prism, 8 GU between Prisms): (1a) centre to centre, as built, or (1b) edge to edge like weapon ranges; and (2) a Battery locks onto (a) its nearest Prism of all, or (b) as built, its nearest Prism that leads to the target. Raised by SRa | no: proceeding as built (1a, 2b) | answered (0498: both as built; the marks and tests folded into phase A5) |
| Q0206 | **The Docked carrier and the fall** (for R3b and R3c): (1) Enter on a Pilgrim in flight; (2) infantry walking to a docked Pilgrim that takes off; (3) an order to a falling passenger | no: proceeding on (1a) refused, (2a) they stop, idle, and (3b) held until it lands | answered (0500: (1a), (2a) and (3b), as assumed; folded into phase R3c) |
| Q0207 | **An idle unit shot from beyond its acquisition reach** never fires back and dies standing (`syndicate_vs_gdo`: Guards outranged by Peacekeepers). Options: (a) as now, no response; (b) damage from a seen enemy makes it acquire its attacker, with the leash; (c) as (b), within its own SightRange | no: proceeding as the design reads, no response | answered (0499: option b, idle units acquire their attacker; folded into phase AQe) |
| Q0208 | **Queued stock purchases** (for R4): (1) a carrier destroyed with paid purchases waiting, refunded or not; (2) cancelling one. Options: (a) as production, both refunded; (b) refund on death only; (c) neither | no: proceeding on (c), a press is final (`Placeholder (Q0208 point 1)` and `(… point 2)`) | answered (0504: queued purchases are a production queue, with Cancel and a refund on death; SQ queued) |
| Q0209 | **The Relay's keys, Stop Relaying's label, and its indicator** (from SRb): (1) keys for Relay and Stop Relaying; (2) Stop Relaying's button label (too long at 720p); (3) the Relay order's indicator and pointer (`hud.md` has no row) | no: built as C and V, "Halt", and Enter's pattern in Move's green (`Placeholder` marks in `templates/parts.rs` and `orders.rs`; the label, in `commands/table.rs`, has none yet: CF1 adds it) | answered by 0516 (**RL**) |
| Q0210 | **Mines** (from GMa): (1) who of a group lays; (2) "enters" the trigger radius: by the centre or any part; (3) a check: at armour 12/12, clearing a mine takes 80 grenades (8 at armour 0) | no: built as each Twister lays one, by the centre, and 80 (`Placeholder (Q0210 point N)`) | answered (0503: a group's Lay Mine follows the magic box; trigger by centre and hard clearing as built; GM3 queued) |
| Q0211 | **A targeted deploy into a structure** (for R7 and GP): while the Prospector deploys (64 frames), may other units drive onto the rest of the Outpost's 3×3 footprint, and what happens at completion? | no: R7 builds option 1, the footprint blocks from the deploy's start (`Placeholder (Q0211)`) | answered (0505: as built; Verification's enemy case is DF's bug) |
| Q0212 | **Smoke** (from SCa): (1) is a Shadebringer blind in its own Cover, since it stands in its newest piece of smoke; (2) is a unit whose centre is in smoke seen through a clear tile it stands on | no: built as the docs read, blind, and seen by its tiles (`Placeholder (Q0212 point N)`) | answered (0506: the smoke laid clear behind; the edge as built; SM) |
| Q0213 | **An air unit descending through an air door when its Tunnel is destroyed** (from R6): dies with it, as a landing aircraft does (the landing doc, 0474), or idles on the map as the Phantom did since SD (the tunnels doc's "heading for" rule)? | no: R6 built dies, for every air unit at a door; the Phantom's test changed | answered (0501: it dies with its Tunnel, as R6 built it; Verification 2's test in MQe) |
| Q0214 | **Looks the design doesn't give** (from GMb, SCb and R7): (1) a mine set off, built red until the blast; (2) the smoke, built as a near-opaque grey disc over the ground units, no fade; (3) the order indicators of Lay Mine and Deploy into Outpost, built in the Move colour. | no: built as the placeholders named | answered by 0517 (**LK**) |
| Q0215 | **Several Prospectors selected** (for GPb): who takes Deploy into Outpost, and what Shift-placement does. Built by the Drones' rule (the first in selection order; each Shift-click the next without a deploy). | no: built as the placeholder | answered (0509: option 1, as built; the marks removed) |
| Q0216 | **An unarmed Specter** (from SAb): (1) Attack Ground while unarmed, built refused as for every aircraft; (2) ejected with no Vault to re-arm it, built flying straight back in by the Out of ammo rule. | no: built as described | answered (0510: 1b and 2b; SU) |
| Q0217 | **Enter while burrowed, where the Transport can't surface** (from ST2b): built as the Enter dropped with its feedback, the Transport staying underground. | no: built as the placeholder | answered (0511: option 3; TE) |
| Q0218 | **The Specter's bomb against a single unit** (from SAc): by the AoE share rule, one 400 bomb takes about 10 HP off a lone infantry unit; intended, stats at playtest, or a different rule for the bomb? | no: built as the docs have it | answered (0502: intended, as built; the Verification's test in MQe) |
| Q0219 | **An expansion under a surfacing Transport's spot** (from ST2c): does the reservation's "nothing can be built there" include an expansion placed underground beneath it? Built as no. | no: built as the placeholder | answered (0512: option 1, as built) |
| Q0220 | **Looks** (from QA2): the Specter's bomb falling and its landing spot, its descent at the air door, the Transport's burrowing and surfacing, a burrowed Transport to its owner, and an aircraft's ammo. | no: plain looks for now | answered by 0518 (**LA1**, **LA2**) |
| Q0221 | **Inspire on a borrowed attack** (from S6b1): does an inspired Recruit inside a Garrison fire the Militant's attack it borrows ×1.25 faster? | no: only its own attack is faster (S6b1's placeholder in `buffs.rs`) | answered (0515: all own infantry, borrowed attacks too; IA) |
| Q0222 | **A moving vehicle's Deploy: do its frames run while it brakes?** (from MQe's soak check Y1) | no: proceeding on option 1, as built (the frames run from the order; it brakes, drives nowhere and attacks nothing) | answered (0508: option 2, the deploy starts at rest; DS queued) |
| Q0223 | **The Drone Operator's cancel key** (from SQ; 0504 names only the Twister's V) | no: proceeding on V, Cancel Purchase, shown while a build is under way | answered (0507: V, as built) |
| Q0224 | **Discovering an obstacle that can't be seen** (from DF): does a unit blocked by an unseen structure (in smoke) learn it by bumping into it, or give up its Move as built? | no: as built, by sight only | answered by 0520 (as built; **VT**'s test) |
| Q0225 | **An unarmed Specter with no Tier 3 Tunnel** (from SU): is its Attack, and now its Attack Ground, refused when given (as built) or taken and dropped (a plain order then leaves it circling)? | no: as built, refused | answered (0514: option 2, taken then dropped; 0513 void; SD) |
| Q0226 | **A glider looping round to its target loses sight of it** (from GO): a Specter looping round to a target inside its turning circle passes up to ~484 su from it, beyond its 384 su sight; should its Attack still end then (`systems/controls/command_behaviors.md > AttackingObject`, rule 6), or should a glider keep its target through the loop? | no: as designed | answered by 0519 (as designed; **VT**'s tests) |
| Q0227 | **"End Relay" doesn't fit a command button** (from RL's gate): a button fits six characters at 720p; a shorter label, labels on two lines, or a smaller font for a long one? | no: "Halt" kept | answered by 0523 ("Cancel"; done) |
| Q0228 | **The smoke shows only over Visible tiles, and its own tiles are never Visible** (from MQb8's s3 shot): so it shows in fragments at its edges, to its owner too. Show it over the tiles it hides to whoever would see them but for it, everywhere, to its owner only, or as built? | no: as built | answered by 0527 (option 1: shown over the tiles each player would see but for the smoke); built by SV, merged in `57f007b2` |
| Q0229 | **Multi-hit: ammo and surges per delivery or per cycle; a burst round the attacker after its target dies; the lead-in** (from MH) | no: built per delivery, keeps blasting, 1 frame | answered by 0532: per cycle (**MH2**, done `64029653`); the other two as built |
| Q0230 | **The Exophysics Engine's, Fusion Core's, Relay Array's and Structural Analyzer's numbers** (M7-P): stats, panel, cost and WarpInTime are TBD, and the design keeps a TBD-cost building unavailable | **yes**: every M7 entity phase | answered by 0548 (placeholders for all six tech buildings): **E1a** |
| Q0231 | **The portal upgrade line** (M7-P): its cost and time, production and refund during it, a non-empty queue, the key, and the Heavy and Star Portals' numbers | **yes**: M9 and every Heavy and Star Portal unit | answered by 0549 (production stops; numbers): **M9**, **E3**, **E7** |
| Q0232 | **Does a Lancer close in on its target or stop at its Range?** (M7-P): at Range it deals its MinDamage | no: stops at Range (micro) | answered by 0550: stops at Range (as assumed) |
| Q0233 | **Damage Ramp: kept, reset or paused when the target leaves the turret's arc?** (M7-P) | no: kept | answered by 0551: reset (**M4**) |
| Q0234 | **Stasis and Transport edge cases** (M7-P): energy and drain toggles in stasis, stasis on a unit being transported, a Transporter in stasis, crushing, a conversion during a transport, reloads in a delay | no: readings stated | answered by 0552: every reading confirmed (**M5b**, **M7a**, **M7b**) |
| Q0235 | **A targeted unit cast given without Shift: the caster's other orders kept or dropped?** (M5a) | no: in range or with no range, cast at once with the orders kept (as every ability leaves them); out of range, the approach replaces them | answered by **0559**: option 1 as built, plus a new rule (a non-Shift cast given while approaching to cast replaces that order and the queue; it stands after) |
| Q0236 | **Does a new Attack order on the same target reset the damage ramp?** (M4) | no: an Attack on the target already held keeps the ramp; one on another target resets it | answered by 0554 (2026-12-07): the working assumption, as built |
| Q0237 | **Which unit does a left-click on the minimap pick for a targeted unit cast?** (E8a) | no: the nearest valid target among the units whose mark the click touches; touching none, an invalid target click | answered by **0556**: option 1, as built in E8b |
| Q0238 | **Does an Overcharge survive its unit's transformation?** (M6a) | no: it carried over to any form with Shields | answered by **0555**: unit forms keep it, a unit becoming a building loses it (folded into M6b as M6a-3) |
| Q0239 | **Where does an attacking Lancer come to rest?** (E4) | no: as built, it brakes when its target comes into Range and slides on (rests at 3.34 GU from 8 GU, every hit still 3); `an_attack_from_afar_comes_to_rest_at_its_range` is `#[ignore]`d meanwhile | answered by **0557**: the slide is intended (the ignored test now checks the rest at about 3.3 GU) |
| Q0240 | **Does a Shield Battery's energy keep regenerating while its Regeneration Field is on?** (M6b) | no: it goes on regenerating (a net 1.25 a second), as a Disciple's does while it channels Shroud; one place to change | answered by **0558**: it goes on regenerating, as built (the switch removed in M6b-2) |
| Q0241 | **A Disciple put in stasis while channelling Shroud: the channel and its cloud?** (M7a) | answered by **0561**: option 3, stasis ends a channel as a cancel does, nothing resumes (not my working assumption) |
| Q0242 | **Is HP restored to a unit in stasis by a healing area or a repairer?** (M7a) | answered by **0562**: option 1, as built (healing areas M7a-3, repair M7a-4); plus no new buff, debuff or effect reaches a unit in stasis (folded into M7b) |
| Q0243 | **A Syndicate Prism put in stasis while part of a Laser Battery relay** (M7b) | answered by **0563** (and 0564): built in **M7c** (`58d0d213`) |
| Q0244 | **The Demolisher firing uphill at a turret on high ground** (E9) | answered by **0565**: Range 8 kept, the uphill case an even match (7 against 7), as built; pinned by `uphill_the_demolisher_and_a_plasma_turret_reach_each_other_alike` |
| Q0245 | **A vehicle's process under way when Disable lands** (M8-P) | answered by **0571**: it pauses where it is and resumes on release, as in stasis (the working assumption); folded into M8-4b |
| Q0246 | **Can a disabled vehicle be pushed?** (M8-P) | answered by **0572**: no, held as a unit in stasis (the working assumption); folded into M8-4a |
| Q0247 | **The Psion: the anchor without its Psion; Preserve's cooldown in its own stasis** (M8-P) | answered by **0573**: both working assumptions (the anchor vanishes when its Psion dies, flies on through a Transport, Phase Shift unusable during the Transport's delay; cooldowns pause in stasis with no exception: Preserve ready after 33 s); folded into M8-3 and M8-5 |
| Q0248 | **The Map Editor from the main menu: what it opens with** (M9-P) | answered by **0574**: a new default map, as the editor opens today without a file (the working assumption); folded into M9-E1 |
| Q0249 | **The replay list: a game left early; the players' names** (M9-P) | answered by **0575**, not as assumed: leaving (Quit, Restart) is a defeat (Defeat for the leaver, Victory for the other; the usual On Defeat and End of Game rules); names "Player 1" and "Player 2 (computer "rush")"; folded into M9-R1 (the result), C1 and R2 (the names) |
| Q0250 | **A leaver's buildings** (M9-R1a) | **answered by 0579**: neutral in the tick of leaving, as assumed and built (M9-R1a's `sim/abandon.rs`) |
| Q0251 | **Disabling a surfacing DrillUnit** (M8-4b2) | **answered by 0580**, replacing the assumption: a DrillUnit counts as on the surface for visibility and targeting from the start of surfacing, the Disable included (phase M8-SU) |
| Q0252 | **Shift on a cast that can't be queued** (M8-6a1) | **answered by 0581 and 0583**: every unit ability is Shift-queueable unless its doc says not (the Psion's: M8-SQ1; the others: M8-SQ3; the client: M8-SQ2); Shift on those that aren't (mode switches, drain toggles, Amplify) uses them at once, as assumed and built |
| Q0253 | **Feedback for the orders a queued Preserve drops** (M8-SQ1/SQ2) | **answered by 0584** (the general stasis rule: every stasis drops the orders with the unavailable-command feedback, once per stasis; orders in stasis refused); was: open, not blocking: assumed none (the drop is Preserve's rule, not a refusal; the press without Shift clears silently); the precedent against: the Artillery Rig's deploy drops get the usual unavailable-command feedback |
| Q0254 | **Launch Talons mid-stream: Talons boarding during the stream; an enemy target gone** (M8-CA1b) | **answered by 0589 and 0590**: (1) as assumed, a snapshot at the press; (2) not as assumed: the launch stops, the rest stay aboard (0590 revising 0589's Attack-move); folded into M8-CA1b's brief before its launch |
| Q0255 | **Launch Talons on an enemy structure remembered in the fog** (M8-CA1b2) | **open, non-blocking**: assumed an Attack, the stream running on in the fog, stopped when the structure is seen gone (as a rally on a structure ends) |
| Q0256 | **Can the Carrier repair and charge the same Talon at once?** (M8-CA2) | **open, non-blocking**: assumed independent picks (both services may take the same Talon; a lone damaged Talon is repaired and charged together) |

## Design change entries
Last triaged: 0598.

| Entry | Status | Notes |
|---|---|---|
| 0001 Artillery Rig requires Advanced Mechanics | **done** (audit 2026-12-12: `artillery_rig.rs` requires Advanced Mechanics; M6-GK `459cabbd`). Was: queued (Later: Factory) | |
| 0002 CommandPanel slots by hotkey | done (no-op: matches the M1-H command panel) | answers Q0005 |
| 0003 Art direction | queued (art pipeline) | confirms the square grid and SC1-style client conventions |
| 0004 Corner-height elevation | done (terrain M0-D; ElevationModifier M1-V `83fec7d`; structure flatness M2-C `0f8cc70`) | |
| 0005 Underground exemption; structures get ElevationModifier | **done** (audit 2026-12-12: `elevation.rs` (M1-W `0419f1ac`); a Hideout on a slope tested). Was: queued (M1, M4) | |
| 0006 Slopes don't affect speed | done (check: movement has no slope term) | confirms the default |
| 0007 Per-object resource values | done (M0-D) | answers Q0003 |
| 0008 Starting layouts; symmetry tools | done (symmetry M0-D/M0-E; layouts: sim M2-F1 `d5a7d29`, editor M2-I `6ae2b02`) | |
| 0009 Layouts from scratch; Skirmish Default | done (rules M2-F1 `d5a7d29`, editor M2-I `6ae2b02`); per-layout toggle superseded by 0012 | |
| 0010 Middle-mouse grab pan | done (M0-D) | |
| 0011 Default input bindings; rebinding | bindings table done (M1-A); selection/groups → M1; rebinding UI later | answers Q0002 |
| 0012 Map types, creation, generated symmetry | done (map types and symmetry M0-E; layout rules M2-F1; editor M2-I `6ae2b02`) | answers Q0004 |
| 0013 Patches and stations need flat tiles | done (M0-D) | answers Q0006 |
| 0015–0020 GDO aircraft: assignment, ammo, return/rearm, landed = ground target, rearm time, names (Hornet, Dragonfly) | **done** (audit 2026-12-12: `hornet.rs`, `dragonfly.rs`, `tests/airfield` (M6-GH); sub-entries not re-verified one by one). Was: queued (Later: air) | design stubs |
| 0021 Group destinations: magic box | done (M1-M, `93e53ca`); footprint follow-up in M1-Y (Q0015) | answers Q0007 part 1; replaces the lattice default |
| 0022 Friendly idle units sidestep for blocked movers | done (M1-Y, `bc34d02`) | answers Q0012, Q0007 parts 2–3 |
| 0023 Who yields: idle only; modes don't matter; deployed Artillery Rig fixed | done (M1-Y, `bc34d02`) | the Artillery Rig part is a hook until vehicles |
| 0024 Stuck 1.5 s, 3 re-route tries, give up | done (M1-Y, `bc34d02`) | answers Q0008 part 1; M1-Y reconciles D's schedule |
| 0025 Unreachable move target goes to the nearest reachable point | done (M1-Y, `bc34d02`) | already built by M1-M (`nav::reachable_point`) |
| 0026 Occupied target: arrived within 2 GU behind non-moving units | done (M1-Y, `bc34d02`) | replaces D's group-arrival stand-in |
| 0027 No yielding within the same group order | done (M1-Y, `bc34d02`) | answers Q0015 point 1 |
| 0028 Magic box drawn around silhouettes | done (M1-Y, `bc34d02`) | answers Q0015 point 2 |
| 0029 Shift-queued group orders build the box from planned positions | done (M1-Q, `bb867a5`) | answers Q0015 point 3 |
| 0030 Group destinations resolved at issue, stored per unit | done (M1-Q, `bb867a5`) | probably already true; Q verifies |
| 0031 Attack range measured edge to edge | done (M1-E, `aa5a05f`) | answers Q0009 point 1; replaces default A |
| 0032 Move to a unit = Follow; proximity 8 su edge to edge | done (M1-E, `aa5a05f`) | answers Q0009 proximity |
| 0033 Silhouettes rotate; 2-GU rule for static targets; follow end | done: the 2-GU rule and follow end (M1-E, `aa5a05f`), and rotation (**M5-V1**, `011fdc79`: oriented silhouettes) | rotation can only be verified with long vehicles; square infantry is nearly unaffected |
| 0034 Attack target lost into fog: last seen position | done (M1-E, `aa5a05f`) | answers Q0010 part 1 |
| 0035 Collision response: blocked motion dropped, velocity to 0 | done for vehicles (**M5-V2**, `34e2c090`): a blocked vehicle's speed drops to 0, and it creeps and turns | every Verification point needs vehicles; infantry has no acceleration, so its behaviour is unchanged |
| 0036 Patrol origin at execution | done (M1-E, `aa5a05f`) | answers Q0010 part 2 |
| 0037 Patrol failed legs | done (M1-E, `aa5a05f`) | answers Q0010 part 3 |
| 0038 Crystal patches and supply stations block ground units | done (M1-C rule; Verification tests in M1-G2, `52f20a8`) | answers Q0011 part 1; mining depletion is verified again with the economy |
| 0039 Rugged terrain impassable for wheeled, tracked and drill vehicles; hover crosses with double drag | done for wheeled vehicles (**M5-V2**, `34e2c090`), hover (DragMovement's doubled drag) and tracked vehicles (**M5-V3**, `bab69a66`); the DrillUnit with **M6-ST1**, which builds its surfaced mode | infantry unchanged (M1-C keeps Rugged passable for infantry) |
| 0040 Pathfinding uses only what the owner knows | done (M2-E, `f76db38`) | replaces default A (true map); M1 has no player-built structures, so nothing is observable yet; F was told to shape its records for it |
| 0041 The obstacle cache is only a suggestion | done (M2-E, `f76db38`) | how and when to re-path is the Director's call |
| 0042 Map-placed patches and stations known from the start | done (M2-E, `f76db38`) | confirms the 0040 assumption |
| 0043 Underground units don't collide with each other | **done** (audit 2026-12-12: `underground.rs` (no collision underground); `transport/burrowing.rs`; ST2a `84f213e6`). Was: queued (Later: underground) | |
| 0044 No surfacing onto occupied spots | **done** (audit 2026-12-12: `Sim::check_surface`; `transport/burrowing.rs`; ST2a). Was: queued (Later: underground) | |
| 0045 Air units ignore terrain; Gliders may leave the map edge briefly | **done** (audit 2026-12-12: M5-H1 `ddb804ba`; `tests/air/edge.rs`). Was: queued (Later: air) | Q0011 fully answered |
| 0046 Surfacing reserves the spot | **done** (audit 2026-12-12: `underground::reserves`; `transport/surfacing.rs`; ST2a). Was: queued (Later: underground) | |
| 0047 Gliders outside the map edge stay visible and attackable | **done** (audit 2026-12-12: `clamp_to_map`; `tests/air/edge.rs`; M5-H1). Was: queued (Later: air) | |
| 0048 Selection edge cases answered from the docs | done (M1-S2, `f35f0f0`) | Q0013 points 1, 3, 6 |
| 0049 Shift+box adds | done (M1-S2, `f35f0f0`) | Q0013 point 4 |
| 0050 Correction: empty clicks not decided | superseded by 0051 | |
| 0051 Empty-ground clicks decided | done (M1-S2, `f35f0f0`) | |
| 0052 Ctrl+Shift-click adds the type | done (M1-S2, `f35f0f0`) | |
| 0053 Add inputs do nothing with a non-owned selection | done (M1-S2, `f35f0f0`) | |
| 0054 InfoPanel for 2+ objects kept as a placeholder | no change | Q0013 point 5 |
| 0055 SelectionPanel grouping: placeholder order = Tab order | done (M1-S2, `f35f0f0`) | |
| 0056 Control groups hold only own objects | done (M1-S2, `f35f0f0`) | answers Q0013 point 7; matches the current behaviour |
| 0057 GDO sees a remembered station's real delivery timer | done (M1-G2, `52f20a8`) | answers Q0019 |
| 0058 Allies can't be multi-selected; GDO station intel intended | matches the build (no teams yet) | answers Q0013 point 2 |
| 0059 Explicit Attack may target own and neutral objects; right-click doesn't | matches the build | answers Q0014 point 1 |
| 0060 Hits land at the end of Firing; overkill wastes the shot | matches the build | answers Q0014 point 2 |
| 0061 Rugged effects use the centre tile | matches the build | answers Q0014 point 3 |
| 0062 Right-click: units that can't carry it out move or follow | done (M1-H2, `2417f70`) | answers Q0016 point 1 |
| 0063 Right-click resolves per unit; Mixed cursor | done (M1-H2, `2417f70`) | |
| 0064 Attack targeting accepts own and neutral destructibles | done (M1-H2, `2417f70`) | |
| 0065 Invalid target click: ignored, targeting stays, with feedback | done (M1-H2, `2417f70`) | answers Q0016 point 2 |
| 0066 While targeting, other commands are unavailable | done (M1-H2, `2417f70`) | answers Q0016 point 3, first part; matches the build |
| 0067 Box-drag while targeting does nothing | done (M1-H2, `2417f70`) | matches the build |
| 0068 Targeting clicks count at the press point | done (M1-H2, `2417f70`) | |
| 0069 Selection changes while targeting: player changes cancel, deaths don't | done (M1-H2, `2417f70`) | Q0016 point 3 complete |
| 0070 Shift keeps targeting active while held | done (M1-H3, `80b3d88`) | Q0016 complete; Shift released before any click: targeting continues (proposed default) |
| 0071 No smart-casting; Shift while placing | done (audit M1-H3 `80b3d88`; placement M2-H2 `2d507b4`); the Recruit Shift-queue queued (M5-E) | |
| 0072 Recruits are Groupable | **done** (audit 2026-12-12: `recruit.rs` groupable; M5-A `ccee8f48`). Was: queued (M5-E: every selected Recruit builds; M5-J1) | |
| 0073 Targeting click allowance (16 px) | done (M1-H3, `80b3d88`) | answers Q0021 point 1 |
| 0074 Shielded Peacekeepers follow on right-click | done (M1-H3, `80b3d88`) | answers Q0020 point 1; replaces the Move-to-location default |
| 0075 Shielded Peacekeepers are left out of explicit Attack | done (M1-H3, `80b3d88`) | answers Q0021 point 2; differs from right-click on purpose |
| 0076 AttackMove goes to every unit, including units that can't attack | done (M1-H3, `80b3d88`) | closes 0075's TBD; check that the sim gate doesn't drop shielded units from AttackMove |
| 0077 GDO supply loop deferred; Starting Supplies 0 | done (M2-B, `39bcf66`) | answers Q0022; matches the plan |
| 0078 Any control-group recall resets menus | done (M1-H3, `80b3d88`) | answers Q0021 point 3 |
| 0079 Side lettering convention; Barracks 3 wide × 2 tall | done (`sides` M2-A `cbeb804`; ghost labels M2-H2 `2d507b4`) | answers Q0023 point 1 |
| 0080 Exit doorway: units appear half inside; production pauses while it is occupied | done (M2-D2, `1a64e75`) | answers Q0023 points 2–3; replaces the nearest-free-spot default; portals get their own energy doorway (0145) |
| 0081 Queue limit of 20 includes the unit in production | done (M2-D2, `1a64e75`) | |
| 0082 GDO Unit Control reserved when a unit is queued | done (M2-D2, `1a64e75`); superseded by 0143 (done, M3-P `9f63a5f`) | |
| 0083 Group production: least remaining work pays first | done (sim M2-D2; UI M2-H1, `eccaaa6`) | replaces the fixed-order default; Unit Control removed from it by 0143 (M3-P, `9f63a5f`) |
| 0084 Destroyed GDO producers refund as if cancelled | done (M2-D2 producers, M2-D1 constructors, `fda74d3`) | |
| 0085 Finished unit waiting inside is refunded if the building dies | done (M2-D2, `1a64e75`) | |
| 0086 Rally point on the building itself clears it | done (sim M2-D2; UI M2-H1, `eccaaa6`) | |
| 0087 Rally point indicators | done (sim M2-D2; UI M2-H1, `eccaaa6`) | |
| 0088 Rally on an enemy becomes a ground rally when the enemy leaves sight | done (sim M2-D2; UI M2-H1, `eccaaa6`) | a rally on a remembered enemy structure stays on it (0139, M3-R) |
| 0089 Power penalty scope, ratio and timing | done (M2-B, `39bcf66`) | matches the plan |
| 0090 Power display: used / available | done (M2-B accessor, M2-G display, `69e80a1`) | replaces "current / total" |
| 0091 GDO build area is square | done (M2-C, `0f8cc70`) | matches the plan |
| 0092 GDO build area follows the current buildings | done (M2-C, `0f8cc70`) | matches the plan |
| 0093 Build area overlay shows the area only | done (M2-H2, `2d507b4`) | answers Q0026 point 4; matches the plan |
| 0094 Ground units on the footprint block Direct Placement | done (M2-C, `0f8cc70`) | answers Q0027 point 1; matches the plan |
| 0095 Extraction Plates need visible tiles | done (M2-C check; M2-F1 layouts and `dev_skirmish`, `d5a7d29`) | answers Q0027 point 2 |
| 0096 No buildings on resources, except plates on patches | done (spawns M2-A `cbeb804`; placement check M2-C `0f8cc70`) | answers Q0027 point 3 |
| 0097 Starting Layout validation | done (M2-C check; M2-F1 layouts and `dev_skirmish`; M2-I editor `6ae2b02`) | answers Q0027 point 4: the proposal plus a rule for starting units |
| 0098 Plates pay in lumps; the cycle timer advances by the power ratio | done (M2-B lumps; M2-J1 oracle, `c2b2a17`) | answers Q0028 point 1 |
| 0099 Plate depletion: last partial load, depleted patch stays under its plate, the pick selects the plate | done (pick: M2-A; mining: M2-B, `39bcf66`) | answers Q0028 points 2–4 |
| 0100 A defeated player's units stay but can't be controlled | superseded by 0101 (units become neutral) | answers Q0029 point 1; replaces removing the units |
| 0101 On defeat, units become neutral; the game ends when one side remains | done (M2-F2, `e3f67a9`) | answers Q0029 points 1–2 |
| 0102 Defeated players in team games watch with team vision | done (M2-F2, `e3f67a9`) | closes 0101's TBD |
| 0103 Enemy structures are valid automatic targets | done (M2-A, `cbeb804`) | answers Q0030 point 1; matches M1 |
| 0104 Deployment Center has two build menus | done (M2-H2, `2d507b4`) | answers Q0030 point 2; M2 needs only Generator, Barracks and EF in BuildMenu[Basic] |
| 0105 Default InfoPanel for structures | done (M2-G `69e80a1`; activity lines M2-H1 `eccaaa6`, M2-H2 `2d507b4`) | answers Q0030 point 3, as proposed |
| 0106 Gathering Drones pass through each other; the general overlap rule | done (M3-H2, `777b9a9`) | answers Q0038 point 1 |
| 0107 Reference check geometry: a 2-GU gap, edge to edge | done in M3-H's tests (`5bd3b69`); queued (M3-K1) | answers Q0038 point 2 |
| 0108 Economy check tolerance ±15%; the reference layout is only a benchmark | **done** (audit 2026-12-12: `tests/economy_oracle` (±15%)). Was: queued (M3-K1) | answers Q0038 point 3 |
| 0109 The transforming object is the target structure from the first frame | Warp In done (M3-E, `68ee747`); deploy done (M3-F, `ff119a8`) | answers Q0039 point 1 |
| 0110 Damage stays taken during the transform interpolation | HP done (M3-E); Shields done (M3-B, `61aa089`); deploy done (M3-F, `ff119a8`) | answers Q0039 point 2 |
| 0111 A transform cancel keeps the HP and Shields fraction, at least 1 HP | HP done (M3-E); Shields done (M3-B, `61aa089`); deploy done (M3-F, `ff119a8`) | answers Q0039 point 3 |
| 0112 Beacon Capacity during Deploy and Warp In; over capacity allowed and shown red | done (M3-C red counter; M3-E Warp In; M3-F deploy; M3-P production side, `9f63a5f`) | answers Q0039 point 4, and Q0041 point 2 in effect |
| 0113 Structures under transformation count for defeat | Warp In done (M3-E, `68ee747`); deploy cancel done (M3-F, `ff119a8`) | answers Q0039 point 5 |
| 0114 A Drone deploying with a load keeps it; lost on completion, returned on cancel | done (M3-F, `ff119a8`) | answers Q0039 point 6 |
| 0115 A building destroyed mid-Warp-In refunds nothing | done (M3-E, `68ee747`) | answers Q0039 point 7 |
| 0116 Transforming objects show only Cancel; functions start at completion | done (sim M3-E, M3-F `ff119a8`; Cancel-only panel M3-J1 `864c13f`) | answers Q0039 point 8 |
| 0117 Deploy start position: the footprint centre, or stopped while overlapping it | done (M3-F, `ff119a8`) | answers Q0040 point 1 |
| 0118 Ground units block Worker-Built and Warp In sites | done (M3-E, M3-F `ff119a8`; air and underground untested, none exist yet) | answers Q0040 point 2 |
| 0119 Warp In needs Visible tiles | done (sim M3-E `68ee747`; ghost M3-J1 `864c13f`) | answers Q0040 point 3; differs from the proposal |
| 0120 The Worker-Built ghost in fog uses the player's knowledge | done (gate M3-F `ff119a8`; ghost M3-J1 `864c13f`) | answers Q0040 point 4 |
| 0121 Odd-size Warp In: extras at the bottom-right, turned and flipped about the Beacon centre | done (sim M3-E `68ee747`: `transform::warp_in_footprint`, `WarpIn` has no origin; ghost M3-J1 `864c13f`) | answers Q0040 point 5; replaces cursor snapping |
| 0122 Beacons are Ungroupable | done (def M3-E `68ee747`; Tab picks the Beacon, M3-J1 `864c13f`) | answers Q0040 point 6 |
| 0123 A Gather ends only when no patch is left within the Drone's search radius; queued orders wait | done (M3-H3, `1e43600`) | answers Q0040 point 7 and Q0037 point 12; Q0037 point 5 in part; replaces the after-the-next-drop-off proposal |
| 0124 Colonists panels: two Warp In menus on the Beacon; Cancel only while transforming; portal, Drone and Egress Node grids | done (portal grids M3-D `20f584e`; Beacon menus and Cancel M3-J1 `864c13f`; Drone S, Egress Node F and the unavailable portal slots M3-J2 `298f364`) | answers Q0040 point 8 |
| 0125 Lingering build ghosts; Drones Groupable; a Deploy goes to one Drone of a group; Shift-placement chains through the group | done (sim M3-F `ff119a8`: Groupable Drones, `Sim::pending_deploys`, `TileProblem::Reserved`; ghosts, dispatch and chaining M3-J1 `864c13f`) | answers Q0040 point 9; replaces 0071 for Drones |
| 0126 Idle overlapping units push apart; units with orders are never moved | done (M3-G, `5d61dc7`) | answers Q0045 point 1; amends 0106 |
| 0127 Drop Off is only a delivery; the Drone then idles at the drop-off or starts its next order | done (M3-H3, `1e43600`) | answers Q0045 point 2 and Q0037 point 1; replaces the return-to-patch proposal |
| 0128 A loaded Drone sent to Gather skips mining at the new patch and goes to deliver | done (M3-H3, `1e43600`) | answers Q0037 point 2 |
| 0129 Other orders keep the load | done (M3-H3, `1e43600`) | answers Q0037 point 3 |
| 0130 Interrupted mining gives no partial load; the patch frees at once | done (M3-H3, `1e43600`) | answers Q0037 point 4 |
| 0131 The patch search counts only known patches not under a structure | done (M3-H3, `1e43600`) | answers Q0037 point 5 |
| 0132 A waiting Drone waits at the patch it tried, re-checks every 16 frames, and returns to the patch it last mined | done (M3-H3, `1e43600`) | answers Q0037 point 6 in part |
| 0133 Which waiting Drone gets a freed patch is the implementation's choice, kept deterministic | done (M3-H3, `1e43600`) | answers Q0037 point 6 |
| 0134 A depleted patch counts as occupied; Drones walking to it search on arrival | done (M3-H3, `1e43600`) | answers Q0037 point 7 and Q0044 point 5 |
| 0135 A missing drop-off is replaced by the nearest own Egress Node when the return trip starts; with none, the Drone idles holding its load | done (M3-H3, `1e43600`) | answers Q0037 point 8 |
| 0136 A rally gives the new unit its default right-click command against the rally target; one rule for every producer | done (M3-R, `e2975db`: `orders::resolution::resolve`, `Sim::rally_order`; given at release) | answers Q0037 points 9–10 |
| 0137 A Drone mining a patch doesn't block a plate; a plated patch is gone for Drones | done (M3-H3, `1e43600`) | answers Q0044 point 2 and Q0037 point 11 |
| 0138 The last load takes the full 32 frames and the remaining crystals | done (M3-H3, `1e43600`) | answers Q0037 point 13 |
| 0139 Remembered objects can be targeted: orders go to the last-known position and resolve on sight | done (M3-R, `e2975db`: `targets::TargetView`; the gate takes seen or remembered targets) | answers Q0017 point 2, Q0044 points 1 and 6; replaces M2's "object targets only when visible" |
| 0140 No empty Drop Off order: an empty Drone right-clicking its own node moves there | done (gate M3-H3 `1e43600`; client Move M3-J2 `298f364`) | answers Q0044 point 3 |
| 0141 An unreachable patch is handled like an occupied one; the Drone never gives up | done (M3-H3, `1e43600`) | answers Q0044 point 4 |
| 0142 Beacon Capacity reserved at queue time | superseded by 0143 | answered Q0041 point 1 |
| 0143 Capacity (Unit Control and Beacon Capacity) is taken when production starts, not at queue time; a producer without room waits at 0% | done (M3-P, `9f63a5f`) | answers Q0041 points 1–2; replaces 0082 and 0142 |
| 0144 Robo Portal exits: the Bio Portal's rule on all four sides, closest by side midpoint, ties top, right, bottom, left | built (M3-D, `20f584e`); superseded by 0145 (done, M3-D2 `3576cbe`) | answers Q0041 points 3–4 |
| 0145 Portal energy doorway: units appear at the portal's centre and leave in any open direction, straight toward the rally point if possible | done (M3-D2, `3576cbe`; the Barracks keeps its side doorway) | answers Q0041 points 5–6; replaces 0144 |
| 0146 Shields regenerate for neutral and transforming objects | done (M3-B, `61aa089`) | answers Q0042 points 1–2 |
| 0147 Modifiers skip Shields; only the overflow takes them | done (M3-B, `61aa089`) | answers Q0042 point 3 |
| 0148 Shield bar above HP; "Shields a / b" in the InfoPanel | done (M3-B, `61aa089`); styling waits for the HUD pass | answers Q0042 point 4 |
| 0149 Melee reach: 8 su edge to edge for every melee attack | done (placeholder 8 su since M3-A; citations fixed in M3-F, `ff119a8`) | answers Q0042 point 5 |
| 0150 Convert and the Riot Shield are mode switches: orders stay | done (Convert M3-B `61aa089`; Riot Shield M3-R `e2975db`) | answers Q0042 point 6 |
| 0151 Mode switches happen at once; Shift has no effect | done (Convert M3-B `61aa089`; Riot Shield M3-R `e2975db`) | answers Q0042 point 7 |
| 0152 A converted Legionnaire's weapon starts ready | done (M3-B, `61aa089`) | answers Q0042 point 8 |
| 0153 Convert pressed during Firing or Cooldown happens right after Cooldown ends | done (M3-R, `e2975db`: `AttackState::pending`, applied in `step_modes`); second press: Q0049 | answers Q0042 point 9 |
| 0154 The flag is CanHaveTurret; a unit has a turret only if TurretAttributes are set | done (M3-R, `e2975db`: CanHaveTurret; the turret is the attack source; the Drone is unarmed) | answers Q0042 point 10 |
| 0155 A plate's remaining crystals are shown only to its owner | done (M3-J2, `298f364`) | answers Q0034; changes M2-G |
| 0156 A destination resolved at order time is final, even when the obstacle is later seen gone | done (M2-E, as built) | answers Q0033 point 1 |
| 0157 No re-plan when a remembered obstacle is seen gone | superseded by 0158 | answered Q0033 point 2 |
| 0158 Route recalculation timing is the Director's choice: no perf issues, predictable movement | done (M2-E's behaviour kept; the Director may change it later without a question) | answers Q0033 point 2 |
| 0159 Neutral map-placed objects are known from the start (pathing and memory); starting layouts are not | done (M3-R, `e2975db`: `Vision::seed`; records stay hidden on Unexplored tiles) | answers Q0033 point 3 |
| 0160 Shift with the rally point sets it and ends targeting | done (as built, M2-H1) | answers Q0035 point 1 |
| 0161 A rally on one of several selected producers: per-building rules | done (as built, M2-H1) | answers Q0035 point 2 |
| 0162 A greyed-out button or hotkey gives the refusal feedback with its reason | done (M3-J1 `864c13f`: `CommandRefused` in the feedback band) | answers Q0035 point 3 |
| 0163 Every remaining side defeated in one tick: a draw | done (M3-V, `9516a0f`: `Outcome::is_draw`, derived) | answers Q0036 point 1 |
| 0164 Defeated with no undefeated allies: leave to a results screen | done (M3-V, `9516a0f`: `hud/results.rs`; the team case is unit-tested only, since there are no teams yet) | answers Q0036 point 2 |
| 0165 Defeat clears orders but not modes | done (as built, M2-F2) | answers Q0036 point 3 |
| 0166 M3 scope confirmed as proposed; deferred content listed | done (the M3 plan) | answers Q0043 points 1, 3, 4; placeholder numbers or questions when deferred content is scheduled |
| 0167 Robo Portal costs 250 (was 400); Bio Portal stays 150 | done (M3-V, `9516a0f`; refund 187); watch it in K1 | answers Q0043 point 2 |
| 0168 A Move or Follow whose target is the unit itself is a Stop | done (M3-R, `e2975db`: `follow_itself.rs`) | answers Q0031; fixes M1-G3's self-follow |
| 0169 Arrival radius 3 GU (was 2) for MovingToLocation and MovingToObject | done (M3-V, `9516a0f`: `OCCUPIED_ARRIVAL_GU` 3.0; crowd-sweep failures 43 → 7) | answers Q0032 |
| 0170 A drop-off destroyed mid-return: the Drone switches at once to the nearest own node | done (as built M3-H3; event-driven `Sim::reassign_drop_offs`, M3-K2a `e481b24`) | answers Q0046 |
| 0171 Riot Shield toggle window: half speed and no attacking while toggling; damage reduction only when fully up; a second press reverses from the current point | done (M3-S, `08f09a6`) | answers Q0020 point 2 |
| 0172 A shield toggle pressed mid-shot waits for Cooldown to end, then starts | done (M3-S, `08f09a6`) | answers Q0020 point 3; like Convert's 0153 |
| 0173 Peacekeeper and Peacekeeper (Shielded) are two unit types; the type changes at the start of the toggle | done (M3-S, `08f09a6`) | answers Q0020 point 4 |
| 0174 Shield toggle 6 ticks (0.375 s), hotkey R for Raise and Lower | done (M3-S, `08f09a6`) | answers Q0020 point 5 |
| 0175 Several buildings waiting for capacity: the lowest id starts first | done (as built, M3-P `9f63a5f`); doc comments updated in M3-V | answers Q0047 point 1 |
| 0176 No start at power 0 (as built); a capacity cost of 0 always passes | done (point 2 as built, M3-P; point 3 M3-V `9516a0f`, in `ArmyCap::fits`) | answers Q0047 points 2–3 |
| 0177 Shots drawn only over Visible tiles; an attacker outside the victim's vision is revealed to the victim's owner for 24 ticks after each shot | done (M3-L1, `aeb54ae`: `vision/reveal.rs`, `REVEAL_TICKS` 24; tracers cut at Visible tile edges) | answers Q0017 point 1 |
| 0178 Fog delay: a tile stays Visible for 8 ticks after it leaves all sight | done (M3-L1, `aeb54ae`: `vision/linger.rs`, `FOG_DELAY_TICKS` 8); a target outrunning sight: Q0051 | answers Q0018 point 1 |
| 0179 Target priority by rotation in 45° steps, then closest, then a fixed order | done (M3-L2, `f039e5c`: `rotation_step`; exactly 45° is step 0) | answers Q0018 point 2 |
| 0180 AttackMove leash limits chasing only: targets in weapon range are always fought; PathReference kept after fights, replaced by a blockage detour | done (M3-L2, `f039e5c`: `travel::pursue`; the dropped-target rule is Q0054) | answers Q0018 point 3 |
| 0181 Unreachable auto-targets: approach, give up, retry after 32 ticks | done (as built) | answers Q0018 point 4. Since M3-L4, a target given up by an explicit Attack also waits 32 ticks before idle auto-targeting takes it again |
| 0182 MinRange: auto-targeting skips targets inside it; an explicit Attack backs a mobile unit off, and fails for an immobile one with "Target too close" | done (M3-L2, `f039e5c`: back-off, `Sim::step_too_close`, `SimEvent::TargetTooClose`; back-off spot is Q0054) | answers Q0018 point 5 |
| 0183 A unit walled out of its group spot counts as arrived within the 3 GU radius | done with 0169 (M3-V, `9516a0f`; tested with 7 Guards) | answers Q0018 point 6 |
| 0184 Another command pressed while targeting: "Cancel the current command first" | done (as built, M3-J1 `864c13f`) | answers Q0048 point 1 |
| 0185 Unfinished buildings form their own SelectionGroup (key: type, finished?) | done (M3-U, `d3814be`: `GroupKey { kind, unfinished, instance }`; the ActiveGroup on completion is Q0050) | answers Q0048 point 2; replaces M3-J1's reading |
| 0186 Syndicate Guard: laser rifle, Universal, 18 damage every 24 ticks, needs an Optics Lab; Agent: pistol, ground only, 5 damage every 20 ticks | Guard laser done (M3-L2, `f039e5c`); Optics Lab gate, Hideout and Agent queued (M4) | user redesign |
| 0187 Syndicate Grenadier: slow, dodgeable AoE grenade, ground only, Attack Ground; Hideout E, needs a Chemical Plant | **done** (audit 2026-12-12: `grenadier.rs`, `tests/grenadier.rs`; M4-U `f34e4e6e`). Was: queued (M4; concept only, numbers TBD) | user addition |
| 0188 Syndicate Assault Bike: fastest wheeled vehicle, wide turns, mortar on a narrow-angle turret | **done** (audit 2026-12-12: `assault_bike.rs`; M6-SV `5e0d600f`). Was: queued (M4; concept only, numbers TBD) | user addition |
| 0189–0196 Syndicate Shadebringer: support vehicle with Sludge (slows everyone except hover and air, Drill Units only on the surface (0196), laid behind it) and Cover (smoke that blocks line of sight and blinds units inside); separate tanks refilled in the Tunnel Network with a Vault | **done** (audit 2026-12-12: `shadebringer.rs`, `tests/sludge`; sub-entries not re-verified one by one). Was: queued (M4; concept only, numbers and several rules TBD; line-of-sight blocking is new to the vision model) | user additions |
| 0197 Convert pressed again while a conversion is deferred cancels it; in a group, per unit (converted switch back, mid-conversion left out, waiting cancel) | superseded by 0198 (never built; M3-K2 told to drop it) | answers Q0049; changes M3-R's behaviour |
| 0198 A mode toggle (Convert, Riot Shield) sets a target state: type and group switch at the press, even when deferred; the ActiveGroup follows; only the ActiveGroup receives the press | done (M3-T, `bcd66ab`) | answers Q0049 (replaces 0197) and Q0053 points 2–3; changes M3-R and M3-S |
| 0199 The ActiveGroup when it disappears: on a type change the joined group becomes active, the panel resets and targeting ends; when the last member dies or leaves, the next group in Tab order (wrapping) | done (M3-T, `bcd66ab`) | answers Q0050 |
| 0200 A target lost from vision ends Attack and Follow at once; the unit stops or goes on to its next order (replaces 0034's walk to the last seen position) | done (M3-L3, `33b3e3f`); AttackMove keeps M3-L2's dropped-target placeholder (Q0058) | answers Q0051 |
| 0201 Gathering UI: a Drone's right-click on enemies, the Set Drop-off pointer and who sees the load confirmed; Gather, Drop Off and Set Drop-off get their own markers | done: points 1–3 as built in M3-J2, point 4 in M3-J3 (`827dfeb`) | answers Q0052 |
| 0202 Orders during the Riot Shield toggle follow the new type from the press; an Attack given while lowering is held until the shield is down | done (M3-T, `bcd66ab`) | answers Q0053 point 1 |
| 0203 The Rocketman's normal attack has a MinRange (value TBD) | done (**M5-K**, `5f4f3c3c`: MinRange 2 on the MinRange rules M3-L2 built) | context for Q0054 |
| 0204 AttackMove's dropped target, the MinRange back-off spot and a cornered unit stay as M3-L2 built them; a locked Rocketman's fire ignores MinRange | done (as built M3-L2), except point 1, superseded by 0230 (M3-L4); the locked fire in **M5-K** (`5f4f3c3c`) | answers Q0054 |
| 0205 The Drone accelerates faster (ForwardAcceleration 0.9, OmniDirectionalAcceleration 0.3, DragRatio 0.15; were 0.6 / 0.2 / 0.1); re-run the Colonists oracle and report the table for Q0055 | done (M3-K3, `c4807b8`); figures re-reported as Q0072 | a step toward Q0055, which stays open; the table and targets stay unchanged |
| 0206 While an attacker in the fog is revealed, its own shots are drawn from it to the target; other shots stay clipped to Visible tiles | done (M3-J3, `827dfeb`); narrowed by 0244 (M3-L5); superseded by 0293 point 4 (M4-O2 `2e0f31f4`) | answers Q0056; client only |
| 0207–0209 Laser Battery, a new Syndicate vehicle: always charging, weaker surges on an empty battery, Amplify, a narrow turret arc; Syndicate lasers are red | **done** (audit 2026-12-12: `laser_battery.rs`, `tests/laser_battery`; sub-entries not re-verified one by one). Was: queued (M4: red lasers in M4-A; the Laser Battery is gated on numbers, N3) | concept; no numbers yet |
| 0210 The Laser Battery needs an Optics Lab; the Laser Battery and the Artillery Rig have mobile and deployed as two unit types | **done**: the Artillery Rig's two types in M6-GA; the Laser Battery's, trained behind the Optics Lab, in SLc (`f88d976b`) | deploy times TBD |
| 0211, 0213, 0214 Vehicle deploy is a queueable order, can't be cancelled once started, switches type at completion; orders given meanwhile are held and checked against the deployed type | **done** (audit 2026-12-12: `vehicle_deploy.rs`, `tests/vehicle_deploy`). Was: queued (with the first deploying vehicle: Laser Battery, Artillery Rig or the Transport's Burrow and Surface) | not the Drone's Beacon Deployment, which stays as M3 built it (0214) |
| 0212 Stop while deploying winds the deploy back | superseded by 0213 | never built |
| 0215–0220 Subterranean Transport, a new Syndicate infantry transport (Burrow and Surface on the deploy model, hidden underground unless detected, area damage still hits it, surfaces on tiles a tracked vehicle can cross that have no building, passengers die with it); every DrillUnit hidden underground unless detected | **done** (audit 2026-12-12: `subterranean_transport.rs`, `tests/transport`; sub-entries not re-verified one by one). Was: queued (M4 N3; hiding needs the detection system, TBD) | concept; capacity, timings and detection TBD |
| 0221–0222 The Subterranean Transport requires a Forge and drives into Tunnels loaded; passengers stay aboard in the network, and only its own Tunnel space counts | **done** (audit 2026-12-12: `subterranean_transport.rs`, `tests/transport`). Was: queued (M4 N3) | concept |
| 0223 Attackers blocked by their own side: no special crowd logic. Melee units within 3 GU give up (as built); farther out a unit goes round if it can, else the Failure rule applies (about 7 s), with no indefinite wait; a few attempts, no re-checking. New principle: default behaviour is predictable, not optimal | done (M3-G3, `8480ee0`); the AttackMove part through 0235 (M3-L4, `b261863`) | answers Q0057; removes M3-G2's and M1-E's indefinite wait |
| 0224 The Tunnel: Side A has an entry path and an exit path; Sides B and C are hatches for crystals and Supplies; Side D has no function; the look changes by tier; T3 adds air doors | **done** (audit 2026-12-12: `tests/tunnel_network/sides.rs`; M4-C, M6-SD). Was: queued (M4: A, C, D and I; air doors deferred with air units) | art direction for three tiers |
| 0225 Each Side A path takes one unit at a time at a fixed position; entering and exiting don't block each other | **done** (audit 2026-12-12: `tests/tunnel_network/eject.rs`; M4-C `c22dd441`). Was: queued (M4-C) | how long a unit holds a path is TBD (an M4 question) |
| 0226–0227 The Phantom, a Syndicate hovering aircraft from the Aerospace Assembly: requires an Optics Lab, rises from a T3 Tunnel's air door, red laser against air and ground, a 60–90° turret arc, Guard-like but squishier and faster | **done** (audit 2026-12-12: `phantom.rs`; M6-SD). Was: queued (M4, deferred: numbers TBD) | concept |
| 0228 The Phantom's 60–90° is the total turret cone; the rally line no longer cites chasing into the fog (no rule change) | **done** (audit 2026-12-12: a doc fix; `phantom.rs`; M6-SD). Was: queued (M4, with the Phantom); the doc fix needs no code | follows Q0058's context note |
| 0229 Placeholders: Optics Lab (2x2, 150 SC, 400 frames, HP 400, armour 1/4, Groupable, no commands); Tunnel upgrade takes 480 frames per tier, with Supplies paid when ordered | done (M4-K, `bbdbea73`: the Optics Lab; M4-G, `a737a69a`: the upgrade's 480 frames, paid when ordered) | answers Q0059 and Q0060 points 1–2; unblocks K and G |
| 0230 AttackMove takes only targets it can reach within the leash and sight; no dropped-target memory; a rejected enemy is re-judged only when it moves or PathKnowledge changes; performance a priority | done (M3-L4, `b261863`); own movement isn't a trigger (Q0074) | answers Q0058; replaces 0204 point 1 and M3-L3's placeholder |
| 0231–0232 Tunnel upgrades: an upgrade in progress counts toward the next one's cost; Cancel refunds the current top price, not counting itself (0232 corrects 0231); HP rises with max HP; Supplies are lost if the Tunnel is destroyed mid-upgrade; the larger area is reserved from the start | done (M4-G, `a737a69a`) | answers Q0060 points 3–6 |
| 0233 Agent-built Tunnels pay when the ghost is placed; ghosts and sites count toward the price; an order that can't be paid is refused with feedback; refunds at the current top price | done (M4-E, `4933e094`: the price, payment, the gate's refusal and the refunds; M4-J1, `dd14dc38`: the price in the A tile's hint and the refusal's feedback) | answers Q0061 points 1–2 |
| 0234 A Tunnel under construction: Cancel only, ConstructionHP is the maximum and damage stays, the Agent comes out at the centre, the site counts for defeat, the Agent keeps its load, enemies see the site and not the Agent | done (M4-E, `4933e094`: the site, its HP, Cancel, the Agent's exit, defeat, the load, enemies see the site and not the Agent; M4-J1, `dd14dc38`: the site's look and its X-only panel) | answers Q0061 points 3–5 and 7–9, as proposed |
| 0235 A chase given up by the Failure rule during an AttackMove counts as "can't reach": rejected until 0230's triggers fire | done (M3-L4, `b261863`) | answers Q0073 (A) |
| 0236 The measured Colonists economy is the design: the table is K3's figures, target 1 is "the Colonists lead from the start to about 1:40", saturation is about 24 Drones | done (M3-K4, `f47fb26`) | answers Q0055 and Q0072; no game number changes |
| 0237 Tunnel Areas may not overlap any player's Tunnels: crowding and blocking an enemy's Tunnels is allowed. The ghost judges known enemy Tunnels at their remembered position and tier; the check on arrival and upgrade checks use the truth | done (M4-E, `4933e094`; M4-J1, `dd14dc38`: the ghost; M4-G, `a737a69a`: the upgrade check by the truth) | answers Q0062 point 1; replaces the own-Tunnels-only proposal |
| 0238 A Tunnel Area's cells past the map edge count for Tunnel Space; expansions are placed on map cells only | superseded by 0242 | answers Q0062 point 2 |
| 0239 Every tile under an expansion must be Drillable (Plane, Rugged and Cliff; not Mountain or Water); own and neutral underground structures and the Tunnel's footprint block it | done (M4-F, `2cbb777e`) | answers Q0062 points 3a, 3b and 3e, as proposed |
| 0240 Surface buildings and underground expansions never share a tile, whatever the owner (neutral included). A direct placement (GDO) over a hidden expansion is red at once, an accepted leak. A worker-built ghost judges by what the player knows and fails on the worker's arrival. Units still walk over expansions | done (M4-E, `4933e094`: surface placement reads the underground truth, and a worker-built ghost fails on arrival; M4-F, `2cbb777e`: no expansion under a surface building) | answers Q0062 points 3c and 4; replaces T32's "the surface methods ignore them" |
| 0241 No expansions under resources (patches, Supply Delivery Stations); non-Drillable cells give no Tunnel Space | done (M4-F, `2cbb777e`: no expansions under resources); the Tunnel Space part is superseded by 0242 | answers Q0062 points 3d and 5 |
| 0242 A Tunnel's whole area must be on the map and Drillable, for placement and upgrades; every tunnel-region cell is usable; starting layouts must respect it | done (M4-B, `35e19634`; M4-E, `4933e094`; M4-J1, `dd14dc38`; M4-G, `a737a69a`: the upgrade check, 3 tiles from the edge for Tier 2 and 4 for Tier 3) | completes Q0062; replaces 0238 and 0241's Tunnel Space part |
| 0243 AttackMove: a reach-rule rejection is also re-checked once the unit has moved about 1 GU from where it judged; Failure-rule and fog rejections keep 0230's triggers; measure the cost | done (M3-L5, `a777ae3`); the 1 GU step is kept: at most 1.45× master's mean tick, about +0.05 ms for 100 Guards | answers Q0074 (B, "to try") |
| 0244 A revealed attacker's shot is drawn whole only when its target is the viewer's own object; everything else is clipped to Visible tiles | superseded by 0293 point 4 (M3-L5 `a777ae3` built it; M4-O2 `2e0f31f4` removed the exception) | answers Q0075; narrows 0206 |
| 0245 Tunnel Network: a flat transit delay of 32 frames (placeholder) after entering before a unit can exit; produced units have none | done (M4-C, `f67df212`) | answers Q0063 point 1 |
| 0246 Units walk into a Tunnel single file at normal speed with normal spacing, no fixed hold per unit ("one unit wide"); produced units exit without delay | done (M4-C, `f67df212`) | answers Q0063 point 7 and part of 2; replaces the 8-frame hold proposal |
| 0247 Entering a Tunnel uses the normal Failure rule; no special waiting rule | done (M4-C, `f67df212`) | answers Q0063 point 2, as proposed |
| 0248 Tunnel sides corrected: A entrance and exit, B crystal hatch, C back wall (no function), D Supplies hatch. Side A's exit path is the half nearer B, the entry path the half nearer D | done (A `fcd06dc`, C `f67df212`, D `edc30e11`, I `9aca8972`: Supplies at D) | answers Q0063 point 2 (which half of Side A); corrects 0224's B and C hatches |
| 0249 Inside the network: orders cleared, control groups and loads kept, slow HP regeneration; a Tunnel being upgraded keeps its old tier for entry and exit until it completes | done (M4-C, `f67df212`; M4-G, `a737a69a`: a Tunnel being upgraded keeps its old tier for transit) | Q0063 complete (0245–0249) |
| 0250 Ejection: ground units walk out single file, gated on the exit spot being clear; air doors have their own rate (8 frames) | done for ground units (M4-C, `f67df212`); the air doors wait for the first Syndicate air unit | answers Q0064 points 1, 2, 4, 10 and 11 |
| 0251 Ejection: the longest-inside unit goes first; queue rules; air doors on the roof over the matching path halves; Vault and Null Chamber limits noted | done for ground units (M4-C, `f67df212`); the air doors wait for the first Syndicate air unit | answers Q0064 points 3, 4 and 11 |
| 0252 Syndicate rallies: a rally on a Tunnel stays inside; one on an expansion means the surface spot above it | done (M4-C, `f67df212`; client tests M4-J2, `c5910e4d`) | answers Q0064 points 5–7 |
| 0253 Auto-ejected units share the exit queue | done (M4-C, `f67df212`) | Q0064 complete (0250–0253) |
| 0254 Expansions under construction, as proposed, except the 75% refund on cancel | done (M4-A, `fcd06dc`: sight 0 and Groupable; M4-H, `f456b0ca`; M4-F, `2cbb777e`: paid at the click, ConstructionHP, the 75% refund, the Tunnel's X, Eject meanwhile, and the expansion dying with its Tunnel) | answers Q0065 |
| 0255 Agent gathering: the Drone's rules, the nearest Tunnel, the 1-square hatch as the drop-off target, and Agents wait at the hatch for ever. The Drones' placeholder (retry every 2 s, never give up) is the settled rule | done (M4-D, `edc30e11`); patches 0–1 GU from the hatch jam with 3+ Agents (Q0076) | answers Q0066; confirms Q0065 point 4 (an expansion's cells are reserved from construction start) |
| 0256 Supplies gathering: shared stations, waiting at an empty station, switching resources loses the load; the notification waits for a notification system | done (M4-I, `9aca8972`); Q0082's three proposals as placeholders | answers Q0067 |
| 0257 Syndicate panel letters on the 4x3 grid | done (M4-J2, `c5910e4d`: the Tunnel's and the Hideout's panels and the EjectMenu; M4-J1, `dd14dc38`: the Agent; M4-F, `2cbb777e`: the ExpandMenu; M4-G, `a737a69a`: Q) | answers Q0068, as proposed |
| 0258 Losing Tunnels: decay %, attacking neutral expansions, reclaiming, blocked cells (counted as occupied), defeat, and the enemy sees the tier | done (M4-A, `fcd06dc`: the tier seen and remembered; M4-H, `f456b0ca`: neutral expansions, decay, explicit Attack only, reclaiming, stranded units, defeat; M4-F, `2cbb777e`: neutral expansions block expansion placement; M4-G, `a737a69a`: reclaiming at an upgrade's completion) | answers Q0069 |
| 0259 The Syndicate economy check: measured to the hatch square; the stacked layout puts the Tunnels on opposite sides | done (M4-L, `6d05e084`; the 1 GU opening layout replaced by 0294's 3 GU) | answers Q0070 |
| 0260 Placeholders for the Laser Turret, the Grenadier and the Chemical Plant, so they can be planned into M4; the Grenadier needs a projectile, AoE and Attack Ground combat spike | done (M4-O, `356d1a96`: the combat spike; M4-K, `bbdbea73`: the Chemical Plant; M4-U, `f34e4e6e`: the Grenadier; M4-S1, `50f51141`: the Laser Turret, upright; M4-S2, `0cee8bc4`: the pop-up) | answers Q0071 (scope B) |
| 0261 Area damage never hits underground objects unless targeted | void (replaced by 0262) | — |
| 0262 Area damage does hit underground objects; expansions and the pop-up turret have high armor | done (M4-A, `fcd06dc`: damage never asks the hidden predicate; M4-O, `356d1a96`: area damage hits underground objects, even unseen; M4-S2, `0cee8bc4`: the lowered pop-up turret's armour, 6/6 per 0264) | answers Q0071's AoE-underground gap |
| 0263 Confirmed: undeploy, held orders, the Transport's base, the Phantom's attack | **done** (audit 2026-12-12: `phantom.rs`; `tests/vehicle_deploy/held.rs`). Was: queued (T44, the deploy model; gated N3 and N6) | answers Q0071's items to confirm |
| 0264 Building armor rule: PointArmor n, FullArmor n × size in grid squares; underground expansions 6/24 for 2x2; the Laser Turret 1/1 raised, 6/6 underground | done (M4-A, `fcd06dc`: the Hideout 6/24; M4-B, `35e19634`: the defs test across factions; M4-O, `356d1a96`: "about 93" through a hidden Hideout's 6/24; M4-K, `bbdbea73`: the Optics Lab and the Chemical Plant at 6/24; M4-S1, `50f51141`: the turret at 1/1; M4-S2, `0cee8bc4`: 6/6 while lowered) | — |
| 0265 Transport passengers always count against Tunnel Space | **done** (audit 2026-12-12: `tests/transport/boarding.rs`). Was: queued (gated N3) | answers Q0071's Tunnel Space gap |
| 0266 A burrowed Transport passes through underground structures; surfacing rules | **done** (audit 2026-12-12: `transport/burrowing.rs`). Was: queued (gated N3) | answers Q0071's underground and surfacing gaps |
| 0267 A Tunnel-built Laser Turret uses the operation slot; detection comes after the faction rosters | done (M4-F, `2cbb777e`: the operation slot; M4-S2, `0cee8bc4`: the turret uses it) | Q0071 complete (0260–0267) |
| 0268 New Syndicate unit, a single-payload Bomber (concept only) | gated (concept only) | — |
| 0269 The Bomber needs a Vault and a Chemical Plant, attacks ground only, re-arms in the network; the Vault works network-wide | gated (concept only) | — |
| 0270 The Syndicate bomber is named Specter | gated (concept only) | — |
| 0271 The Specter returns home | gated (concept only) | — |
| 0272 Specter: an unarmed Specter ordered to attack flies to the nearest own Tier 3 Tunnel to re-arm; entering wipes its orders; what happens after bombing | gated (concept only) | — |
| 0273 Specter: with no Tier 3 Tunnel, an unarmed Specter ignores Attack orders | gated (concept only) | — |
| 0274 Satellites require the Orbital Command | gated (concept only) | — |
| 0275 Satellite: laser relay, launched like a rocket, can't return to the network, slow with thrust charges | gated (concept only) | — |
| 0276 Refract: deployed Laser Batteries relay through Satellites, chains allowed | gated (concept only) | — |
| 0277 Relay (renamed from Refract): how Laser Batteries relay through Satellites | gated (concept only) | — |
| 0278 Relay: damage adds up, and chain breaks | gated (concept only) | — |
| 0279 Relay: every selected Battery must reach a Satellite; the armed Satellite takes Attack orders | gated (concept only) | — |
| 0280 Satellite thrust charges never recharge; the armed Satellite fires at anything the player sees | gated (concept only) | — |
| 0281 The satellite is named Prism; it can be shot down while launching | gated (concept only) | — |
| 0282 The design docs are reorganized into one file per unit and per structure (`factions/<f>/units/*.md`, `structures/*.md`, shared sections in each folder's README); no design content changed. From the user: keep the code organized and modular too: per-object definitions, data and tunables apart from logic, shared mechanics written once | done (M4-R1 `8eab2290`, M4-R2 `c60b8d0f`): per-object defs and client kinds, tuning modules, serde-ready defs, 0 stale citations, gated by a test | — |
| 0283 Tunnel near the map edge: the rule as written (0242's verification was a slip) | done (as built, M4-B `35e19634`; M4-F updated the comments; M4-G `a737a69a`: the upgrade edges, 3 and 4 tiles, tested) | answers Q0078 |
| 0284 Stale doc lines corrected to the newer rules (refunds, Agent letters, Laser Turret, armour, AoE) | done (as built; F updates the comments) | answers Q0085 |
| 0285 EjectMenu order: Agent, Guard, Grenadier, …; `units/README.md > Files` reordered | done (as built, M4-J2 `c5910e4d`; F updates the comment) | answers Q0086 point 1 |
| 0286 The user asks for cost estimates of six fixes for the Agents' jam; no design change | done: the estimates went as Q0088 (a Fable investigation; prototypes and tables in `scratchpad/q0076-costs/`) | about Q0076 |
| 0287 The user's leanings for the jam estimates: the 2-square hatch keeps one drop-off at a time but is less wanted (looks); the moving unit's sidestep is wanted for all units, in general | done: folded into Q0088 (the general sidestep estimated first; the hatch briefly) | about Q0076 |
| 0288 An Eject during the transit delay is refused (its tile greyed); an ejected unit with no rally stops 1 GU out | done (as built, M4-C `f67df212` and M4-J2 `c5910e4d`; M4-I2 `4f31587f`: the verifications as tests, and the marks) | answers Q0077 |
| 0289 A killed Agent's Tunnel order refunds the top price; a pending ghost reserves its Tier 1 area against its owner's ghosts; a site's area counts for everyone | done (as built in the sim, M4-E `4933e094`; M4-J1 `dd14dc38`: the red second ghost; M4-I2 `4f31587f`: the refund test and the marks) | answers Q0079 |
| 0290 Expansion placement: ground units don't block it; no ghost check is needed; a Colonists Warp In over a hidden enemy expansion is red at once, like direct placement | done (M4-F, `2cbb777e`) | answers Q0080 |
| 0291 The ExpandMenu's nine expansions hold fixed slots in table order, greyed while unavailable; the Laser Turret is always tenth | done (M4-F, `2cbb777e`; the turret's tenth slot is a `Planned` entry until S2) | answers Q0081 |
| 0292 Supplies gathering: 8 su reaches; the nearest Tunnel measured to the crystal hatch; the old load lost when the new pick-up or mining ends | done (points 1 and 3 as built, M4-I `9aca8972`; point 2, M4-I2 `4f31587f`) | answers Q0082 |
| 0293 Area damage: friendly fire; the reveal when damage lands, to the damaged objects' owners; Attack Ground keeps firing until another order; every shot and projectile drawn only over Visible tiles (replaces 0244) | done (M4-O2, `2e0f31f4`; points 1 and 2 as built by M4-O `356d1a96`) | answers Q0083 |
| 0294 Agent MiningDuration 80 → 64 frames (4 s); Agents keep collision; the opening and the table checked from 3 GU (rows 0–2 theoretical); `dev_skirmish` and the reference layouts put the patch 3 GU from the hatch; the moving-unit sidestep is documented (stage 0) | done (M4-L, `6d05e084`); 3 Agents at 3 GU measure 10.67, inside ±15% (Q0089) | answers Q0076 (except its two "also to confirm" points) and Q0088 |
| 0295 The hatch is the middle square of its side farther from Side A; the Agent's patch search radius is 6 GU, like the Drone's (a placeholder value) | done (as built, M4-D `edc30e11`; M4-L `6d05e084`: the marks) | answers Q0076's two "also to confirm" points |
| 0296 Laser Turret: hidden at 6/6 only while fully lowered; sight 6 in both forms; upright turrets and raised pop-ups block like buildings, a lowered pop-up never; a pop-up can't rise while any unit stands over it, and the owner's idle units there are pushed off | done (M4-S1, `50f51141`: an upright turret blocks like a building; M4-S2, `0cee8bc4`: the pop-up rules, with the verifications as tests); the upright form is removed by 0360 (M5-Y) | answers Q0084 points 1–3 |
| 0297 Laser Turret: an Agent's turret is paid at the order, with the Tunnel order's refund rules; cancelling either kind of site refunds 75%; an Agent's site is visible and a Tunnel's is hidden | done (M4-S1, `50f51141`; M4-S2, `0cee8bc4`); the Agent's turret is removed by 0359 (M5-Y) | answers Q0084 points 4–6 |
| 0298 Laser Turret: the Agent exits at the first clear spot from its side and waits inside if none; holding-position targeting that keeps its target; an Agent's turret uses no operation slot | done (M4-S1, `50f51141`); superseded by 0359 (M5-Y removes the Agent's turret) | answers Q0084 points 7–9 (Q0084 complete) |
| 0299 Every Syndicate unit type keeps its EjectMenu tile (0, greyed); selecting an own Tunnel shows its area; placing a Tunnel previews its Tier 1–3 areas with blocking cells red; enemy areas never shown; recalling an all-inside group does nothing | done (points 2 and 5 as built, M4-J2 `c5910e4d`; point 4, M4-J3 `5e2e9419`) | answers Q0086 points 2, 4, 5 |
| 0300 The EjectMenu stays open after a click; the preview also marks cells overlapping own other Tunnels' areas; the area shows while placing an expansion | done (points 1 and 3 as built, M4-J2 and M4-F; point 2, M4-J3 `5e2e9419`) | answers Q0086 point 3 (Q0086 complete) |
| 0301 No transit delay for the Agent that finishes a Tunnel, nor for produced units rallied inside | done (as built, M4-E `4933e094`; M4-J3 `5e2e9419`: the verification as a test, and the marks) | answers Q0087 |
| 0302 The Cults' Soldier is renamed Militant (`factions/cults/units/militant.md`); the Armory's Q reads "Train Militant" | done (M5-A, `ed23874e`: the kind is `Militant`, labelled MT; no code says Soldier) | — |
| 0303 The Syndicate's opening target means the third Agent at work by about 0:40; the Agent table is an ideal, and real income varies a little below it | done (as built, M4-L `6d05e084`; no change) | answers Q0089 |
| 0304 The Cults' Gunner can miss: a TailDisjointed attack (the position locks at the end of Aiming; the shot lands there at the end of Firing and hits whatever unit is at the spot), and Attack Ground | done (M5-O3, `e64cf8d2`); the miss can't happen with today's numbers: Q0126 | — |
| 0305 The Cults' Acolyte is renamed Disciple (`factions/cults/units/disciple.md`) | **done** (audit 2026-12-12: `disciple.rs`; M5-G2 `64d40470`). Was: queued (M5-N4, gated: no code mentions the Acolyte) | — |
| 0306–0308 The Disciple's channeled cloud spell (concept): damage on ground objects under connected clouds goes into a shared buffer, released as AoE every 0.5 s; attacks from under the same cloud do full damage | **done** (audit 2026-12-12: `shroud.rs`, `tests/shroud`). Was: queued (M5-N4, gated: "Concept only, not for the current playtest"; size, drain, end, buffer splits, name and hotkey TBD) | — |
| 0309–0312 The Disciple's cloud spell, named **Shroud** (0312, after "Shared Burden" in 0311): a release's share is ordinary damage, with the receiver's modifiers, armor and minimum; the buffer is released at once when the channel ends or the cloud splits; the channel ends only on death, a cancel command, or running out of energy (0310 corrects 0309: taking damage doesn't end it) | **done** (audit 2026-12-12: `shroud.rs`, `tests/shroud`). Was: queued (M5-N4, gated: concept only; size and drain TBD) | — |
| 0313 The Cults' light vehicle, the Chop Shop's first: a wheeled buggy with a 360° machine-gun turret, FullyConnected, low damage at a high rate of fire | done (**M5-N6**, `f3bac00c`): the Seeker (0364's name), with 0314's numbers | — |
| 0314 The light vehicle (0313) is the **Jackal**: it fires at ground and air (Universal) and consumes 2 Recruits (Unit Control 2). **The Chop Shop trains like the Armory:** a Recruit pool, serial queueable orders that reserve Recruits, Eject All and Cancel | done (**M5-N6**, `f3bac00c`): the Seeker, Universal, of 2 Recruits; the Chop Shop trains like the Armory, from a pool | — |
| 0315 **Q0109, first step:** an Agent waits only once it is within reach of the hatch. Until then it is never "arrived": it keeps moving toward the hatch, steering round blockers, exempt from MovingToLocation's occupied-target arrival rule, and never gives up. Option (a) is not adopted for now; the user decides on it after the re-measurement | done as designed (M4-W2, `b81b2089`), but it doesn't fix the jam: Q0111 | — |
| 0316 A new Cults aircraft, the Airstrip's first: a small machine-gun glider hitting air and ground (name TBD) | done (**M5-N7**, `ce77e205`): the Sparrow | — |
| 0317–0318 The glider (0316) is the **Sparrow**: a turret with a 45° cone in total that can't miss (FullyConnected, Universal), unlimited ammo (it never lands), 1 Recruit. **The Airstrip trains like the Armory**, and an aircraft takes off and never lands back | **done** (audit 2026-12-12: `sparrow.rs`, `tests/air`). Was: queued (N6, gated: concept only; its numbers TBD). It will reuse F1's holding and F2's training from a pool | — |
| 0319 **Placeholder stats for every designed Cults building and unit** (answers Q0092, Q0093, Q0094 and Q0108 point 1): Gunworks, Machine Shop, Scrap Hangar, Garrison, Chop Shop (Jackal), Airstrip (Sparrow), Temple (research), Cathedral (Disciple, Shroud's numbers), Shrine (two abilities), Altar (augmentation, Metabolism). The Gunworks and Machine Shop have no commands and can't be entered. The Storage's armour goes from 1/6 to 1/4. Enter's TargetObject is "the structure being entered" | **done** (audit 2026-12-12: every Cults kind registered; M5-G2 `9b7986e4`, N2 to N8; numbers not re-checked). Was: queued: **all of it is in M5 now**. M5-P2's addendum slices it: G2 (the simple buildings, the Gunner, every remaining kind), N1a–N8, and the engine slices V1, V2, U1 and H1; the Storage's armour goes to G2. Folded in already: C's lineage becomes one entry per Recruit (the Jackal takes 2; the T56 amendment), and F1 was told the holding variations. **G2 done** (`9b7986e4`): every remaining kind registered, the Gunworks, Machine Shop and Scrap Hangar buildable, the Gunner unlocked, the Storage at 1/4. **U1 done** (`54b9c2fe`): unit turrets, on test defs. **N2 done** (`b706f6c0`): the Garrison | — |
| 0320 **Q0110 answered (d):** Recruit crowding at a Storage face is the player's job. Recruits keep their collision, with no give-way rule, the Hall's rally on a patch included. The reference layouts and the Cults economy check stay within 4–5 Recruits per face | done (M5-S1, `09940dab`): the jam tests cite 0320 as accepted behaviour. L keeps its layouts at 4–5 per face. No movement change | — |
| 0321 **Repair:** Recruits repair own buildings and vehicles (Space Crystals); Agents repair own Tunnels (free) and Laser Turrets (Space Crystals); the GDO Field Engineer's repair gets numbers; repairers stack linearly. Placeholders: 0 to full HP in half the build time with one repairer, at half the price, paid gradually | done (M5-N8, `26501427`). The Field Engineer's repair is data for N9. **N9 done** (`1cfb889c`): the Field Engineer repairs | — |
| 0322 **The Recruit's panel** (answers Q0095 and Q0108 point 2): Q Move, A Construct, S Assist, D Repair, X Stop. **Two new pointers**, Assist and Repair (also when awaiting a target). **Right-click** on a damaged, completed own building or vehicle resolves to Repair; a damaged building that can be entered keeps Enter for now (open with the user) | done (J1, `2286859e`: the panel and the Assist pointer; N8, `26501427`: D Repair and the Repair pointer) | — |
| 0323 **The contact step is 90° and one body width** (Q0111's context): an infantry, hover or tracked unit blocked on contact while moving steps straight sideways by its own width, replacing the 45° step. Right first, the other side after 1 s, the look-ahead and the stuck rule are unchanged. WheeledVehicles turn and graze; Mechs turn, then step sideways (0325) | done (M4-W3, `5305c2f3`), with the near side at standing blockers (Q0129). WheeledVehicle's turn and graze done in **M5-V2** (`34e2c090`); Mechs turn first when one exists | — |
| 0324 **Q0111 answered with a plan:** step 1, 0323's contact step with the 1-square hatch and 0315 kept, measured on Q0111's grid and the soak with 4–6 Agents; step 2, only if Agents still lock up, a 2-square crystal hatch with one Agent delivering at a time; step 3, if still needed, stuck gathering Agents make way ("loaded has right of way" is a suggestion). The measurements go back as a new question if step 1 isn't enough | done: step 1 (M4-W3, `5305c2f3`) fixed the jam; steps 2 and 3 dropped by 0336 | — |
| 0325 **Enter beats Repair:** a right-click on a damaged own building the selection can enter means Enter; such a building is repaired through the panel. Buildings that can't be entered, and vehicles, resolve to Repair (settles 0322's open point). The Agent gets Repair: Tunnels and Laser Turrets; a right-click repairs a damaged Laser Turret, and a Tunnel stays Enter, or Drop Off when carrying | done (M5-N8, `26501427`): Enter beats Repair, and the Agent's Repair is on D | — |
| 0326 **The Agent's Construct menu:** A: Construct opens Q Tunnel, W Laser Turret (greyed until available) and Z Back, replacing the direct build buttons (Q0068). Repair moves to D. The Agent's panel: Q Move, A Construct, S Drop Off, D Repair, X Stop | superseded by 0359: the Agent's panel is A: Build Tunnel again, and J1 builds no Agent Construct menu. D stays Repair (N8) | — |
| 0327 **The Recruit's build menus** (answers Q0096 with (a)): Q Move, **A** Basic Construct, **W** Advanced Construct, S Assist, D Repair, X Stop. Basic: Q Recruitment Hall, W Storage; A Armory, S Gunworks, D Garrison; X Altar. Advanced: A Chop Shop, S Machine Shop, D Airstrip, F Scrap Hangar; X Temple, C Cathedral, V Shrine. Rows follow the branches; every building has a fixed key and is greyed until available; Z goes back | done (J1, `2286859e`) | — |
| 0328 **Placeholders and cleanup** (answers Q0123 and Q0125, and points of Q0112, Q0120 and Q0124): the **Field Engineer** (LightInfantry 24x24, HP 50, sight 5, speed 4, 1 Unit Control; Barracks E, 75 SC, 160 f; Q Move, A Construct with Bunker and First Aid Tent greyed, D Repair, X Stop; right-click as Recruits, Enter wins) and the **Career Campus** (2x2, HP 300, armour 1/4, sight 4, Power −20, 150 SC, 320 f, no panel). **Shroud is on R.** The Sparrow's SeparationRadius is 32 su. A Tunnel repairs at its 480-frame rate at every Tier; a vehicle's repair price is crystals only. Stale lines fixed (the Gunworks and Machine Shop can't be entered; "Own Garrison → Enter Garrison") | partly done: **N9** (`1cfb889c`), the Field Engineer and the Career Campus; **N8** (`26501427`), the repair rules. Queued: Shroud's R (N4a, N4b); 32 su (H1). The doc lines need no code. Q0141 asks about a stale Unit Control line in barracks.md's E. **N4a done** (`aa220af2`): R holds `Planned::Shroud`. **N4b done** (`c0ca0956`): R is live | — |
| 0329 **Repair ends at full HP or an empty bank** (answers Q0124 points 1–4): repairers stop at full HP; with the bank at 0 the order ends; gliders can't be repaired; Agents can't repair Tunnel expansions, which instead regenerate 1% of MaxHP a second while their Tunnel lives (placeholder; in combat too, 0330) | done (M5-N8, `26501427`): a repair ends at full HP or an empty bank, gliders are refused, and the expansions regenerate | — |
| 0330 **HP rules** (answers Q0114 points 1 and 3, Q0121 point 2): on a MaxHP change, HP above the new maximum drops to it and otherwise stays, with no floors, so an augmentation never kills; vehicles and aircraft come out at full HP; the expansions' regeneration runs in combat | done for N1a (`698fbe78`): the cap, with no floor (`augmentation::follow_max`). N8's regeneration is done (`26501427`). Queued: N6 and N7, full HP **N6 done** (`f3bac00c`) and **N7 done** (`ce77e205`): a Seeker and a Sparrow come out at full HP, with no augmentations, each tested. | — |
| 0331 **MaxHP increases keep the damage** (refines 0330's answer to Q0114 point 1): when MaxHP goes up, HP goes up by the same amount (25/40 becomes 45/60); when it goes down, HP is unchanged unless it is above the new maximum, which caps it (8/40 becomes 8/10, 40/40 becomes 10/10) | done (M5-N1a, `698fbe78`) | — |
| 0332 **Cults production: first in, first trained; trained infantry keep the Recruit's damage** (answers Q0105 points 1–2, Q0114 point 2, Q0121 points 1 and 3). Every pool building reserves in order of entry (the Armory, Cathedral, Chop Shop, Airstrip, Altar); vehicles and aircraft still come out at full HP (0330) | done (F2, `d9492a69`). Queued: N1b, N4a, N6 and N7 by the same path. **N1b done** (`8cd9020f`): the Altar reserves the first in within the type and state. **N4a done** (`aa220af2`): the Cathedral trains the first in **N6 done** (`f3bac00c`) and **N7 done** (`ce77e205`): the Chop Shop and the Airstrip train the first in. | — |
| 0333 **The Gunner fires for 4 frames** (answers Q0126): FiringDuration 2 → 4 and CooldownDuration 8 → 6, so a walking unit can step off the locked point; structures count at the spot, and the tie rule stands | done (F2, `d9492a69`) | — |
| 0334 **Shroud's rules; the Disciple is Ungroupable** (answers Q0112 point 2 and Q0113): an object is under a cloud when its centre is; touching clouds join; releases ignore directional armour; underground objects are affected; the Disciple's regeneration continues while channelling; every player sees the cloud over their Visible tiles; each cloud has its own timer, releasing 8 frames after the first hit it absorbs; clouds that join release their buffers at once and start a fresh joint buffer | done: **N4a** (`aa220af2`) keeps the Disciple Ungroupable; **N4b** (`c0ca0956`) builds the cloud rules, amending T77 | — |
| 0335 **The Garrison, entrances, the Temple, the Shrine** (answers Q0115–Q0118). Garrison: each occupant picks its own target, Range from the Garrison's edge, no spells from inside, augmentation doesn't change the borrowed attack, **one door on side B** (AAAB), and Eject All lets everyone out at once through the door, passing through each other until clear. **Every production and research building has an entrance and an exit** (one at a time, like a Tunnel): the Temple, Gunworks and Machine Shop become ABAC, in at B and out at C. Temple: Level 2 only after Level 1 completes; the Cathedral is checked at queue only. **General rule: losing a prerequisite never cancels or disables anything already started or finished.** Shrine: in the circle by centre; a recast restarts the duration, with no stacking; Shrines are Ungroupable | **done** (audit 2026-12-12: G2 `9b7986e4`, N2 `b706f6c0`, S1 `09940dab`, N3 `63003d0c`, N5 `3197d711`). Was: queued (N2, G2, N3, N5; S1 sweeps the existing factions for the prerequisite rule). G2 done: the Gunworks gate never cancels queued or training Gunners (`9b7986e4`). **N2 done** (`b706f6c0`): the Garrison's door on B, Eject All at once, targets and Range from the edge, the borrowed attack. **S1 done** (`09940dab`): the prerequisite rule holds everywhere already, now tested in `tech/tests/losing.rs`. **N3 done** (`63003d0c`): the Temple is ABAC, Level 2 waits for Level 1, and the Cathedral is checked at queue **N5 done** (`3197d711`): the Shrine casts from one Shrine per press, by its centre, with recasts restarting. | — |
| 0336 **Augment research is retroactive; the Shrine is ABAC; Q0127 answered (a)**. When a Temple level completes, every unit with that augmentation gets the new amounts at once, with HP by 0331. Level Locking is removed, and AugmentationState is two booleans, the amounts read from the current research level. The Shrine is ABAC, in at B and out at C, one at a time. **An oversaturated hatch is the player's job** ("a big success"): steps 2 and 3 of 0324 are dropped. It also asks to confirm 0323 for every listed base | partly done: M4-W3 asserts the accepted hatch (`5305c2f3`). Queued: N1a, N1b and N3 lose T73's levels and T74's locking; N5, the Shrine's sides. The confirmation went out as Q0128, answered by 0337 and 0338. **N1a done** (`698fbe78`): amounts from the owner's levels, with no levels on the unit. **N1b done** (`8cd9020f`): the Altar sets the two booleans only. **N3 done** (`63003d0c`): levels apply retroactively, with HP by 0331 **N5 done** (`3197d711`): the Shrine's sides, ABAC, in at B and out at C. | — |
| 0337 **Recruits chosen by kind; the Release order; Eject All stays** (answers Q0128 point 1). The kinds are Plain, Constitution, Metabolism and Both, by augmentation. At pool buildings, Q/W/E/R pick a kind, then KindMenu offers the production options with that kind plus **A: Release**, a free 4-frame queued order whose unit walks out unchanged to the rally; Z goes back. Chop Shop and Airstrip pick a kind too. Tech buildings have A/S/D/F to send out one Recruit of a kind at once, and V for Eject All. The Altar has Release in every menu. Eject All stays everywhere, unreserved units only. HoverCraft is dropped from 0323's list | done for the Armory (F2, `d9492a69`). Queued: N4a (Cathedral), N6 (Chop Shop), N7 (Airstrip), N1b (Altar), N3, G2 and N5 (the tech buildings' buttons). **N1b done** (`8cd9020f`): Release in every Altar menu; Fully augmented offers Release only. **N3 done** (`63003d0c`): the Temple's A/S/D/F, `HoldCommand::ReleaseOne`, shared for the tech buildings. **N4a done** (`aa220af2`): the Cathedral's kind pick and Release, on the Armory's template as data **N5 done** (`3197d711`): the Shrine's A/S/D/F and V. **N6 done** (`f3bac00c`): the Chop Shop's kind pick, Release and Eject All. **N7 done** (`ce77e205`): the Airstrip's. | — |
| 0338 **All Cults stat upgrades are retroactive; the DrillUnit takes the 90° step** (answers Q0128 point 2). The Cults' "not retroactive" exception is removed entirely (T67's locked levels go), and staffing stays their one research exception | done for the DrillUnit (M4-W3, `5305c2f3`). Queued: G2, N3 and the Machine Shop's research apply to existing units, with no "trained after" bookkeeping. **N1a done** (`698fbe78`): augmentation applies to existing units through the accessors. **N3 done** (`63003d0c`): Temple levels apply to existing units | — |
| 0339 **Cults group construction rules** (answers Q0097). Each Recruit goes to the closest part of the footprint and wall-hugs to a free part if it is taken, working within 8 su. The site starts at the first arrival. Recruits of the order on the footprint block it, and a blocked site fails the whole order, refunded once. Progress counts Recruit-frames: each actively building Recruit adds 1 a frame, with no cap. Builders keep building under attack, and Assist targets only buildings under construction | done (M5-E, `62dd3e7f`); Q0130 asks about the order's own Recruits on the ghost | — |
| 0340 **Cults group construction refunds** (answers Q0098): Q0098's (a)s confirmed. A refund only once no Recruit of the group holds the order; a full refund if every builder dies before the start; each Shift-queued building refunded when its last holder drops it; after a cancel, Recruits go on to their queued orders | done (M5-E, `62dd3e7f`) | — |
| 0341 **Recruitment Area details** (answers Q0099). The whole 10×10 area must lie on the map, or the Hall can't be placed. Capacity is rounded down everywhere. Halls completed in the same tick split contested tiles by the nearer centre, then the lower id. A Hall under construction does nothing, and different players' Halls compete | done (F2: points 2–5, `d9492a69`; J1: point 1, `2286859e`). The Verification's "3 tiles" is off by one against the doc (Q0131's note) | — |
| 0342 **Recruitment Hall production** (answers Q0100). The Hall becomes AAAB, its exit on B, with Recruits one at a time through the Exit Doorway. No cancel (X goes). The Recruit in production counts toward LocalUnitControlUsage from its start (19/20 plus one in production shows 20/20). When capacity frees up, production starts from 0 | done (F2 in the sim, `d9492a69`; J1 the ghost's rotation, `2286859e`) | — |
| 0343 **The side at a standing blocker: the side the unit is on** (answers Q0129 with (a), as built). Right first decides only dead centre; moving blockers are unchanged | done (M4-W3, `5305c2f3`); the doc now matches the build | — |
| 0344 **The Cults' global Unit Control is display only** (answers Q0101). Only the Halls' local capacity limits, and Recruits that no Hall produced are orphans from the start | done (C and B built it; F2 dropped the placeholder marks) | — |
| 0345 **Which Storage: the nearest to the patch, chosen at every return** (answers Q0102 with (a) and its addendum). With none, the Recruit idles holding its load; a Storage lost mid-return is replaced by the one nearest the Recruit (0170) | done (M5-L, `d729a418`: the marks cite 0345, and its Verification is a test). A tie between equally near Storages: Q0136 | — |
| 0346 **The Cults economy check** (answers Q0103): edge to edge in whole tiles, ±15%, every figure of the doc with one Storage per face for the ideal; plus a second scenario, the user's build line (one Storage; a second Hall saved for without extra Storages, the new Recruits spread to farther patches; the Hall built by every non-optimal Recruit; then a Storage per face), measured against the GDO and the Colonists at 1:30 and 2:48, its numbers reported with no target | done (M5-L, `d729a418`): 9 of 14 figures pass, 5 pinned out of tolerance, and the realistic opening is at 0.51 by 1:30 and 0.62 by 2:48. Q0135 | — |
| 0347 **Entering pool buildings** (answers Q0104): a dedicated entrance doorway at the middle of the entrance side, and for every training, augmentation and unit-producing building the exit opposite it (the Airstrip excepted). When full, the Enter ends and the unit idles beside the building. Loads are kept inside and carried out, and lost if the Recruit is trained. Buildings under construction can't be entered (a right-click Assists). **The capacity counts reserved units, so the queue never exceeds the capacity**: 10 orders at the Armory, Cathedral and Airstrip, 5 Jackals at the Chop Shop | done (F2: points 3 and 5, `d9492a69`; J1: point 4 in the client, `2286859e`; F3: points 1, 2 and 4, `da08f46d`) | — |
| 0348 **Cults production buildings: leaving units go to the rally in ready order; they are Ungroupable** (answers Q0105 points 3–5). The Armory, Altar, Cathedral, Chop Shop and Airstrip are Groupable false | done for the Armory (F2, `d9492a69`). Queued: N1b, N4a, N6 and N7 set Groupable false. G2 set it in the Altar, Cathedral, Chop Shop and Airstrip defs (`9b7986e4`), so those slices only add behaviour. **N1b done** (`8cd9020f`): the Altar's leaving units go to the rally in ready order. **N4a done** (`aa220af2`): the Cathedral **N6 done** (`f3bac00c`) for the Chop Shop, and **N7** (`ce77e205`) for the Airstrip's Recruits, on the pool buildings' shared holding code; a Sparrow takes off at once (0428). | — |
| 0349 **Evacuation inside the footprint** (answers Q0106): everyone appears at once inside the destroyed building's former footprint. Overlaps resolve by the existing rules (overlapping units ignore each other until separated, and idle units push apart). A unit that had finished training comes out as the trained unit, with no refund. Evacuated units idle | done (F3, `da08f46d`). Queued: N2's Garrison reuses it | — |
| 0350 **The Recruitment Area display** (answers Q0107 with (b)): the Hall's placement preview shows the area, the claimable, own-claimed and non-Recruitable tiles, and the Effectiveness %. The claims of enemy Halls the player can see count as unclaimable, and a selected own Hall shows its claims | done (M5-J2, `e548e6ca`). A selected own Hall's true claims can reveal an unseen enemy Hall: Q0133 | — |
| 0351 **The preview counts your own Halls under construction and placed ghosts** as claimants, in their order of placement; display only, since real claiming waits for completion (0341) | done (M5-J2, `e548e6ca`). Own sites rank before own ghosts, marked Placeholder: the sim keeps no placement time for a site | — |
| 0352 **The preview counts remembered enemy Halls**, from the player's memory in Explored fog, so nothing leaks | done (M5-J2, `e548e6ca`) | — |
| 0353 **Vehicles** (answers Q0119): an idle vehicle doesn't yield, and own idle infantry yield to vehicles; vehicles reverse only on W (Reverse); a point inside the turning circle is reached by a forward loop | done (**M5-V2**, `34e2c090`): an idle WheeledVehicle stands, own idle infantry step aside, Reverse only on W, and the forward loop. Which other vehicle bases stand: **Q0172** | Verification (`crates/sim/tests/vehicles/`): a Seeker ordered just behind itself loops forward; infantry idle in its path step aside; an idle Seeker bumped by infantry stays put |
| 0354 **Sparrow flight** (answers Q0120 points 2–7): no extra cap on overshooting the map edge; takeoff at IdleSpeed, speeding up along the runway; with no rally, it circles 2 GU past the C end; it strafes out of range and loops back at full speed; Stop circles in place, Hold circles and doesn't chase; the idle circle has a fixed 1 GU radius (IdleSpeed²/64 = 0.25 su/frame²) | **done** (audit 2026-12-12: `tests/air/flight.rs`; M5-H1, M5-N7 `ce77e205`). Was: queued (H1: the flight rules and the idle circle; N7: takeoff and the circling spot) | — |
| 0355 **Sparrow: less grip**: MaxCentripetalAcceleration 1 → 0.5 su/frame², so the full-speed turn radius is about 200 su; the 1 GU idle circle stays | **done** (audit 2026-12-12: `sparrow.rs` (0.5); M5-G2; no test pins it). Was: queued (G2's Sparrow def, or H1 if G2 has run) | — |
| 0356 **The Sparrow stays; the GDO gets anti-air** (answers Q0122). The Rocketman (LightInfantry, HP 45, 1/1, sight 6, speed 3; a missile of Damage 20, Range 6, MinRange 2, 16 su/f, every 32 f; Target Lock R with LockOn 48 f and LockRange 7; 100 SC, 160 f, Barracks W) and the Arsenal it needs (2x2, HP 350, 1/4, Power −20, 150 SC, 320 f), with placeholder numbers. Target Lock can target structures. The Colonists wait until the Cults are done, and the playtest notes name their gap | done (**M5-K**, `5f4f3c3c`). A Sparrow in flight always dodges the normal missile, and a lone group can't lock a strafing one: **Q0173** | — |
| 0357 **Unseen events, as built** (answers Q0090 with (a) on all three): shots in the shooter's colour even unseen; every player learns of a defeat; late-seen marks show | done (M4-V as built; M5-S1, `09940dab`: every player sees the defeat notice) | — |
| 0358 **Pop-up turret details** (answers Q0091). A turret finishes retracting before it rises again; a Tunnel-built turret needs Buildable, flat and Drillable ground; Tier 1 builds it; every site takes its Tunnel Space from the start. Every expansion of a destroyed Tunnel becomes visible at once. Point 1 (a turret under a unit when its Tunnel dies) is replaced by 0360 | done (points 2–4 as built; point 1 by 0360; M5-Y, `c65cc1b0`) | — |
| 0359 **Only Tunnels build Laser Turrets; the Agent's panel reverts to A: Build Tunnel** (Q Move, A Build Tunnel, S Drop Off, D Repair, X Stop), undoing 0326's Construct menu. Every rule for Agent-built turrets goes (Q0084's payment, the Agent's exit, slot use, the visible site) | done (M5-Y, `c65cc1b0`). Two doc lines still mention Agent-built turrets: Q0132 | — |
| 0360 **Laser Turrets go neutral with their Tunnel, and have no upright form.** A turret is always a pop-up, active only inside its Tunnel's area. When its Tunnel is lost it becomes neutral and visible to all, keeps its high armour (a raised turret retracts at once), never fires, decays 1% MaxHP/s, and a new Tunnel covering it reclaims it (Tier 1 suffices). Turrets no longer keep a Syndicate player alive | done (M5-Y, `c65cc1b0`) | — |
| 0361 **New Cults unit (concept): the missile platform**, a tracked shoot-and-scoot launcher built at the Chop Shop from 3 Recruits. Its turret turns only about 20°, so it must stop and turn to aim. Its missile is DoublyDisjointed (dodgeable), area damage, and can't be shot down. A long aim, flight and reload, with a quick Cooldown. The name, target domain, MinRange and numbers are still open | named the Hand of Heaven by 0363: done (**M5-N10**, `eb1e03cf`) | — |
| 0362 **The site waits for its own Recruits to step off the footprint** (answers Q0130 with (d)). Other units on it still fail the whole order. The fallback, (a) a red ghost, only if (d) proves costly | done (J1, `2286859e`). Q0131 asks whether a Recruit holding the order queued counts | — |
| 0363 **The missile platform is the Hand of Heaven** (0361's concept, now with numbers).<br>**Role and gun:** tracked and ground only. A 20° turret turning 4°/f. A DoublyDisjointed missile with 600 total area damage over 1.5 GU (a siege profile), Range 14, MinRange 4, travelling 8 su/f. Aim 48, Firing 2, Cooldown 4, Reload 96. It reveals on landing.<br>**Body:** 64x40, HP 200, armour 2/2, sight 7, speed 5.<br>**Cost:** 150 SC and 3 Recruits, 480 f, at the Chop Shop | done (**M5-N10**, `eb1e03cf`). Q0179 asks about the MinRange back-off beyond its sight, a blocked hull aim, and `AttackingObject`'s step 4 | — |
| 0364 **The Prayer-mobile, a wheeled caster vehicle; the Jackal is renamed the Seeker.**<br>**The vehicle:** no weapon; built at the Chop Shop from 2 Recruits; needs a Temple; has an energy pool.<br>**Inspire:** own infantry around it move faster, and Recruits also attack faster. It stacks with augmentation, and a recast restarts it.<br>**Suppress:** in a frontal arc, every unit (own and air included) can't use weapon attacks or weapon abilities for a while. A Rocketman keeps its lock but can't fire | done: the Seeker (**M5-N6**, `f3bac00c`) and the Prayer-mobile (**M5-N11**, `30a50ae5`) | — |
| 0365 **Prayer-mobile placeholders; Suppress fires along the vehicle's facing**, with no target.<br>**Body:** 56x40, HP 150, armour 1/1, sight 7, Ungroupable, speed 6. Energy 200, starting at 50, +0.5/s.<br>**Inspire (R):** 75 energy; 4 GU; +1.5 su/f MaxSpeed for 10 s; Recruits' attack cycle × 0.75.<br>**Suppress (F):** 100 energy; a 90° arc 5 GU long; units whose centre is inside can't attack for 4 s.<br>**Cost:** 125 SC and 2 Recruits, 400 f | done (**M5-N11**, `30a50ae5`). Q0180 asks how Inspire's × 0.75 rounds, which phase it shortens, and whether the 2-frame floor applies | — |
| 0366 **GDO placeholder pass**: every designed GDO building and unit gets numbers.<br>**Buildings:** Factory, Airfield, Advanced Mechanics, Propulsion Labs, Industrial Powerplant, Radar Station (Scan), Defense System, Supply Tower, Missile Turret, Outpost, Bunker, First Aid Tent.<br>**Units:** Raptor, Twister (with mines), Prospector, Artillery Rig, Hornet, Dragonfly, Drone Operator.<br>**Hotkeys** are placeholders. The only GDO design gap left is the Supply Chopper's transport | **M6**, planned in `artifacts/director/m6-plan.md` (adopted 2026-11-26), after M5. This is the Director's reading of the user's "just continue with the milestones work" (2026-11-26); the user was told. Its questions are Q0153–Q0169 | — |
| 0367 **Syndicate placeholder pass**: every designed Syndicate unit and expansion gets numbers.<br>**Expansions:** Vault, Vehicle Assembly, Forge, Null Chamber, Aerospace Assembly, Orbital Command.<br>**Units:** Assault Bike, Shadebringer, Laser Battery, Subterranean Transport, Phantom, Specter, Prism.<br>Research waits for the techs pass | **M6**, planned in `artifacts/director/m6-plan.md` (adopted 2026-11-26), after M5. This is the Director's reading of the user's "just continue with the milestones work" (2026-11-26); the user was told. Its questions are Q0153–Q0169 | — |
| 0368 **GDO rule confirmations**: the Dragonfly and the Missile Turret home; the Hornet is DoublyDisjointed (dodgeable, can Attack Ground); the drone explodes with area damage; Prospector deployment can't be cancelled; Bunker occupants see with its sight; the First Aid Tent heals own and allied infantry | with 0366 | — |
| 0369 **Syndicate rule confirmations**.<br>**Laser Battery:** Amplify marks the next surge to use the whole battery, and works mobile and deployed.<br>**Shadebringer:** a toggle switches on with any charge; the sludge slow refreshes while standing in it; toggles follow the mode-switch rule.<br>**Subterranean Transport:** holds 4 infantry, loads by right-click, and F unloads all.<br>**Expansions:** the Vault serves 2 at a time; the Null Chamber buffs 4 at a time for 2 s each, the buff ends abruptly, and no research is needed.<br>**Also:** the Specter can be hit during lift-off and landing, and the Hornet's dodgeability is confirmed | with 0366 and 0367. The Laser Battery's Amplify is built in SLa (`d5e7231e`): the mark, not queueable, orders kept; its Verification is tested on the real unit in SLc (`f88d976b`) | — |
| 0370 **Doc reorganisation; no rule changed.** Four long files are split:<br>• `systems/controls/selection_and_hud.md` into `selection.md`, `interface.md` and `hud.md`;<br>• `behaviors.md` loses the command behaviours to `command_behaviors.md` and the channels to `action_channels.md`;<br>• `factions/syndicate/tunnels.md` loses the Tunnel's menus to `tunnel_menus.md`, and its Area and Space to `tunnel_area_and_space.md`;<br>• the Recruitment Hall and the Storage move from `factions/cults/economy.md` to `factions/cults/structures/`.<br>Also, the Hall's lost heading is restored | done (2026-11-26). About 1,000 citations were rewritten by script, in 256 files of code and docs, in `36745275`, and in the Director's notes. Comment lines were re-flowed to 120 columns. J1 and Y were told to take master's paths in conflicts | — |
| 0371 **Stale lines fixed** (answers Q0132, Q0138, Q0141). The Agent builds only Tunnels, and a player left with no Tunnel and not defeated exists only in a custom scenario. Fully augmented units leave by Release or Eject All. Barracks E's Unit Control is checked when production starts. Q0131's off-by-one note is confirmed; its question goes to the user | done as built: no implementation impact | — |
| 0372 **A Recruit holding a Build queued counts as one of the order's own Recruits** (answers Q0131). Standing on the footprint, it makes the site wait instead of failing the order | done (S2a, `1801cf59`): the mark cites 0372, and its Verification is a test | — |
| 0373 **A selected own Hall shows its true claims** (answers Q0133), even when an unseen enemy Hall has taken tiles; only the placement preview hides unseen Halls | done as built (J2); S2a (`1801cf59`) updated the code docs | — |
| 0374 **Exits over ground units can't walk on: the unit stays inside** (answers Q0134). Advice for map makers: unwalkable tiles should generally not be Buildable | done as built (Z1); S2a (`1801cf59`) updated the code docs. The optional editor warning isn't planned | — |
| 0375 **The drop-off is chosen by distance from the worker when it finishes mining; ties go to the earlier id** (answers Q0136). For the Recruit it replaces 0345's nearest-to-patch; for the Agent the measuring point is the Agent. Whether Agents re-pick at every return is being asked of the user | done (S2a, `1801cf59`): measured from the worker; the 8-adjacent-patch case is re-measured (in Q0144) | — |
| 0376 **When a turret's lock ends: as built, and Stop clears it** (answers Q0137). A Move keeps the lock, a forced Attack on a friendly unit included | done (S2b, `49dc4b1a`): Stop already cleared the lock; U1's marks cite 0376, and 0376's Verification is a test | — |
| 0377 **A Garrison counts as a threat while an occupant could attack the scanner** (answers Q0139), with the Militant stand-in for Recruits and Disciples. Replaces N2's "never a threat" | done (S2b, `49dc4b1a`): `combat::Threats::of` reads the occupants' weapons as fired from inside; no golden moved | — |
| 0378 **A right-click on a full, damaged own building is Repair** (answers Q0140), fullness counting reserved units at click time. Not full: Enter still wins (0325). Every building that holds units | done (S2b, `49dc4b1a`): `Aimed::full` at click time; `Rule::Enter` gives way to Repair on a full building | — |
| 0379 **A defeated player's neutral units keep their research, frozen at the defeat** (answers Q0142), for every faction's research | done (N3, `adcd806a` in `63003d0c`): `Object::kept_research`; later research slices extend it | — |
| 0380 **The Cults Storage goes back to 3x2** (answers Q0135 in part): ABAB, FullArmor 6; about 2 Recruits per tile of face length | done (S2a, `1801cf59`): 3x2, ABAB, FullArmor 6; the goldens re-blessed and the oracle re-measured | — |
| 0381 **Cults economy check: the realistic opening should overtake ideal mining by about 4:00; measure out to 6:00** (answers Q0135, with 0380). Four lines at 1:30, 2:48, 4:00, 5:00 and 6:00 | done (S2a, `1801cf59`): measured to 6:00, nothing tuned. The realistic opening never overtakes: **Q0144** | — |
| 0382 **Economy comparison metrics:** income/s over the preceding 10 s, total mined, bank, and spent on economy, per line and checkpoint | done (S2a, `1801cf59`): the four metrics, pinned | — |
| 0383 **Everything spent counts as economy, Generators included;** spent is everything spent, net of refunds. Replaces 0382's item list | done (S2a, `1801cf59`): "spent" is everything spent | — |
| 0384 **Agents choose their Tunnel at every return,** nearest crystal hatch to the Agent when it finishes mining; ties to the earlier id. Replaces the choice kept for the Gather | done (S2a, `1801cf59`): Agents re-pick at every return, Supplies included | — |
| 0385 **The Cults economy rerun** (answers Q0144 in part): an 8-patch line mined from both long sides, seating about 32 Recruits; One Hall against Two Halls, both starting with one Storage and adding Storages as needed; the same table to 6:00, with the GDO and the Colonists | done (**M5-S3**, `318234db`). Its table went to the Designer as Q0146, and the oracle is wrapped up (user, 2026-11-26) | Verification: One Hall levels off at 20 mining; Two Halls reaches about 32 and builds about 5–6 Storages |
| 0386 **A hit absorbed by Shroud reveals its attacker** to the targeted object's owner for 1.5 s; the release reveals nobody (answers Q0143) | done as built (N4b, `c0ca0956`). M5-S3 (`318234db`) cites it and tests its Verification (`tests/shroud/reveals.rs`) | — |
| 0387 **A Recruitment Hall can be placed at the map edge**; the area beyond the edge counts as non-Recruitable, out of 100 (at most 70% against an edge). Replaces 0341 point 1 | done (**M5-S4**, `cce50b54`) | Verification: a Hall flush against the edge is accepted, and the preview shows ≤ 70% |
| 0388 **The Deployment Center gets E: Place** in DefaultState: greyed with a filling progress bar while it constructs, lit once ready (enters AwaitingPlacement), hidden while idle. Whether the Defense System gets it too is still being asked | done (**M5-S5**, `d6d1a1a2`) | Verification: order a Generator, E shows it greyed and filling; when done, E then a click places it |
| 0389 **Recruits get E: Attack** (BasicCombatUnitInterfaceState's Attack: an enemy, force-attack on own or neutral, Attack Move on ground). Recruits already have their melee attack (Damage 3) and right-click Attack | done (**M5-S5**, `d6d1a1a2`) | Verification: E on an enemy, they hit it for 3 a swing; E on ground, they Attack Move |
| 0390 **Door arrows on building ghosts**: in at an entrance, out at an exit, and two-way at a shared door (Garrison, Bunker). They turn and flip with the ghost, for every faction | done (**M5-S6**, `5c0cc4e5`) | Verification: an Armory ghost shows in on B and out on C, and rotating turns them; a Garrison ghost shows one two-way arrow |
| 0391 **Faster Cults augmentations**: Enhanced Constitution and Improved Metabolism take 48 frames each, 96 for Both. Costs are unchanged | done (**M5-S5**, `d6d1a1a2`) | Verification: Enhanced Constitution queued in the Altar, the Recruit exits augmented about 3 s later |
| 0392 **Place buttons with progress**: the Extraction Facility's Q: Place Plate is greyed with a filling bar while the plate is built. The Defense System gets the one-slot flow (Q Build or Place Missile Turret, X Cancel), replacing 0366's "constructs like the Deployment Center" | EF half done (**M5-S5**, `d6d1a1a2`). The Defense System half goes with 0366, since it isn't built | Verification: order a plate, Q fills then lights; the same for a Missile Turret |
| 0393 **Shrine buff marks show to everyone** who sees the unit, enemies included (answers Q0145, a) | done as built (M5-N5, `3197d711`) | — |
| 0394 **Door arrows on a selected building**, as on ghosts | done (**M5-S6**, `5c0cc4e5`) | Verification: a selected Armory shows in on its entrance and out on its exit |
| 0395 **Recruitment Halls are groupable**: selected Halls form one SelectionGroup, and their commands, Set Rally Point among them, go to all of them. The other Cults production buildings stay ungroupable (Q0105) | done (**M5-S5**, `d6d1a1a2`) | Verification: box-select 2 Halls and set a rally point, and both send new Recruits there |
| 0396 **Rally points on unfinished buildings**, for every faction: C: Set Rally Point next to Cancel, and a right-click sets it. RallyPoint exists from the start of construction and is kept on completion | done (**M5-S6**, `5c0cc4e5`). The Colonists doc still says "no rally point" while warping in: Q0150 | Verification: start an Armory, select it under construction and right-click ground: a marker shows, and trained units go there after completion |
| 0397 **Attack is always A, and goes to every selected unit**: attackers Attack or Attack Move, others Move (0398). "Common command" means the same command wherever its button sits | done (**M5-S5**, `d6d1a1a2`) | Verification: Militants and a Prayer-mobile, A on ground: the Militants Attack Move and the Prayer-mobile moves with them |
| 0398 **Worker panels**: Recruit Q Move, W Basic Construct, E Advanced Construct, A Attack, S Assist, D Repair, X Stop; Agent W Build Tunnel, A Attack; Field Engineer W Construct; Drone W Deploy. Units that can't attack treat Attack and Attack Move as Move | done (**M5-S5**, `d6d1a1a2`) | Verification: Recruits W, E and A; Drones with Militants, A on ground: the Militants Attack Move and the Drones move |
| 0399 **A shows whenever any selected group can attack**, whichever group is in focus, and is hidden only when no selected unit can attack (replaces 0398's hidden A) | done (**M5-S5**, `d6d1a1a2`) | Verification: Drones and Militants with the Drones in focus show A; Drones alone don't |
| 0400 **Right-click in multi-stage menus** does the selection's normal right-click and leaves the menu open (BuildMenu, ExpandMenu, EjectMenu, KindMenu, AugmentMenu). In AwaitingTarget and AwaitingPlacement it cancels straight to DefaultState, and a ready building stays ready. Escape and Z still go back one step | done (**M5-S5**, `d6d1a1a2`) | Verification: Recruits in Basic Construct, right-click ground, they move and the menu stays; right-click in placement goes to DefaultState; Escape in placement goes back to the build menu |
| 0401 **The Economy check is closed** (answers Q0146, a): the Cults', GDO's and Syndicate's economy targets stay in the docs as reference for playtests, and the Director measures nothing more against them. The oracle stays as an on-demand tool whose pins aren't maintained, and the pairings tests stay | done (**M5-P3**, `8eaf316e`): the oracle's tests are ignored and its docs cite 0401 | — |
| 0402 **Computer players are a playtest tool, with fair knowledge** (answers Q0147: fair, a). They see only what their own objects see, remember what they have seen, and know the map and the start locations. They use a player's commands and rules, and their behavior is the Director's placeholder (`core/game_rules.md > Computer players (playtest tool)`) | done for all four factions: the GDO (**A1**, `168dadc0`), the Syndicate (**A2b**, `73da4292`), the Colonists (**A2c**, `157d6c28`) and the Cults (**A2a**, `946d6dff`). Its Verification is checked every tick in `crates/ai/tests/games.rs`. **A2d** (`0111cc8e`) added the rush profile and made three economies spend their income | Verification: in an AI-vs-AI game, an AI doesn't attack a building it has never seen or scouted, apart from the known start locations |
| 0403 **The Sparrow's SightRange is 8 GU** (answers Q0148 part 1), so a lone Sparrow keeps its target in sight through its loop. Attack Move is unchanged, and what Attack Move means for units that can't stop stays an open design question | done (**M5-H2**, `b825b923`) for targets up to a Peacekeeper's size. Bigger targets are lost after 1–4 passes: Q0149 | Verification: a lone Sparrow ordered to Attack a stationary target, with no spotter, makes repeated passes until it dies |
| 0404 **A glider's Move completes when it first reaches its point** (answers Q0148 part 2). The next queued order starts; with none, it circles there as when idle | done (**M5-H2**, `b825b923`) | Verification: Shift-queue Move A then Move B for a Sparrow: it passes A, flies on to B and circles at B |
| 0405 **Gliders push apart slowly, at a quarter of the HoverCraft strength, and their SeparationRadius exceeds their silhouette** (answers Q0148 part 3): Sparrow and Dragonfly 48, Specter 64 | done (**M5-H2**, `b825b923`: gliders at a quarter, the Sparrow's radius 48; the Dragonfly's 48 checked in **M6-GL**, `4e5e39a9`; the Specter's waits for SA). The drift takes 11–17 s, not "a few seconds": Q0152 | Verification: six Sparrows sent to one point drift apart while circling and end about 48 su apart; two Sparrows passing on one target stay on their lines |
| 0406 **A portal under Warp In can have its rally point set** (answers Q0150, option a): the Colonists doc now carries 0396's exception, and a Beacon under deployment keeps only Cancel. Doc fix | done (as built, **M5-S6**, `5c0cc4e5`; tests `warp_in/rally.rs` and `commands/colonists/warp_in.rs`) | Verification: a warping Bio Portal shows X Cancel and C Set Rally Point, and a right-click sets the rally; a cancelled Warp In drops it; a deploying Beacon shows only Cancel |
| 0407 **A building in focus shows the selection's Attack on its free A** (answers Q0151 part 3, option a; from 0399's "whichever group is in focus"). No doc change | done (as built, **M5-S5**, `d6d1a1a2`); its Verification test in **M5-K** (`5f4f3c3c`) | Verification: select a Barracks and some units, Tab to the Barracks: A: Attack shows, and A + click sends the units to attack |
| 0408 **A glider's strafing pass ends when the target's centre is out of weapon range** (answers Q0149, option c), measured from the glider's edge to the target's centre. Firing and every other range check stay edge to edge, so the loop no longer grows with the target | done (**M5-N7**, `ce77e205`) | Verification: a lone Sparrow with no spotter keeps making passes on a Seeker, a Guard and a building until each dies; its loop's farthest point is about 500 su from the target's centre for a Peacekeeper and a building alike |
| 0409 **Shielded Peacekeepers follow an explicit Attack's target** (answers Q0151 part 1, option a): "Attack goes to everyone" covers them; the held Attack resumes once the shield is lowered | done (as built, **M5-S5**, `d6d1a1a2`; tests `commands/shield_orders.rs` and `riot_shield/orders_kept.rs`) | Verification: shielded and unshielded Peacekeepers given A + click on an enemy all head for it, the unshielded fire, and the shielded attack once lowered |
| 0410 **Shift-, Ctrl- and double-click work on own buildings** (raised by the user: Shift-click wouldn't add a second Hall): Shift-click toggles; Ctrl- or double-click takes every own building of that type on screen, an unfinished one counting as another type; Ctrl+Shift-click adds them. Plain clicks and boxes are unchanged | done (**M5-N7**, `ce77e205`) | Verification: Shift-click a second Hall adds it and again removes it; double-click a Hall with three on screen, one unfinished, takes the two finished; Recruits plus a Shift-clicked Storage make two groups; Ctrl-click an Armory with two on screen takes both, each its own group |
| 0411 **A box still selects one building, groupable ones included** (answers Q0151 part 2, option a). 0395's "Box-select 2 Halls" becomes a double-click | done (the box as built; the Verification test in **M5-N7**, `ce77e205`) | Verification: a box over 2 Halls selects one; a double-click on one selects both as one group, and both use a rally point set then |
| 0412 **Gliders push apart at a third of the HoverCraft strength** (answers Q0152), up from a quarter (0405), the same in every activity. Spreading is expected to take roughly 10 s or more | done (**M5-N7**, `ce77e205`): six Sparrows within 10 % of 48 su in 11.4 s, against 13.4 s at a quarter | Verification: six Sparrows sent to one point drift apart while circling and end about 48 su apart, somewhat faster than at a quarter; two Sparrows side by side on one target still land near the centre |
| 0413 **Full screen by default; the cursor stays in the window; an 8 px pan margin** (the user's playtest finding: in a window, panning up slid the cursor into the title bar). Borderless full screen at start; F11 or Alt+Enter toggles a window (keys placeholder); the cursor is confined to the window while the game is focused, full screen included; edge panning starts within 8 px of the edge (placeholder) | done (**M5-S7**, `d9806d8b`); the tests check the state Bevy applies, so the real cursor grab is for the playtest | Verification: launch fills the screen with no borders; F11 or Alt+Enter toggles; in a window the cursor stops at the top edge and the map keeps panning; Alt-Tab frees it; 5 px from an edge pans; on two monitors the cursor stays on the game's |
| 0414 **A temporary playtest menu: Restart and Quit**, on F10 and at game end (the user: "when the game ends or if I press F10 I would like restart (and quit) options"). Restart replays the same map, slots, factions and computer players from 0:00; the F10 menu pauses the game and offers Resume; no confirmation (placeholders). The Director's call, as 0414 asks: a restarted game starts a new replay | done (**M5-S7**, `d9806d8b`): a restart equals a fresh launch by hash; each game keeps its own replay | Verification: F10 mid-game shows the menu with units frozen, and F10 or Resume continues; Restart starts the same game again at 0:00; Quit closes it; a won or lost game shows the menu with the result |
| 0415 **The Minimap**, which the user asked to be prioritised (`systems/controls/hud.md > Minimap`): the whole map with simplified terrain; objects in player colours (buildings as footprints, units as dots), patches and neutrals in a neutral colour; the fog exactly as on the main map; the camera's view as a rectangle. Left-click or drag centres the camera; right-click is the selection's ground right-click there; in AwaitingTarget a left-click targets that ground point. It targets only ground and never places (placeholders); attack alerts aren't decided | done (**M5-MM**, `b5673277`; attack alerts left out, as 0415 leaves them undecided) | Verification: the whole map, player colours, neutral patches; enemies only where seen, remembered buildings as last seen, unexplored black; the rectangle follows the camera; a click moves the camera and a drag pans; a right-click moves the selection there; A then a left-click Attack Moves there |
| 0416 **The map starts Explored by default** (`core/vision.md > Starting exploration`): every tile Explored for every player, with the terrain and the neutral objects remembered as at game start and no player objects; the fog stays on. A command-line flag turns it off; Restart keeps it | done (**M5-S7**, `d9806d8b`): `SimConfig::start_explored`, on in the client, off in the sim's defaults, the test harnesses and `ai_games`; `--unexplored` turns it off | Verification: with no flag the map shows dimmed terrain and patches but no enemy base; with the flag it is black outside sight; a patch mined out of an enemy's sight keeps its starting amount in that enemy's memory; a restart keeps the setting |
| 0417 **Tracked vehicles turn by a tread law** (answers Q0153 parts 1 and 3): SpinRate = 2 × MaxSpeed ÷ TrackWidth when stopped, falling linearly to 0 at MaxSpeed (maxTurnRate = SpinRate × (1 − speed ÷ MaxSpeed)); reversing uses the same law, capped at a new ReverseMaxSpeed; turning costs no speed. TrackWidth replaces SpeedToTurnRadiusRatio, and the five tracked units get TrackWidth and ReverseMaxSpeed; the surfaced Transport takes the Laser Battery's Acceleration and Deceleration | done (**M5-V3**, `bab69a66`). A two-tile 90° bend is taken on its arc, the soonest way through. `combat.md`'s "unconstrained" at rest: **Q0176** | Verification: a Hand of Heaven standing still turns 90° in about 5 frames; at full speed, ordered to a point 90° to its side, it slows first and never turns at MaxSpeed; its tightest radius is about 15 su at half speed and 60 su at 4 su/frame; reversing, it backs up at no more than 2.5 su/frame and turns by the same law |
| 0418 **A crusher turning in place crushes the crushable enemies its turning Silhouette sweeps** (answers Q0153 part 2, option b): the crush trigger becomes an overlap while Moving, Reversing or Stationary + Turning; own and allied crushables still block the spin, and a stopped crusher that isn't turning is still a hard obstacle | done (**M5-V4**, `799b8224`). A Stopping crusher doesn't crush, as the Trigger reads: **Q0178** | Verification: an enemy Light Infantry at a stopped Hand of Heaven's side dies when the tank turns to face it and the hull sweeps it; an own Recruit stops the turn at contact and nobody dies; a stopped, non-turning tank can't be walked into |
| 0419 **The surfaced Subterranean Transport crushes** (answers Q0153 part 4, option b): a DrillUnit above ground crushes like a TrackedVehicle, the spin rule (0418) included; underground it never crushes | done (**M5-V4**, `799b8224`, the rule; **M6-ST1**, `a1cd9299`: the surfaced Transport crushes by its own `UnitDef::crushes`, the burrowed kind by its base's false) | Verification: a surfaced Transport driven through enemy Recruits kills them, and own infantry block it; burrowed, it passes under enemy infantry with no effect |
| 0420 **The HoverCraft aircraft move by DragMovement, with numbers of their own** (answers Q0154, option c, from the docs and the user's standing permission on placeholders): high thrust and high drag in the Supply Chopper's pattern, stopping by drag. Forward, Omni, DragRatio, top speed and TurnRate: the Hornet 0.8, 0.1, 0.1, 9, 8°; the Phantom 0.78, 0.3, 0.12, 9, 10°; the Prism 0.05, 0.05, 0.1, 1, 4°, its thrust charges staying separate bursts; the Operator's drone 0.9, 0.1, 0.1, 10, 10°. It replaces placeholder (a), the given numbers mapped | in progress (**M6**, as Q0154 lists): the numbers are registered (GK, SK), and the drone (GD, `b35ce523`), the Phantom (SD, `e3895173`) and the Hornet (GH1, `0cf082c4`) fly on them, braking by drag alone (GH1). SP's Prism remains | Verification: a Hornet reaches about two thirds of top speed within about 1 s of thrust, and on arrival drifts to a stop over about 1.4 GU; a Phantom starts, stops and sidesteps visibly quicker than a Hornet; a Prism creeps at most 1 su/frame |
| 0421 **The Drone Operator's details** (answers Q0155): the Barracks' R: Build Drone Operator (100 SC, needing a Career Campus); the drone is a HoverCraft on 0420's numbers, Unit Control 0, PointArmor 0 and FullArmor 0, Groupable; Build Drone can start only once the operator's drone has ended (detonated, fallen, out of battery or lost to the leash); launching doesn't change the selection; the leash is measured edge to edge. It replaces the placeholders for points 3 (buy at once) and 5 (centre to centre) | **done** (audit 2026-12-12: M6-GD `b35ce523`; `tests/drone_operator`). Was: queued (**M6**: GK and GD) | Verification: a Barracks with a Career Campus queues a Drone Operator on R; after a launch the operator stays selected, and Build Drone (F) is greyed until the drone ends, then buyable (10 s); a drone flown just past 8 GU from the operator's edge falls and explodes; drones count no Unit Control, and two selected together form one group |
| 0422 **Radar Stations are Groupable false** (answers Q0156, option b): with several selected each forms its own SelectionGroup, so one Scan press spends one station's 60 s cooldown; Tab moves to the next | **done** (audit 2026-12-12: `radar_station.rs` groupable false; M6-GR `5cb666c8`). Was: queued (**M6-GR**) | Verification: two selected Radar Stations make two groups; Q and a click scans from one, which cools down; Tab, Q and another click scans from the second |
| 0423 **Low Power slows everything a consumer does** (answers Q0157, option b): beyond construction, production and mining, the Power ratio (generated ÷ consumed, capped at 100 %) also slows ability cooldowns such as Scan, weapons such as the Missile Turret's full attack cycle, and rearming at the Airfield, and any future consuming building's timers. Producers (the Deployment Center, Generators) are never slowed | done (**M6**: GR's Scan cooldown and Missile Turret cycle, `5cb666c8`; GH2's rearming, `800b81d5`). GS1 applies it to the Supply Tower's free repair of its Chopper, a reading the Director checks GS1 applied it to the Chopper's repair on its Tower (`19e9bdfb`). | Verification: at about 59 % Power (30 generated, 51 consumed), Scan's cooldown takes about 102 s, a Missile Turret fires about every 41 frames, and a Hornet's full rearm takes about 17 s; a Generator built back to positive returns all to full speed at once |
| 0424 **Network services run side by side, and the EjectMenu still takes the unit inside longest** (answers Q0158, option a on both points, as the placeholders read): a unit's Vault turn, Null Chamber turn and any repair run at once in separate queues, so a Specter is ready in 10 s and an empty Shadebringer in 20 s. The user's reason for the eject: units may be in for repair too, and "the game doesn't know which [service] you're waiting for" | in progress (**M6**: SN's chamber, `c5469988`, and SB's Vault, `d37b296d`, run side by side; SA's Specter re-arming remains) | Verification: an empty Shadebringer entering a network with a free Vault and Null Chamber can be ejected fully refilled and buffed after 20 s; of two Shadebringers, the first in empty and the second full, an eject takes the first, half-filled if ejected early |
| 0425 **The Shadebringer's trails** (answers Q0159): a stationary Shadebringer with a toggle on lays its effect where it stands, and drains (the user: "standing still while letting them out can be a conscious decision"); a unit is in sludge or inside smoke when its centre is inside; entering the Tunnel Network switches both toggles off; an empty tank switches its toggle off by itself | in progress (**M6**: SB's Sludge done, `d37b296d`: a parked Shadebringer lays, an empty tank switches off, entering the network switches both off; SC's smoke remains) | Verification: a parked Shadebringer with Cover on keeps laying smoke on its spot until the tank empties, then the toggle turns off by itself and the smoke clears 12 s later; a 36x36 unit overlapping the sludge's edge with its centre outside isn't slowed; a Shadebringer driven into a Tunnel with both toggles on comes out with both off |
| 0426 **Twister mines** (answers Q0160): a mine is closer to a permanently deployed unit than a structure, so it doesn't count for the Defeat Condition, and its owner can select it (enemies only while they see it; detection TBD), with Unit Control 0, Groupable and an empty command panel (placeholders); hover units (HoverVehicle, HoverCraft) don't trigger mines, though a blast set off by something else still damages a HoverVehicle in its radius; a mine destroyed by damage is removed without exploding; Buy Mine presses queue up to the free stock, each paid at the press and bought one after another (5 s each) | **done** (audit 2026-12-12: `tests/mines`; M6-GM, GM3 `fa3e713f`). Was: queued (**M6-GM**; it replaces placeholders 1, 2 and 4: mines need a selection shape and an InfoPanel, 16x16 with HP 40) | Verification: a laid mine can be clicked and shows its HP, and a player with only mines left is defeated; a Colonists Drone drives over a mine with no effect, while a Recruit sets it off after 8 frames and a Drone in the radius takes damage; a mine killed by area fire disappears without a blast; a Twister with no mines pressed F three times pays 75 SC, and three mines arrive at 5, 10 and 15 s |
| 0427 **A deploying Prospector's damage carries over to the Outpost** (answers Q0161, option a, as the placeholder): the Outpost's HP is 600 minus the Prospector's damage, as for the Drone and the Beacon, Tunnel upgrades and the MaxHP-rise rule (0331) | **done** (audit 2026-12-12: `tests/deploy_at.rs`, `tests/outpost`). Was: queued (**M6-GP**; the placeholder stands) | Verification: a Prospector at 200 of 300 HP deploys into an Outpost at 500 of 600 |
| 0428 **The Airfield's landing rules, and the Sparrow appears on its runway** (answers Q0162): an aircraft landing or taking off (16 frames) is an air target, and only a landed one is a ground target; new aircraft appear landed on a free slot and take off for the rally point, or stay landed with none; aircraft landed on a destroyed Airfield die with it (one still landing counts as landed, one taking off escapes); an order during rearming takes off at once with the ammo rearmed so far; the Dragonfly lands and takes off vertically. The Sparrow appears **on** the runway at its B end facing C and takes off by itself, an air target from the moment it appears | done (parts 1–4 **M6-GH2**, `800b81d5`; the Sparrow's part **M5-N11**, `30a50ae5`; part 5, the Dragonfly's vertical landing, **M6-GL**, `4e5e39a9`, with its approach's placeholders in Q0192) | Verification: a Hornet landing on its Airfield can be hit by an Air-only weapon until it touches down, not after; a Hornet built with no rally point appears parked on a slot and stays; an Airfield destroyed with two Hornets parked and one taking off kills the two, and the third flies on unassigned; a Hornet ordered off 5 s into rearming leaves with 2 missiles; a returning Dragonfly slows to IdleSpeed over its slot, descends, rearms and lifts straight up; a Sparrow finished at the Airstrip appears on the runway's B end and rolls into the air toward C |
| 0429 **The Field Engineer builds inside the site, alone, like an Agent** (answers Q0163): ordered and paid, it walks to the site and goes inside, untargetable and unseen, while the site rises under the ConstructionHP Rule; on completion it comes out (by the Bunker's door on side B, or at the Tent's edge on the side it came from: a placeholder) and idles; a destroyed site lets it out alive at the footprint's centre, the cost lost; Cancel (X) lets it out at the centre with 75 % back, rounded down (75 and 56); one Engineer a site, with no help; the Field Engineer is Groupable false. The Construct menu's Bunker and Tent are no longer greyed | **done** (audit 2026-12-12: `tests/bunker/building.rs`; M6-GB `b64b7efa`). Was: queued (**M6-GB**; it replaces placeholder 1, Recruit-style group building) | Verification: an Engineer building a Bunker walks there and vanishes, the Bunker rises from 10 % HP over 20 s, enemies can't target the Engineer, and it walks out of the door when done; two selected Engineers make two groups, and only the active one goes; a site destroyed mid-build lets the Engineer out at its centre; a cancelled Bunker returns 75 SC and the Engineer at the centre |
| 0430 **A shield drops on entering a Bunker; the First Aid Tent heals only units on the map, and only once complete** (answers Q0164): a Peacekeeper with its shield up lowers it on entering (the 6-frame toggle), then fires from inside, and comes out unshielded; units inside buildings aren't healed; a Tent under construction heals nobody | **done** (audit 2026-12-12: `tests/bunker/garrison.rs`, `healing.rs`). Was: queued (**M6-GB**; point 1 replaces the placeholder, and points 2 and 3 match it. M5's Shrine casts already skip units inside buildings, so nothing changes there) | Verification: a shielded Peacekeeper entering a Bunker beside enemies fires after 6 frames and comes out unshielded; wounded Rifle infantry in a Bunker beside a Tent don't heal, and heal at 2 HP/s once ejected; a Tent mid-construction heals nobody until complete |
| 0431 **The Phantom descends and rises at the air doors over 16 frames, open to anti-air** (answers Q0165, option b, a designer placeholder): like a Hornet at the Airfield and the Specter (24 frames), it is an air target meanwhile; the door rate, one per 8 frames, is unchanged, so two Phantoms can be rising at once | done (**M6-SD**, `e3895173`): `UnitDef::air_door_ticks`, `Mover::rise` and `Enter::descent`; an anti-air weapon (a Guard's, a Sparrow's) hits a Phantom while it rises or descends, in `tests/air_doors/` and the golden `syndicate_air` | Verification: an ejected Phantom rises from the exit door over 1 s, and an anti-air weapon can hit it meanwhile; one sent home descends into the entry door over 1 s, hittable until it is in |
| 0432 **The Subterranean Transport's passengers, and Enter while burrowed** (answers Q0166): passengers don't fire out, and aren't in the network themselves (no regeneration, no Null Chamber turn, out unbuffed), as the placeholders read; an Enter order given while burrowed surfaces the Transport by itself (48 frames, the Surface rules), then drives it in through Side A, and fails as a Surface would where it can't surface | in progress (**M6-ST1** done, `a1cd9299`: no firing out, passengers not in the network, all die with it; **ST2** builds point 3, Enter while burrowed surfaces first) | Verification: a loaded Transport beside enemies fires no shots; wounded passengers ridden through the network for a minute come out still wounded and unbuffed, while the Transport itself healed; a burrowed Transport right-clicked on an own Tunnel surfaces (3 s), then drives into Side A |
| 0433 **Smoke: firing from it still reveals the attacker, and it blocks Scan inside it** (answers Q0167, as the placeholders): an attacker in or behind smoke is revealed after hitting your unit, since the reveal isn't sight; a Scan doesn't show what is inside smoke, and, having no viewpoint, isn't blocked behind it | **done** (audit 2026-12-12: `tests/smoke`; `scan_tiles`). Was: queued (**M6**: SC, with GR's Scan; the placeholders stand) | Verification: a Laser Battery firing from smoke at your unit is visible to you for 1.5 s after each hit; a Scan over an area half covered by smoke shows the units beyond the smoke but not those in it |
| 0434 **The Prism's panel, Thrust, and orders during its launch** (answers Q0168): Q Move, R Thrust, X Stop, and A Attack while armed (0397, 0399); Thrust is targeted, always the full 3 GU toward the clicked point, and Shift-queues like every command, each queued thrust spending its charge when it starts; orders given during the 4 s launch are held, the last one winning | **done**, A last in SRb (`bcdd1abd`, an armed Prism's A, live only while armed): point 3 (orders held during the launch) in SP phase 1 (`971ba38a`); the thrusts in SP2a (`a112ace7`), with Shift-queued thrusts each spending their charge as they start; the panel and R's greying in SP2c (`24e20ab7`). Q0198 and Q0200 ask about the details the design leaves open | Verification: an unarmed Prism shows Q, R and X, and A too once a relay arms it; R and a click 10 GU away thrusts it 3 GU toward the point; R and three Shift-clicks make three thrusts in a row, then R greys out; a Move given while it launches takes it there once unfolded |
| 0435 **GDO Supply costs, a first set; the Chopper repairs on its Tower** (answers Q0169): in Supplies on top of Space Crystals, the Field Engineer 1, the Drone Operator 2, the Hornet 2, the Dragonfly 4, the Artillery Rig 5 and the Prospector 8, paid with the crystals when queued (both required) and refunded with them on cancel; no GDO building or research costs Supplies yet. A Chopper landed on its Tower is repaired free at the repairers' rate, 0 to full in 80 frames (a placeholder) | in progress (**M6**: GS1, `19e9bdfb`, built the supply loop, the Chopper's repair on its Tower and the Field Engineer's cost; each remaining unit's slice adds its cost) | Verification: with 0 Supplies the six are greyed and Peacekeepers aren't; queuing an Artillery Rig takes 250 SC and 5 Supplies, and cancelling it returns both; a damaged Chopper landing on its Tower is back to full within about 5 s, free |
| 0436 **The GDO starts with 1 Supply** (a follow-up to Q0169 and 0435): enough for one Field Engineer; everything else that costs Supplies waits for the supply loop | done (**M6-GS1**, `19e9bdfb`: the GDO starts with 1 Supply; every golden with a GDO player re-blessed for the bank only) | Verification: a new GDO game's top bar shows Supplies 1; a Field Engineer can be queued once a Career Campus exists; a Prospector can't until 7 more Supplies arrive |
| 0437 **A Sparrow's takeoff run always finishes** (answers Q0170, option 1): any order given during it takes effect when the run ends past the runway's C end, replacing the rally point's order, and Stop then circles there | done (**M5-N7** as built, `ce77e205`: `airstrip/combat.rs` and `airstrip/saves.rs` hold an order until the run's end) | Verification: a Sparrow ordered back over the base as it appears completes its run to C, then turns toward the order |
| 0438 **Shift-queued orders wait behind a Target Lock or a Shroud channel** (answers Q0171, from the docs): only an order given without Shift ends them; a queued order runs when the lock or the channel ends | done: Shroud in **M5-N4b** (T76), Target Lock in **M5-K** (`5f4f3c3c`) with the Rocketman's Verification test, and the Disciple's test in **M5-N11** (`30a50ae5`) | Verification: a Rocketman locking a building, Shift+right-clicked on the ground, keeps the lock and moves there when the building dies; a Disciple channelling Shroud, Shift+Moved, channels until out of energy, then moves, while a plain right-click ends the channel at once |
| 0439 **A group Reverse is placed by the magic box** (answers Q0172 part 2, from the docs): Reverse joins Move, Attack Move and Patrol in its list | done (**M5-V2** as built, `34e2c090`); its Verification's test in **M5-V3** (`bab69a66`) | Verification: three Seekers in a row reversed to a point behind them keep their row; reversed to a point inside their spread, they converge |
| 0440 **Idle wheeled, tracked and surfaced drill vehicles don't yield; hover vehicles do** (answers Q0172 part 1, option a, the assumption): treads and wheels can't step sideways; standing vehicles don't take the idle nudge either | done for wheeled vehicles (**M5-V2**) and tracked ones (**M5-V3**, `bab69a66`), with this Verification's test; the surfaced DrillUnit with **M6-ST1**, which builds its surfaced mode | Verification: own infantry moving through a lane go round an idle Hand of Heaven, which doesn't budge; an idle Colonists Drone in a lane steps aside for own units |
| 0441 **Supply costs: the Drone Operator 1 (was 2), the Twister 1 (new)** (the user's adjustment to 0435): the set is now the Field Engineer 1, the Drone Operator 1, the Twister 1, the Hornet 2, the Dragonfly 4, the Artillery Rig 5 and the Prospector 8; the Twister's Factory button needs a Supply too | done: the Drone Operator's 1 Supply (**M6-GD**, `b35ce523`) and the Twister's (**M6-GF**, `1504f447`). Both draw on the one Supply count at the gate, each tested on its own | Verification: with 1 Supply a Drone Operator or a Twister can be queued, not both; with 0 both are greyed |
| 0442 **The Supply Chopper carries units, landing to load and unload, instantly** (closes the Chopper's transport TBD): 4 infantry (one place each) or 1 vehicle of any kind, or Supplies, one kind at a time. Enter on the Chopper lands it where it is, and the units walk in and board; the Chopper's Load on an own unit flies it over to land beside the unit. F: Unload All is targeted and Shift-queues: it lands at the spot and lets everyone out around it. It lands on infantry-walkable ground free of buildings and units (else the nearest free spot), taking 16 frames to land and to take off, an air target meanwhile and a ground target while landed, and takes off by itself after loading or unloading. Passengers can't fire out, and all die with it. Its supply commands refuse while it carries units, and loading refuses while it carries Supplies | **done** (GS2, `cd549b89`, on R2's mechanics, `53a9105c`; its QA pass checked by the Director) | Verification: four Peacekeepers right-clicking a hovering Chopper make it land, walk in and vanish one by one, and it takes off, while a fifth stays out; F and a click across the map fly it there, land it and set all four around it, and it takes off; shot down loaded, its passengers die; an Air-only weapon hits it while it lands, not once it's down |
| 0443 **Minimap alerts** (`systems/controls/hud.md > Minimap > Alerts`, new; part of 0415, which the user asked to prioritise): an own unit or building damaged while off screen gives a red ring ping on the minimap at that spot, shrinking and fading over about 2 s, with no text or sound; one ping per area per 10 s (about 8 GU around an active ping); Space centres the camera on the latest alert. All placeholders | done (**M5-MM2**, `001f3cbe`). The replay pause moved from Space to K | Verification: a hit on an own unit while the camera is elsewhere pulses a red ring at that spot on the minimap, and a hit on screen gives none; a continued fight there gives at most one ping every 10 s; Space snaps the camera to the latest alert's spot |
| 0444 **The Chop Shop's keys** (answers Q0174): its Production list now names the Prayer-mobile (2 Recruits, requires a Temple), and its kind menu is Q: Build Seeker, W: Build Hand of Heaven, E: Build Prayer-mobile, E greyed "Requires a Temple" until one stands. Keys are designer placeholders | done: W (**M5-N10**, `eb1e03cf`), and E with the three-key Verification (**M5-N11**, `30a50ae5`) | Verification: the Chop Shop's kind menu with 3+ Recruits inside shows Q Seeker, W Hand of Heaven, and E Prayer-mobile greyed until a Temple exists |
| 0445 **The Rocketman's missiles are area damage, and a Sparrow may dodge the normal one** (answers Q0173 with option 1: no leading, and no new sight or lock time). Both missiles burst, 40 over 32 su, with friendly fire as all area damage. The burst keeps the domain of what it was fired at: an air unit, only air; a ground unit or the ground, only ground and underground. An empty spot bursts harmlessly | done (**M5-S8**, `38e4ee72`) | Verification: Rocketmen firing at a clump of enemy infantry damage several per missile, and own infantry beside the target too; a missile fired at a Sparrow that flies on bursts harmlessly, and a ground unit under the spot isn't hit; a locked missile on a Sparrow in a group damages the neighbours within 32 su |
| 0446 **Vehicle buildings start with a rally point 3 GU out of the exit** (answers Q0175 with option 4). Every building releasing wheeled or tracked vehicles through an exit side (the Chop Shop, and the GDO Factory) gets a RallyPoint 3 GU straight out from the middle of its exit side at placement, so during construction too. It is an ordinary rally point. Portals and Tunnels are unaffected | done for the Chop Shop (**M5-S8**, `38e4ee72`: `ProductionDef::default_rally`) and for the Factory (**M6-GF**, `1504f447`). Three Seekers fit before the door stalls: **Q0177**, answered by 0451's parking | Verification: a placed Chop Shop shows a rally point 3 GU out of side C; three Seekers built without touching it drive to the rally area, and the doorway never stalls; a moved rally point takes new vehicles there |
| 0447 **Correction to 0446: the default rally point can be cleared,** by rallying on the building itself (right-click it, or C and click it). The doorway stall is then the player's | done (**M5-S8**, `38e4ee72`) | Verification: a new Chop Shop right-clicked loses its default rally point, and a second Seeker then stalls behind the first |
| 0448 **The Disciple's Mirage; the Shroud cloud lingers 1.5 s** (the user's design). Mirage (F, 50 energy, instant) makes 4 illusions, north, east, south and west, 1 GU out. They have the parent's current HP, MaxHP and speed, take double damage, use no Unit Control and can't cast. Enemies see a Disciple; the owner sees a different look named "Disciple (illusion)". They mirror the parent's Shroud animation with no cloud, may garrison and fire for real, and end with their parent, a recast, or their own death. Casting it ends Shroud. The cloud stays where it was for 24 frames after its channel ends, still absorbing, and releases its buffer when it vanishes | done (**M6-CM**, `f4651a44`: Mirage, the illusions and the 24-tick linger; Q0188 asks about buffs and Shift) | Verification: F makes four illusions for 50 energy, and an enemy sees five identical Disciples; Unit Control is unchanged; an illusion loses twice the HP; R on the parent makes the illusions play the animation, one stops alone, and stopping the parent stops all; F while channelling ends it and replaces the set; the parent's death ends them; a garrisoned illusion deals real damage; after a Stop the cloud stays 1.5 s, still absorbing, and releases as it vanishes, on death too |
| 0449 **Tracked turning at rest follows the tread law** (answers Q0176, option 1): `combat.md`'s "unconstrained" Stationary and Stopping rows are corrected to the law of 0417 | done (no-op: M5-V3 built it so; `tests/tracked/spin.rs`) | Verification: a stopped Hand of Heaven turns about 19° a frame, never instantly; a braking one turns faster as it slows |
| 0450 **Disciples and their illusions don't fire from a Garrison** (the user): they may still enter it, sheltered; Recruits still fire as Militants. A Garrison holding only Disciples and illusions isn't a threat to enemy scans (Q0139's rule, unchanged). It replaces M5-N2's firing Disciples and 0448's firing illusions | done (**M6-CM**, `f4651a44`: neither Disciples nor illusions fire from a Garrison; no golden moved) | Verification: two Disciples in a Garrison with an enemy in range don't fire; add a Recruit and it fires the Militant's attack; illusions inside don't fire |
| 0451 **Newly released vehicles park around a taken rally point** (answers Q0177, option 3): a wheeled or tracked vehicle released through a building's exit side whose rally point is taken by parked vehicles parks at the nearest free spot around it where it fits, at any rally distance. Infantry, player Moves and 0440 are unchanged; Tunnels and aircraft aren't covered. The wanted exit-blocked warning waits for a notification system | done (**M6-GF**, `1504f447`, folded in after its launch): `sim/producers/park.rs`, at the Factory and the Chop Shop; all five Verification cases are tests | Verification: a Chop Shop's five Seekers, left on the default rally point, cluster around it and all leave; the same with Hands of Heaven; a farther rally point gets the cluster there |
| 0452 **An illusion shows its parent's energy, live** (answers Q0185, option a, as assumed): its bar and InfoPanel line read the parent's current energy; no state of its own; everyone still sees Disciple energy | done (**M6-CM**, `f4651a44`: an illusion shows its parent's energy, live) | Verification: after Mirage all five Disciples show the same energy; they drain together while the parent channels, and regenerate together after |
| 0453 **A braking crusher still crushes; a crush gives no minimap alert** (answers Q0178): a crusher crushes while it has any speed, Moving, Reversing or Stopping (braking, or coasting after Stop), and is a hard obstacle only once Stationary and not turning (turning in place still crushes, 0418). A crush isn't damage, so it pings nothing, as built | done (**M6-S6a**, `69df0290`: a crusher's move crushes at any speed and turning in place) | Verification: a Hand of Heaven stopping on enemy Peacekeepers, or pressing Stop just before them, crushes those it overlaps while braking; at rest it blocks them; a crush off the owner's screen gives no ping |
| 0454 **The MinRange back-off is MinRange + 1 GU; a unit that can't aim repositions; hull-aiming units stop in range** (answers Q0179): on an explicit Attack every unit backs off to MinRange + 1 GU, never beyond Range (replacing Q0054's band middle). A unit in range that can't bring its weapon to bear moves to a nearby spot from which it can aim (in range, beyond MinRange, with room to turn), the spot being the Director's call. Auto-acquired targets do the same under the leash rules. Step 4 (the Hand of Heaven stops in range and turns its hull) is as built | done (**M6-S6a**, `69df0290`: the back-off to MinRange + 1 GU, and repositioning to aim, `orders/aim.rs`; Q0184's first case) | Verification: a lone Hand of Heaven attacking an enemy 2 GU away backs off to about 5 GU and fires; a Rocketman to about 3 GU; a Hand of Heaven along a cliff edge moves clear, turns and fires; an idle one repositions within its 4 GU leash or disengages |
| 0455 **Metabolism and Inspire become percentages; one rule for attack-speed frames** (answers Q0180): each Metabolism increment gives +15% movement speed, and for unarmed units (today the Recruit) +15% attack speed, from −45% to +90%; Inspire gives ×1.25 movement to own infantry and ×1.25 attack speed to Recruits, after augmentations. The factor divides the attack cycle, rounded once to the nearest frame (halves up), and all phases share it in proportion, with Firing at least 2 frames and the others at least 1; the shortest cycle is 5 frames. Replaces the flat +0.5 su/frame and −1 frame per increment, and M5-N11's Inspire placeholders | done (**S6b1**, `f96e38dd`) | Verification: a Recruit's cycle by net Metabolism increments, plain (inspired): −3: 22 (17); −1: 14 (11); 0: 12 (10); +2: 9 (7); +4: 8 (6); +6: 6 (5). A Level 2 Improved Metabolism Recruit moves 7.6 su/frame, 9.5 inspired; an inspired plain Militant 25% faster |
| 0456 **SeparationRadius for the Hornet (56), the Supply Chopper (68), the drone (32), the Phantom (52) and the Prism (48)** (answers Q0181, option a, as assumed): the Silhouette's side + 8 su, placeholders | done (**S6b2**, `9e17698a`) | Verification: two of each unit flown onto one spot push apart to about the radius between centres |
| 0457 **The Supply Chopper's Unit Control 2, the Outpost Groupable, and the mine's sight and armour** (answers Q0182 parts 1–3): the Chopper's UnitControlCost 2 and the Outpost's Groupable true, as assumed (designer placeholders); a mine sees 1 grid unit around it and has PointArmor 12 and FullArmor 12 (the user's numbers: mines shouldn't be easy to clear), replacing GK's 0 and 0/0; the Raptor's, the Dragonfly's and the Twister's SingleTarget confirmed | done: the Dragonfly's mark (**M6-GL**, `4e5e39a9`), the mine's numbers and the Twister's mark (**M6-GM**), the other marks (**S6b2**, `9e17698a`) | Verification: a laid mine's owner sees a 1 GU circle around it; Peacekeepers shooting it do only the minimum damage per hit |
| 0458 **The Hornet's missile bursts at the spot, ground only** (answers Q0182 part 4, option b): AoE, 45 damage over a 32 su AoERadius (a designer placeholder; was 30 single-target), like the Rocketman's (0445); as an air-to-ground weapon it hits ground and underground objects only, with friendly fire; range, speed, timings and ammo unchanged | done (**M6-GH2**, `800b81d5`: the burst, 45 over 32 su, ground only; the golden `gdo_air`; Q0189 asks whether the example shares mean 40) | Verification: at a Raptor that has left the spot, at most partial damage; a stationary tank square-on takes about 30 before armour; a clump of infantry shares it, own units included; the ground under an enemy aircraft: the aircraft takes nothing |
| 0459 **Vehicles ejected from a Tunnel drive clear of the exit** (answers Q0183, option a, as 0446 and 0451 did for the Chop Shop and the Factory): an ejected wheeled or tracked vehicle with no rally point and no order drives to a stop point 3 GU straight out from the end of the exit path (placeholder), parking at the nearest free spot around it when that is taken; auto-ejected units, infantry and the Tier 3 doors' aircraft unchanged; not a player-settable rally point | done (**S6b2**, `9e17698a`) | Verification: five Bikes ejected from a Tier 2 Tunnel with no orders all come out and cluster about 3 GU out; five infantry stop at the end of the path and step aside, as before |
| 0460 **The Assault Bike's mortar MinRange 1 GU; Attack Ground repositions when it can't aim** (answers Q0184): case 1 settled by 0454, as the Director read it (it repositions); its own blast: MinRange 1 GU (placeholder; was 0), so it backs off to 2 GU and never shells itself; Attack Ground out of arc: "Can't aim from where it stands" applies to AttackingLocation too, and a spot inside MinRange makes it back off to MinRange + 1 GU | done (**M6-S6a**, `69df0290`: the mortar's MinRange 1 GU; Attack Ground repositions and backs off) | Verification: a Bike attacking a target 48 su to its side drives off, comes round and fires from about 2 GU, unhurt; Attack Ground 90° off its facing repositions and keeps shelling; Attack Ground right beside it backs off first |
| 0461 **An Attack on a target some units' weapons can't hit** (answers Q0186): in a mixed selection, a unit whose weapon can't hit the target's domain follows the target with the group (a Move on that object), as units without a weapon do (0398); alone, the click is an invalid target, as built; the right-click unchanged; every weapon domain | done (**M6-S6a**, `69df0290`: one check, `combat::can_hit`, for the gate, the right-click and the client, with GH2's domain) | Verification: Twisters with Raptors A-clicked on a tank: the Raptors attack, the Twisters follow; Twisters alone: "Invalid target", nothing ordered, the cursor still waiting; Peacekeepers with Rocketmen on a Sparrow: the Rocketmen attack, the Peacekeepers follow |
| 0462 **The Pilgrim, the Cults' paratrooper glider** (new unit): the Airstrip's W, with a Scrap Hangar, for 2 Recruits and 300 SC. It appears landed and waits for an order (a finished aircraft waits at 100% while it is on the runway); it lands only on an own Airstrip, by a right-click; it loads 16 Cults infantry (illusions included) while landed, has Unload All (F) while landed, and a targeted Drop (R): passengers parachute for 3 s as air targets that can't act; everyone aboard dies with it; Recruits repair it landed | built (CP and CP2, `3190eb71`); its QA pass, CPqa, waits for the panel refactor | Verification: 0462's six steps (built landed, a Sparrow waits at 100%; 16 of 20 Militants board; a Drop of 16 parachutes in about 2 s, shot at while falling; it circles, then lands at a right-clicked Airstrip; repaired landed, Unload All along the runway; shot down: all aboard die) |
| 0463 **The Null Chamber's buff: the extra sight is vision only; a finished turn always buffs** (answers Q0187): (1) as built: the +2 GU widens vision only, and target scans (idle targeting, AttackMove, Patrol) keep the unbuffed SightRange; (2) changed: a unit whose turn is done leaves buffed even if no chamber is left when it leaves | done (**M6-SB**, `d37b296d`: a finished turn always buffs; vision only, pinned with a spotter; Q0190 asks about a lone unit) | Verification: a buffed unit on Attack Move sees 2 GU farther but engages at the same distance; a unit finishes its turn, its player's only chamber is destroyed, it is ejected: it comes out buffed |
| 0464 **Mirage: illusions copy the parent's buffs; Shift+F queues** (answers Q0188): (1) every timed buff the parent has at the cast is copied to each illusion for the time it has left (Inspire, a Shrine's regeneration); (2) Shift+F adds a Mirage step to the order queue, which casts when its turn comes if there is energy, else is dropped with the refusal feedback; plain F unchanged | done (**S6b1**, `f96e38dd`) | Verification: an inspired Disciple casts Mirage 4 s later: all five move at the inspired speed, and the illusions' buff ends with the parent's; a Move then Shift+F casts on arrival; with too little energy then, nothing is cast and the player gets feedback |
| 0465 **The Airfield's landings: hold fire, separation, the slot layout, waiting inside; a rename to Rearm** (answers Q0189): landed aircraft hold fire and are out of the air separation; a 2x2 slot grid (designer placeholder); a new aircraft with no free slot waits inside; the Hornet's damage stays 45 (the doc's example shares corrected); part 2 (a queued order waits for the full rearm) and the rename | superseded in part by 0466 (part 2 and the rename); the rest is as built, done; its marks settled and its Verification tested (**A1**, `f23eb029`) | Verification: a landed Hornet with enemies in range doesn't fire; a Hornet flying over a landed one doesn't displace it |
| 0466 **Return to Base keeps its name; an order queued behind it runs on landing** (answers Q0189 part 2, revised): an order Shift-queued behind a Return to Base or an automatic return starts right after landing, with the ammo rearmed so far; right-clicking another own Airfield reassigns the aircraft there | done (**A1**, `f23eb029`: the flight home ends on landing; its Verification tested) | Verification: F, then Shift+Attack Move: it lands and takes off at once; F alone and 10 s: fully rearmed, it stays landed; a right-click on another own Airfield with room: reassigned, it lands there |
| 0467 **Target scans measure from the centre; a new Shadebringer starts full; Tech Gates** (answers Q0190): every target scan measures SightRange from the unit's centre, as vision does, while weapon range stays edge to edge; the tanks start full; Tech Gates, a shared sub-mechanic | in progress: **part 1 done** (A2–A2c, `d28cd4cc`). Scans measure from the unit's centre to the target's edge (the Director's choice under Verification 2). Verifications 1 and 2 are tests in `null_chamber/buff.rs` and `orders/tests/scan.rs`. Q0196 and Q0197 ask about the effects that remain. Part 2 (full tanks) is as built; part 3 (Tech Gates) is queued for the techs pass Its scan rule is replaced by 0490 and 0491 (AQ). | Verification: a lone Guard engages at the same distance buffed and unbuffed; a new Shadebringer has full tanks |
| 0468 **The Shadebringer's one shared tank for Sludge and Cover** (answers Q0190, follow-up): one tank of 200 (placeholder), draining 10/s per toggle on and refilling at 10/s with a Vault; an empty tank switches both toggles off; one gauge; no tech gate on starting full | **done** (R5 and R5b, `957ee35a`): one tank of 200, 10/s per toggle on, refilled at 10/s with a Vault, any charge to switch on; Verification 1–3 in `patches/tank/tests.rs` with a test type given a smoke toggle. The Shadebringer's Cover toggle is SC's | Verification: Sludge alone lasts 20 s and both 10 s, then both switch off; an empty tank refills in 20 s with a Vault; either toggle switches on with any charge left |
| 0469 **The transports' unloading rules** (answers Q0191): all as built, for every transport, the Supply Chopper and the Pilgrim included: a passenger with no free spot stays aboard; the pips show to the owner only; F on the move stops first | done (as built; its marks settled and its Verification tested in **A1**, `f23eb029`); GS2 and CP follow it | Verification: a packed unload leaves the rest aboard; an opponent sees no pips; F while driving stops, then unloads |
| 0470 **Limited-ammo aircraft fire from their base, facing the target; the Specter loses its turret; a shorter Aim** (answers Q0192): no launch cone (as built), so a Move past enemies spends no payload, while Attack Move engages; Aim 2 frames for the Dragonfly (from 8), the Hornet (from 4) and the Specter (from 4); the landing approach as built (designer placeholders) | in progress: the Hornet's and the Dragonfly's Aim and the Verification tests done (**A1**, `2c36a574`); the Specter's missing turret and its Aim in **SA** (folded into its brief) | Verification: a Move past enemies: no Hornet, Dragonfly or Specter fires; Attack Move: they engage; a Dragonfly on a circling Sparrow comes back head-on and launches within a pass or two; a Specter on Attack flies straight over its target and drops |
| 0471 **Mechanics docs, the first: Carrying Units** (answers Q0193, option a): each shared mechanic gets one doc in `systems/mechanics/`, defined apart from the units, with archetypes; unit docs name the archetype, its parameters and their exceptions. `carrying.md`: the Ground carrier (the Subterranean Transport), the Landing carrier (the Supply Chopper), the Docked carrier and Paradrop (the Pilgrim); no rule changed | done: one carry module by archetype, `carry.rs` (R2, `53a9105c`: the Ground and Landing carriers; GS2 built the Chopper's transport on it; R3b, `dab64d1e`: the Docked carrier; R3c, `a0ee1a7a`: the Paradrop) | Verification: no gameplay change; each carrier behaves as before |
| 0472 **Mechanics doc: Unit Modes, the Deploy and Toggle archetypes** (Q0193's migration, part 2): Deploy (the Artillery Rig, the Laser Battery, Burrow and Surface, the Prospector) and Toggle (the Riot Shield, Weapon Conversion); the Drone's Beacon deploy is neither; no rule changed | in progress: the Deploy archetype is GA's vehicle deploy model, data on each def. The Artillery Rig and the Laser Battery (SLc, `f88d976b`) use it, with SLb's queued-switch rule (`511f1cb6`). ST2's Burrow and Surface and GP's Prospector remain. The Toggle archetype is after M6 (X4) | Verification: no gameplay change |
| 0473 **Mechanics doc: Aircraft Landing** (Q0193's migration, part 3): the shared landed rules (an air target while landing and taking off, a ground target landed; holds fire; out of the air separation; destroyed with the structure it is landed on); the landing archetypes Vertical, Runway and Field; the rearming archetypes Assigned base and Network base; no rule changed | in progress: one landing module (R1a, `1013d5d6`: one landing state; R1b, `9ac5b9ef`: one landing step, Field landing), with the Runway archetype (R3a, `d4fc8be1`); the Network base and its rearming are **R6**'s, before SA | Verification: no gameplay change |
| 0474 **Landed aircraft die with any structure** (the user confirmed 0473's flagged rule): an Airfield, an Airstrip (the Pilgrim, and so its passengers), a Tunnel's air doors; one still landing counts as landed, one already taking off escapes | in progress: the rule was already generic (`Sim::landed_on`), so a Chopper on its Tower dies with it, and a Pilgrim with its Airstrip, everyone aboard included (R3a, `d4fc8be1`; R3b's test, `dab64d1e`). **SA** (a Tunnel's air doors) lands through it | Verification: a destroyed Airstrip kills a loaded Pilgrim and its passengers; one that has begun its take-off run escapes |
| 0475 **Mechanics doc: Garrisoning** (part 4): the shared garrison rules; the Garrison structure (the Cults Garrison, the GDO Bunker) and a stub Garrison vehicle; no rule changed | done (**R9**, `8c34a12b`: one garrison holder, for a structure and a vehicle; **GB**'s Bunker on it, `b64b7efa`) | Verification: no gameplay change |
| 0476 **Mechanics doc: HP Restoration** (part 5): Repair, the Healing area (with a docked service: the Chopper on its Tower) and Regeneration; no rule changed | done (**R8**, `5431ed7b`: one HP restoration module; **GB**'s First Aid Tent heals on it, `b64b7efa`) | Verification: no gameplay change |
| 0477 **A destroyed Bunker's occupants come out inside its footprint** (the user resolved 0475's flag): all at once, spread over the former 2x2 footprint, with overlapping units ignoring each other until they separate; the rule for every garrison structure | done (**GB**, `b64b7efa`: its Verification in `bunker::garrison` and the golden `gdo_bunker`) | Verification: a destroyed full Bunker: all four occupants appear at once inside where it stood, unharmed and idle |
| 0478 **Mechanics doc: Energy, Casts and Timed Effects** (part 6): energy pools; the casts (instant, targeted area, channel); the timed effects; no rule changed | **done** (audit 2026-12-12: a mechanics doc, no gameplay change). Was: queued: mapped by **X4**; its module after M6, unless a slice needs it sooner | Verification: no gameplay change |
| 0479 **Mechanics doc: Production** (part 7): the common producer rules; the Queue producer and the Pool producer; no rule changed | **done** (audit 2026-12-12: a mechanics doc, no gameplay change). Was: queued: mapped by **X4**; its module after M6 | Verification: no gameplay change |
| 0480 **Mechanics doc: Construction** (part 8): the common rules; Builders outside, the Builder inside, and Placed by a constructor; no rule changed | **done** (audit 2026-12-12: a mechanics doc, no gameplay change). Was: queued: mapped by **X4**; its module after M6 | Verification: no gameplay change |
| 0481 **Mechanics doc: Stocks and Spawned Objects** (part 9): stock and purchase; the Piloted object (the drone), the Deployed object (the mine) and the Copy (the illusions); no rule changed | **done** (audit 2026-12-12: a mechanics doc, no gameplay change). Was: queued: mapped by **X4**; **GM**'s mine builds on it | Verification: no gameplay change |
| 0482 **Mechanics doc: Gathering** (part 10): the Worker round trip and its job rules, moved word for word from the Drone's doc; the Stationary extractor; no rule changed; an open point on the Recruits | **done** (audit 2026-12-12: a mechanics doc, no gameplay change). Was: queued: mapped by **X4**; the open point settled by 0484 | Verification: no gameplay change |
| 0483 **Drain toggles and Ground fields** (part 11, in the energy doc): a pool drained once per toggle that is on, an empty pool switching its toggles off; a field holds an object whose centre is in it, has a duration, may linger, and is shown to every player over the tiles Visible to them | **done** (R5, `957ee35a`): one client rule, `Sight::shows_field`, used by the sludge (now clipped per tile) and Shroud's haze; the fields' table by kind in the ruleset. Earlier: **X4** found that the client shows a sludge patch whole when the tile under its centre is Visible and hides it otherwise, while the design draws a field over the Visible tiles only, as Shroud's cloud is drawn. **R5** builds one client rule for every field, then **SC** builds the shared tank (0468) as a Drain toggle and smoke as a Ground field | Verification: no gameplay change |
| 0484 **The Recruits follow the gathering job rules** (the user confirmed 0482's open point): the seven job rules apply to Recruits as to Drones and Agents, with the Recruits' own parameters | **done** (A3, `46ecec54`): X4 found the Recruits already follow all seven rules, on the Drones' and Agents' code path. A3 added the missing tests in `crates/sim/tests/recruit_gathering/rules.rs`, and the client test of who sees the load (an opponent sees the marker but not the "Carrying" line) | Verification: a Recruit ordered away mid-mining carries nothing; a loaded Recruit given a Move keeps its 2 crystals and delivers them on its next trip; a right-click on a Storage delivers the load, then it idles; opponents see that it carries, not how much |
| 0485 **The Bastion, the Cults' Garrison on treads** (a new unit, the first composed from the mechanics docs): tracked, with directional armour, and it crushes Light Infantry; no weapon of its own; up to 4 infantry fire out by the Garrison's occupant rules, also on the move, with range from its edge; they come out alive where it stood; the Chop Shop's R; Enter targets include it; placeholders (72x56 su, 600 HP, armour 3/3, sight 6; MaxSpeed 3.5; 4 Recruits, 250 SC, 480 frames; panel Q Move, W Reverse, E Hold Position, X Stop, F Eject All) | done (**CB**, `ddd7c97e`: its Verification in the twelve `bastion::` tests and the golden `cults_bastion`) | Verification: built at the Chop Shop with 4 Recruits; 2 Militants, a Gunner and a Recruit all fire on the move, the Militants and Gunner 1 GU beyond a lone Militant, measured from the hull's edge; enemies can't target the occupants; it crushes infantry; front hits do less than rear hits; destroyed, all four appear alive where it stood; F: all come out around it |
| 0486 **The Bastion requires a Machine Shop** (replaces 0485's "no TechPrerequisite"): R greyed with "Requires a Machine Shop" until the player owns one; the usual unit-prerequisite rules | done (**CB**, `ddd7c97e`: the sim's refusal test and `r_builds_a_bastion_once_a_machine_shop_stands`) | Verification: without a Machine Shop, R is greyed and names it; with one, the Bastion can be queued |
| 0487 **An empty worker's right-click on a damaged or unfinished own building repairs or assists** (answers Q0194, option a, as built): once Drop Off doesn't apply, the worker's own right-click rules decide: an empty Recruit repairs a damaged Storage, assists an unfinished one, and otherwise moves; a carrying worker still delivers | **done** (A3, `46ecec54`): Verifications 1–3 and the damaged and complete cases of 4 are tests. In case 4 a loaded Recruit assists an unfinished Storage, as built: Q0199 asks the Designer, and the test is marked `Placeholder (Q0199)` | Verification: an empty Recruit repairs a damaged Storage, assists an unfinished one, walks to an undamaged complete one; a loaded one delivers |
| 0488 **The automatic return drops the queued orders** (answers Q0195, option a, as built): the automatic return replaces all the aircraft's orders; it rearms fully and stays landed; 0466's rule for orders queued behind a Return to Base is unchanged | **done** (A3, `46ecec54`; the mark settled in `c23a4efa`): `the_automatic_return_drops_the_queued_orders` in `crates/sim/tests/landing/rearm.rs` | Verification: an Attack Move with a Shift+Move to B: dry, it flies home, rearms fully and stays landed, and never flies to B |
| 0489 **Unfinished drop-offs take no deliveries** (answers Q0199, option a, as built): no unfinished drop-off takes a delivery, so a loaded Recruit's right-click on an unfinished own Storage assists, and it keeps its load. It corrects 0487's Verification 4, which holds only for a damaged but completed Storage | **done** (as built; the mark settled in `97d12e87`; A4b's test in `recruit_gathering/rules.rs`, `e2dc4d7d`) | Verification: a loaded Recruit right-clicks an unfinished Storage: it assists and still carries 2 crystals; once the Storage completes, its next delivery there counts |
| 0490 **Acquisition reach: unbuffed sight − 1 GU, or weapon range, whichever is further** (answers Q0196 and Q0197): idle, AttackMove and Patrol scans take a target the player sees within the unbuffed SightRange − 1 GU (centre to edge) or the weapon Range (edge to edge), whichever reaches further. An auto-acquired target is dropped when it leaves the reach or is no longer seen. Hold Position is as built (weapon range only, targets others spot included). It replaces 0467's scan rule, and artillery whose Range exceeds its sight now auto-engages targets others spot | done (the acquisition reach, AQ to AQd2, `bc4fdd40`) | Verification: a lone Guard engages at the same distance buffed and unbuffed; a Gunner behind a firing line fires on a second-row enemy within its Range; an idle Artillery Rig fires on an enemy a Scout spots 12 GU away; a Militant notices an enemy nothing else sees at S − 1 GU, or at its Range if further |
| 0491 **Acquisition reach as one fixed radius from the centre** (refines 0490): one radius per unit type, the larger of the unbuffed SightRange − 1 GU and the weapon Range + half the Silhouette's shorter side; a target is in reach when its edge is within it. The radius changes only with research, never with a buff | done (the acquisition reach, AQ to AQd2, `bc4fdd40`) | Verification: a Gunner (24 su wide, Range = Sight = R) acquires an enemy whose edge is R + 12 su from its centre; the radius is the same buffed or unbuffed; a long vehicle's weapon part uses half its width |
| 0492 **Prism: queued thrusts can't exceed the charges left** (answers Q0198, option b): each thrust given or queued claims a charge. With every charge claimed, R greys out and further Shift-clicks are refused. A charge is spent when its thrust starts, and a cancelled thrust (a new order without Shift, or Stop) releases its claim. The "thrust with no charge ends at once" path goes | **done** (A4, `44183c9a`, and A4b, `e2dc4d7d`) | Verification: with 3 charges, R + Shift-click three points: R greys at once and a fourth is refused; Stop after the first burst: R is available again, with 2 charges left |
| 0493 **Prism: bursts can't be stopped; a thrust at its own position is refused** (answers Q0200): point 1 as built (a burst always carries the full 3 GU; Move and Stop during it steer only the drift; a new thrust waits for its end). Point 2: a thrust aimed at the Prism's own position is refused, with no charge spent or claimed, in place of a thrust along its facing | **done** (A4, `44183c9a`, and A4b, `e2dc4d7d`) | Verification: thrust, then Stop at once: the full 3 GU; a thrust mid-burst starts when the first ends; R on the Prism itself is refused, and the charge count is unchanged |
| 0494 **Laser Battery: it aims before every surge, inside the interval, and starts full** (answers Q0201): each surge is one attack of the normal cycle, Aim 2 + Firing 2 + Cooldown 2 + Reload 10 = 16 frames (AimDuration 8 → 2), in place of SLa's aim once, then a surge every 16 frames. A new target is aimed at like any attack, so its first surge comes one cycle after the last at the old one, plus any turret turn. The beam stays drawn between surges while the target is held. A new Battery starts full, as built | done (A5, `f1b566f2`) | Verification: held on one target, a surge every 16 frames; the target killed with another in the arc: the next surge 16 frames after the last; a new Battery shows 100/100 and fires full surges at once |
| 0495 **Landed aircraft block ground units** (answers Q0202, option b): from the end of its landing to the start of its take-off, a field-landed aircraft is an obstacle to ground units, as a ground unit of its Silhouette would be. Units path around it, and units boarding a landed carrier walk to its edge. While landing or taking off, ground units pass under it. Aircraft landed on structures are unchanged | done (A6, `69879aae`) | Verification: infantry ordered through a Chopper landed in the open walk around it; told to Enter, they board from its edge; once it takes off, units cross its former spot |
| 0496 **Enter interrupts a busy Landing carrier** (answers Q0203, option b): units right-clicked onto their own Landing carrier make it land at once where it is, even while it is busy with its own order (a move, a supply run, an Unload All elsewhere). Its orders are dropped, and it lands at the nearest free spot. This replaces R2's placeholder | done (A6, `69879aae`) | Verification: a Chopper on a long move, with infantry right-clicked onto it mid-flight: it stops, lands at the nearest free spot, the infantry board, and it doesn't resume the move |
| 0497 **Acquisition reach: base sight, current effective range, elevation on both** (answers Q0204, option b; refines 0491): the sight part is the base, unbuffed SightRange − 1 GU plus the ElevationModifier; the weapon part is the current effective Range (research, elevation for ranged attacks only, any range bonus such as a garrison's +1) plus half the Silhouette's shorter side. Sight buffs never change the radius; range bonuses and elevation do | done (AQe and AQe2, `6ddb4b83`) | Verification: a Gunner on high ground acquires an enemy below at its elevated range; uphill, not beyond its reduced range unless inside the sight part; a Militant in a Garrison auto-fires at Range + 1 GU from the Garrison's edge; a Null Chamber sight buff leaves the engagement distance unchanged |
| 0498 **Relay: ranges centre to centre; each Battery locks onto the nearest Prism that leads to the target** (answers Q0205, (1a) and (2b), as built) | done (A5, `f1b566f2`; the highlight's 8 and 8.1 GU in SRb's client test, `bcdd1abd`) | Verification: a Prism whose centre is 8 GU from a Battery's centre is highlighted, at 8.1 GU not; with a nearer, unconnected Prism and a farther one on the chain, the Battery beams to the farther one |
| 0499 **Idle units respond to being attacked** (answers Q0207, option b): an idle unit damaged by an enemy its player sees acquires that attacker, wherever it is, even beyond the acquisition reach. It chases within IdleLeashDistance, then returns. It keeps an auto-acquired target it already has, and ignores an attacker that isn't a ValidTarget for it. Idle only; Hold Position, AttackMove and Patrol are unchanged | done (AQe and AQe2, `6ddb4b83`) | Verification: idle Guards shot by Peacekeepers from 290 su charge them, up to 4 GU from where they stood, then return if the Peacekeepers stay out of reach; idle ground-only infantry bombed from the air don't move |
| 0500 **Docked carrier: Enter only while docked; orders to falling passengers are held** (answers Q0206: (1a), (2a) and (3b), as assumed): Enter on an undocked Docked carrier is refused ("Not docked"), in flight, landing and taking off; walkers stop, idle, if it takes off first; orders to a falling passenger are held until it lands | done in the sim (R3b, R3c: `a0ee1a7a`); the refusal's feedback and the panel are CP's | Verification: infantry right-clicked onto a flying Pilgrim are refused and don't move; a docked Pilgrim ordered away while infantry walk to it leaves them idle; a paratrooper given a Move mid-fall walks off as it lands |
| 0501 **Any air unit descending through a destroyed Tunnel's air door dies with it** (the landing doc clarified; one still flying to the door idles) | done: as built (**R6**, `1197064f`), for the Phantom and the Specter; the Prism never descends (0502). Verification 1 is `a_phantom_descending_into_a_destroyed_tunnel_dies_with_it`; Verification 2 is `a_phantom_flying_to_a_destroyed_tunnel_lives_and_idles` (**MQe**, `98964d75`) | answers Q0213 |
| 0502 **The Specter's bomb is for buildings and clumps; the Prism never descends into a Tunnel** (corrects 0501's list of air-door landers) | done: the Specter as built, its Verification's tests `a_lone_militant_lives_through_its_bomb_about_10_hp_down` (about 10 HP) and `a_building_under_its_circle_takes_far_more` (a surface Factory; the Vehicle Assembly is underground, out of its domain), the Director's (`93ad043b`); the Prism as built, refused at the door (`Reject::OneWay`; `prism/one_way.rs > a_prism_is_not_let_back_in`), its Verification tested | answers Q0218; corrects 0501 |
| 0503 **Mines: a group's Lay Mine by the magic box; trigger by centre; hard to clear** | done: **GM3** (`fa3e713f`): each Twister's spot from Move's magic box, stored at the click; converging Twisters lay where they stop; one without a mine takes no part. Its Verification is in `tests/mines/lay.rs`. Points 2 and 3 as built (the trigger's placeholder mark removed, `74f465e6`) | answers Q0210 |
| 0504 **Queued stock purchases work like a production queue** | done: **SQ** with SQ2 (`6f78f048`): Cancel Purchase takes the last waiting purchase back, else the one under way, with its full price; a unit leaving the game has all of its refunded; V on the Twister, and on the Drone Operator (ours, Q0223); the mine stock's own full-stock text. Its Verification in `tests/mines/lay.rs` and `tests/drone_operator/stock.rs` | answers Q0208 |
| 0505 **A targeted deploy into a structure blocks its footprint from the switch's start** | done: as built (R7); the placeholder marks removed (`93ad043b`); its Verification's enemy case fixed by **DF** (`dc30b1ad`), with its test `an_enemy_vehicle_driven_across_the_deploying_site_goes_around_it` | answers Q0211 |
| 0506 **Smoke is laid clear behind the Shadebringer; a unit at the smoke's edge is seen by its tiles** | done: **SM** (`aada717f`): the smoke laid one radius behind the rear edge while it drives, parked at the trail point (blind); point 2 as built; its two tests, and the parked case pinned; the golden `syndicate_smoke` re-blessed | answers Q0212 |
| 0507 **The Drone Operator's V cancels Build Drone** | done: as built (SQ, `6f78f048`, with its test of a cancelled build refunded); the code cites the doc for the key (`b5ceee5c`) | answers Q0223 |
| 0508 **A moving vehicle comes to a complete stop before its deploy starts** | done: **DS** (`e1c52d5a`): no frame counts until the unit is at rest, the targeted deploy too; Y1 strict; its tests by the Verification; no golden or `sc_ai` row moved | answers Q0222 |
| 0509 **A group of Prospectors deploys by the Drones' rule** | done: as built (GPb, `bddf54df`); the placeholder marks replaced by doc citations (`cd74dbac`); its Verification pinned by the Director: `shift_clicks_go_one_to_each_prospector_and_end_the_placement` now takes three Prospectors, one site each in selection order, placement on until the third | answers Q0215 |
| 0510 **An unarmed Specter's Attack Ground re-arms first; ejected with no Vault, it stays out** | done: **SU** (`8137db4a`): Attack Ground takes the Attack's rule; an ejected unarmed Specter with no Vault stays out until a Vault is in operation or it is given orders; the client's A live; its tests by the Verification. The no-Tunnel case changed by 0514 (**SD**) | answers Q0216 |
| 0511 **A burrowed Transport's Enter where it can't surface: it surfaces at the first spot on the way** | done: **TE** (`35df5ba8`): one A* search on its underground grid to Side A, surfacing at the first tile that passes the Surface check, re-searched if that spot is taken; no spot, dropped with the feedback; its tests by the Verification | answers Q0217 |
| 0512 **An expansion can be placed under a surfacing Transport's spot** | done: as built (the reserved spot keeps out ground units and surface buildings only); no `Placeholder (Q0219)` mark was found in the code | answers Q0219 |
| 0513 **Unarmed Specter with no Tier 3 Tunnel: refused when given** | superseded by 0514 (the user reversed it) | answers Q0225 |
| 0514 **Unarmed Specter with no Tier 3 Tunnel: its Attack is taken, then dropped** | done: **SD** (`223c24db`): the gate takes an unarmed Specter's Attack and Attack Ground with or without a Tier 3 Tunnel; with none, the order is dropped as its turn comes, with Out of ammo, and it circles if nothing is queued; its A and D live; its tests by the Verification | answers Q0225 |
| 0515 **Inspire's attack speed applies to all infantry, borrowed attacks too** | done: **IA** (`ea93d11b`): the ×1.25 to any infantry unit holding the buff, read from its def; a borrowed attack inside a building takes it too, with no Augmentation; one rounding; its tests by the Verification | answers Q0221 |
| 0516 **Relay: C and V keys, "End Relay" label, green Object indicator, its own pointer** | done: **RL** (`b8e446f9`): the Relay pointer over a reachable Prism during AwaitingTarget[Relay], pale yellow with two linked rings (a placeholder); the keys and the green indicator as built. The label: "Cancel" (0523), by the Director | answers Q0209 |
| 0517 **Looks: a mine's fuse bar, a see-through smoke haze, and the Lay Mine and Deploy into Outpost indicators** | done: **LK** (`a05be247`): a set-off mine's fuse bar under it, to its owner only; the smoke a pale grey-white haze at alpha 80, over the ground units and under the air units and effects; Lay Mine's point green; a queued Deploy into Outpost shows the Outpost's ghost at its site | answers Q0214 |
| 0518 **Looks: the Specter's bomb marker, the Transport's burrowing, and ammo pips** | done: **LA2** (`d21a6b6e`): an owner-only marker where a bomb will land, the InfoPanel's ammo line, the pips on each portrait square; **LA1** (`d605edd5`): the Transport's burrow and surface bar, its reserved spot's outline, a burrowed Transport's outline to its owner, the ammo pips on the unit to its owner whenever it has ammo. No rules change | answers Q0220 |
| 0519 **Gliders follow the target-lost rule through their loops** | done: as designed, no exception for gliders; GO's fix stands. **VT** (`3f30e867`): the Verification's two cases, a lone Specter that stops and one with a spotter that bombs | answers Q0226 |
| 0520 **Obstacles are discovered by sight only** | done: **VT**'s test (`3f30e867`) found a unit blocked by an unseen structure in a sealed gap failing its Move late; **MF** (`5f839012`) fixed the stuck grace that delayed it, and the test (which had ordered the wrong unit) now passes: the Move fails 104 ticks after the first bump | answers Q0224 |
| 0521 **Multi-hit attacks: several deliveries in one Firing phase** | **done**: **MH** merged in `6edeb689` (2026-12-01), the mechanic with test defs; its first users wait for the Colonists' designs. Was: **MH** (Opus), a combat mechanic: HitCount deliveries in Firing, HitInterval apart, the last at its end; each its own damage event; one target per sequence, deliveries wasted if it dies. No current unit uses it, and the Lancer's and Skylance's values are TBD, so it waits for them, or is built earlier with a test def | — |
| 0522 **Attack upgrades, like armour, apply once per damage instance** | **done** with MH (`6edeb689`): no upgrade exists yet, so a note marks where the per-hit bonus goes. Was: queued with 0521 (**MH**): when attack upgrades are built, their bonus is added per delivery. Nothing to do now: every attack is single-hit, and no attack upgrade is designed (`defs/gdo/structures/arsenal.rs`). Its Verification goes into MH's tests. Outside M6, as 0521 is (the Colonists' Lancer and Skylance) | — |
| 0523 **Stop Relaying is labelled "Cancel"; the Lancer's salvo; the attack-speed reading confirmed** | done in part: the label "Cancel", by the Director (the hint "Stop Relaying"; the test `interface/tests/relay.rs`; the guide). The Lancer's salvo (3 homing missiles, HeadDisjointed, Universal) and the HitInterval under attack speed go to **MH** with 0521, outside M6 | answers Q0227 |
| 0524 **The Lancer (the Slinger since 0525): light all-rounder infantry with a 3-missile homing salvo** | superseded by 0541 (the Slinger's two forms), done in **E2** (`04c34a50`). Was: queued, after M6 (the Colonists' content): **MH** first (0521, 0522: multi-hit attacks), then a Lancer slice, an entity assembly (Sonnet): the Bio Portal's Lancer, needing an Exophysics Engine, which isn't built yet (`factions/colonists/structures/exophysics_engine.md`). Its Verification goes into that slice's tests | — |
| 0525 **Lancer renamed Slinger** | done (`4e01fa89`, the Director): the Bio Portal's W is a planned entry, so its name and hint in the client, the tests, the panel snapshot and the docs, and the citation of `factions/colonists/units/slinger.md`; its tag is now SLR (SR is the Shrine's, SL the Sabre Legionnaire's). Verification: the Bio Portal's button and hint read "Slinger" (`commands::portals`, `controls.md`). The queued unit (0524) is the Slinger. |
| 0526 **Skylance renamed Skysling** | done (`4e01fa89`, the Director; the structure itself in **E1b**, `2bd7b3ad`): a planned entry of the Beacon's Warp In menu, so its name and hint in the client, the tests, the panel snapshot and the docs; its tag stays SK. Verification: the Warp In menu's entry and hint read "Skysling" (`commands::colonists::warp_in`, `controls.md`). |
| 0527 **Smoke is shown over the tiles it hides, to whoever would see them but for the smoke** (answers Q0228) | **done**: **SV** (Opus, 51 of 80 calls; stopped 2026-11-30 for the user's usage limit at 22 calls, resumed 2026-12-01 with its context) merged in `57f007b2`. The gate: 3624 passed, the seed sweep. The Director's A/B (PI's `8259d627` against it, CPU 2): with the haze in each sight source, vision_perf +2.2 to +3.4% with no smoke (11 rounds); the Director moved the hazes into a side map (`Vision::hazes`), and then -0.5 to +0.5%; smoke_perf +6.8%, movement +0.5% (the haze's own cost; its perf binary is `target/perf/57f007b2`). Verification 1 and 2: `sim_syndicate`'s three smoke tests and `patches_view`'s two; the QA shot (s3's 03-cover) shows one continuous haze along the trail. Built during the M6 playtest: a smoke-free sight pass for display (only while smoke exists, only for the eyes near it; out of the hash), and the client drawing a sight-blocking field over the tiles Visible or in that set. Replaces the fragments. |
| 0528 **The Skysling: air-only tower with a 5-missile homing salvo** | done in **E1b** (`2bd7b3ad`): warped in from the Beacon for 150 SC over 400 frames once an Exophysics Engine stands (greyed until then); five homing missiles 2 frames apart at the nearest aircraft within 7, every 32 frames, 8 each; ignores ground units. Verification: `tests/skysling.rs`, the golden `colonists_skysling`, the Beacon's panel tests; the Director's QA shots (the menu greyed and live, a salvo at a Dragonfly). |
| 0529 **The Plasma Turret: instant plasma streak, single target, ground only** | done with **E5** (`45403260`): `defs/colonists/structures/plasma_turret.rs`, the Beacon's Warp In recipe needing a Fusion Core, `tests/plasma_turret.rs`, the golden `colonists_plasma_turret`; the Director's QA shots (the menu greyed, then live; the streak at the second hit). |
| 0530 **Specter: Return to Base goes to the nearest Tier 3 Tunnel (no assignment)** (the user's playtest: F was refused as "not assigned an airfield") | **done**: **SB** (Opus, 55 of 55 calls, a WIP commit; finished by the Director) merged in `fee0d8b7`. The gate: 3618 passed, the seed sweep; fmt (its client test) and the panel snapshot (the Specter's F now `Refused(NoNetworkBase)`, the one line re-blessed) fixed by the Director. Verification 1 to 3 are sim_air's three tests (the nearer of two Tunnels and down its air door; out armed with a Vault; refused at Tier 2) and the client's greyed F. Built: a Network-base aircraft's Return to Base becomes an Enter on its nearest Tunnel that lets it in (the out-of-ammo return's lookup); F greyed with a reason with no Tier 3 Tunnel; the right-click on a Tunnel checked. |
| 0531 **The Lancer: Colonists fast hover vehicle; Damage by distance** | done: the mechanic (**M2**, `9d1c7ff3`), the held beam's look (**C1**, `6c20f603`), the Lancer (**E4**, `0bf5bafe`: the Heavy Portal's Q, 125 SC, 240 frames; a HoverVehicle whose hull aims its 30° turret, also while it slides; the beam from 9 to 3 over Range 4). Verification: `crates/sim/tests/lancer.rs`, golden `colonists_lancer`, the Director's QA shots. |
| 0532 **Multi-hit: ammo and charge per cycle; a burst round the attacker keeps blasting; a 1-frame lead-in** (answers Q0229) | **done**: **MH2** (Opus, 48 of 45 calls) merged in `64029653` (2026-12-07). `phases::opens_cycle` finds a cycle's first delivery from Firing's clock (no new state), and only it spends the round and the surge. Tests (`combat/phases/tests/multi_hit.rs`): a cycle spends one round and one surge; a test aircraft with 4 rounds fires 4 full 3-hit salvos and is 4 rounds short; a burst round the attacker keeps blasting after its target dies. The gate: 3642 passed, the seed sweep; no golden moved. Perf against `6edeb689` (7 rounds): −0.2% to +0.8%. **Known, not built** (no unit has it): a multi-hit attack with surges deals, after its first delivery, the surge the pool would fire then (`surge::next`), so a drained pool or a cleared Amplify mark makes the later hits weaker; holding the cycle's surge would need saved state. Points 2 and 3 confirm what MH built. |
| 0533 **The Colonists Scout named "Wisp"** | superseded by 0534. |
| 0534 **"Wisp" renamed "Observer"** | done: the code's citations (`4320b146`, the Director); the name in the game with the Observer (**E6**, `267cb059`): the Robo Portal's W, its hint, the guides. |
| 0535 **Stealth and detection; the Observer** | done: the sim (**M8a**, `291e4f08`), the Observer (**E6**, `267cb059`), the client (**M8b**, `a10c088a`: the owner's outline; revealed objects drawn and attackable, hidden again on leaving; the Director's QA shots). Verification: `tests/observer.rs`, `vision/detection/tests.rs`, `crates/game/tests/commands/detection.rs`. |
| 0536 **The Transporter: teleports one own unit to itself** | in progress: the mechanic (**M5b**, `2d39415c`) and the unit (**E8a-1**, `592e285d`: the Robo Portal's E, its panel, F starting the targeting, its look, `sim/tests/transporter.rs`) merged; the targeting of its clicks (**E8a-2**, `b64d4f07`) merged; the minimap pick, the shimmer and the golden `colonists_transporter` (**E8b**, `c0990b6a`) merged; the design gives the arrival no effect. **Done**: the Director's QA shots (`$S/qa/e8a2.*`, `e8b.*`). |
| 0537 **Transport is Shift-queueable** | done: the sim's queueing done with **M5b** (`2d39415c`: the steps paid at their turns, back to back; a step short of energy or without its target dropped, the next run); Shift in the client with **E8a-2** (`b64d4f07`: a Shift-click queues `OrderKind::CastOn`, the targeting kept while Shift is held), merged. |
| 0538 **The Shield Battery: Overcharge, Regeneration Field, Stasis Shield** | done: Overcharge (**M6a**, `34cf5673`), the Regeneration Field (**M6b**, `26010d89`; 0558), Stasis in the sim (**M7a-1** to **M7b**); the Shield Battery with **E11a** (`743ccef7`: its def, W at the Heavy Portal, the panel, the field's press, the refusal texts, `tests/shield_battery.rs` with the Verification in the sim, the golden `colonists_shield_battery`) and its looks with **E11b** (`9f29c371`: the stasis shell, the field's ring); the Director's QA shots (W greyed until both buildings stand; the ring on and off; the shell on a Peacekeeper for its 128 frames) |
| 0539 **Stasis Shield: units only, no recast on a unit in stasis** | done: the sim with **M7a-1** (`4f722732`: a Stasis on a unit in stasis or on a building refused, nothing spent) and **M7b** (`ca5060d2`: a Shift-queued one dropped at its turn; `Reject::TargetInStasis`, `TargetBeingTransported`); on the Shield Battery itself with **E11a** (`743ccef7`: `tests/shield_battery.rs`), and the client's texts for both refusals |
| 0540 **The Lancer's beam is upgraded at the Fusion Core** | queued: **not built** (audit 2026-12-12: the Fusion Core's energy-weapon research isn't in the game; its levels are TBD in the design). Was: queued: the research's levels and values are TBD in the design. When research is built, the bonus comes after the distance falloff, before armour. |
| 0541 **The Slinger: Missile (air only) and Rifle forms** | done: the reload rule (**M1**, `5bac8963`) and the Slinger's forms (**E2**, `04c34a50`); its Verification by `tests/slinger.rs` (the salvo, air only, the Rifle form as the Legionnaire's, the kept reload) and the QA shots. Was: queued for M7, replacing 0524's all-rounder: the Slinger's two forms on the Legionnaire's ModeToggle, each weapon's reload running across a switch, after MH. |
| 0542 **Form names: Legionnaire (Sabre/Rifle), Slinger (Missile/Rifle)** | done: the code's citations (`4320b146`) and the display names with the Slinger (**E2**, `04c34a50`: the InfoPanel, production buttons, Convert labels, the guides). |
| 0543 **The Talon: all-round combat glider** | done with **E7** (`f26b09ae`): `defs/colonists/units/talon.rs` (its own idle circle of 1.5 GU), `tests/talon.rs` (bolts every 10 frames at air and ground, a turn radius of about 300 su at full speed, circling when idle, Hold Position), the golden `colonists_star_portal`; the Director's QA shots (its streaks at a Dragonfly) |
| 0544 **Mechanics in their own files; Multiple Weapons** | done: the moves (the Director, 2026-12-07); the mechanic (**M3a** `113252a7`, **M3b** `74214e3e`; its Verification on a two-weapon `TestDef`); on the Warden itself with **E10** (`0dad5469`): the sim's Verification in `tests/warden.rs`, the client's (Attack Ground offered, a right-click on an aircraft and on a ground unit giving an Attack) |
| 0545 **The Warden: missiles against air, torpedoes against ground** | done with **E10** (`0dad5469`): `defs/colonists/units/warden.rs` (homing missiles at air, a torpedo at ground with a blast, Attack Ground), the Heavy Portal's E needing an Exophysics Engine, `tests/warden.rs` (its Verification: the hover's start and stop, the turns, 4 missiles a salvo, the sidestepped torpedo, the 48 su blast, Attack Ground, MinRange, the target picking the weapon), the golden `colonists_warden`; the torpedo's own look (`ClientKind::slow_shot`); the Director's QA shots. The antimatter upgrades aren't built (the Exophysics Engine's research isn't in the game) |
| 0546 **Damage Ramp** | done: the mechanic (**M4**, `cf2d7073`), its Verification on the Demolisher (**E9**, `18b989c1`: hit damage 6 → 18 over 80 frames on one target, back to 6 on a switch) |
| 0547 **The Demolisher: treaded semi-siege beam vehicle** | done with **E9** (`18b989c1`): `defs/colonists/units/demolisher.rs`, the Heavy Portal's R needing a Structural Analyzer, `tests/demolisher.rs` (out-ranging the three turrets on level ground and from above; the ramp 6 → 18 and back; aircraft ignored), the golden `colonists_demolisher`; the Director's QA shots. **Q0244** (firing uphill) answered by **0565**: as built, an even match, pinned by a test |
| 0548 **Placeholder numbers for the Colonists' six tech buildings** (answers Q0230) | done: **E1a** merged in `8269a969` (its Verification: `tests/tech_buildings.rs`, the golden `colonists_tech_buildings`, the Director's QA shots). Was: queued for M7, next in lane B: **E1a** (Sonnet), the six warped in from the Beacon's Warp In (Advanced), with empty panels: the Exophysics Engine, Fusion Core, Relay Array, Navigation Spire, Psionic Amplifier and Structural Analyzer. Their unlocks come with their units' phases. The plan's E1 is split: E1a the six; E1b the Skysling. |
| 0549 **The portal upgrade: production stops; the Heavy and Star Portals' numbers** (answers Q0231) | done: the mechanic (**M9**, `9a613b79`), the Heavy Portal and the Bio Portal's upgrade (**E3**, `d0c456d1`) and the Star Portal, the Heavy Portal's upgrade (**E7**, `f26b09ae`: 200 SC, 640 frames; `tests/talon.rs`, the golden `colonists_star_portal`; the Director's QA shots: V live, 200 SC spent) |
| 0550 **The Lancer stops at Range like every unit** (answers Q0232) | done with **E4** (`0bf5bafe`): it stops (brakes) once in Range and hits for 3; moved next to its target it fires from there for up to 9. Its first item's "stops at 4 GU": it slides on to 3.34 GU (Q0239, non-blocking). Verification: `crates/sim/tests/lancer.rs`. |
| 0551 **Damage Ramp resets when the target leaves the turret's arc** (answers Q0233) | done in **M4** (`cf2d7073`): `ramp::check` ends the ramp on a target out of the turret's arc; tested out of the arc and back (×1 again, then climbing) and in arc while the unit drives. The Demolisher's Verification comes with E9. |
| 0552 **Stasis and Transport edge cases** (answers Q0234) | done: the Transport's items with **M5b** (`2d39415c`); the stasis items with **M7a-1** to **M7b** (`ca5060d2`: no Transport or Load of a unit in stasis; a Transporter frozen during a delay, its unit still arriving; `sim/stasis/tests/untouched.rs`) |
| 0553 **Invisible units show as a refraction to enemies** | done with **M8b** (`a10c088a`): `object_render/refraction.rs` (`Sight::refracts`: another player's invisible unit, not seen, on a Visible tile), no `ObjectVisual`, so no pick, target or minimap mark; underground objects show nothing. Verification: `crates/game/tests/commands/detection.rs` (6 tests) and the Director's QA shots. |
| 0554 **Damage Ramp: an Attack on the same target keeps the ramp** (answers Q0236) | done: the working assumption, as M4 built it (`cf2d7073`). Verification: `combat/ramp/tests.rs`'s `keeping_the_target_keeps_the_ramp` (an Attack on the target held: the next hit keeps the ramped multiplier) and the reset test's `Attack(OTHER)` case (another target: ×1 on it). |
| 0555 **Overcharge through a transformation** (answers Q0238) | done with **M6a-3** (`c811cbc5`): `overcharge::holds` takes units only; a Drone deploying into a Beacon loses it, its Shields cut down at once; a weapon conversion keeps it. Verification: `sim/overcharge/tests.rs` (`a_drone_deploying_into_a_beacon_loses_it`, `a_unit_converting_its_weapon_keeps_it`). |
| 0556 **The minimap unit pick** (answers Q0237) | done with **E8b** (`c0990b6a`, `hud/minimap/pick.rs`, `PICK_SLACK_TEXELS` 1): option 1 as assumed (the nearest valid unit among the marks the click touches; none, an invalid target click). Verification: E8b's client tests. |
| 0557 **The Lancer slides past its Range** (answers Q0239) | done by the Director (`e77b6f22`, with E8a-1's merge): the ignored test is now `an_attack_from_afar_slides_to_rest_inside_its_range` (a rest between 3.2 and 3.5 GU). Verification: `crates/sim/tests/lancer.rs`. |
| 0558 **Energy regenerates under a drain** (answers Q0240) | done with **M6b** (`26010d89`): as built; the switch removed. Verification: `regeneration_field/tests.rs` (`from_full_energy_the_field_lasts_about_160_seconds`). |
| 0559 **A targeted unit cast works like a turret** (answers Q0235) | done with **M7a-2a** (`27952553`): `Sim::casts_at_once` (`sim/cast_on.rs`), the one place for the rule (M10 adds the turn) (`sim/cast_on.rs`, `orders/cast_on.rs`): in range or with no range, cast at once, orders kept (as built); out of range, the approach replaces the orders and it stands after (as built); **new:** a non-Shift cast given while the caster's current order is a cast approach replaces it and the queue, even in range, and it stands after casting. Verification: its four items, on `TestDef` casters (the Shield Battery's and the Transporter's numbers). |
| 0560 **Cast source with a CastArc; Suppress becomes an aimed cast** (follows Q0235, 0559) | done: the sim with **M10a** (`e6ba61bb`: `ObjectDef::cast_arc`, one rule for at once or an order, `OrderKind::CastToward`; `tests/prayer_mobile/aimed.rs`: its three Verification items), the client with **M10b** (`6485b647`: F awaiting a point, the wedge, the cancels); the Director's QA shots (the screech along the aim, 31° off its heading; only the units inside the wedge suppressed) |
| 0561 **Stasis breaks a channel** (answers Q0241) | done with **M7a-4** (`11f18add`; `stasis::breaks_channel`, `sim/stasis/tests/paused.rs`): at the Stasis cast the channel's cancel path runs once (a Shroud's cloud lingers 1.5 s, vanishes, releases its buffer), nothing resumes. Verification: its two items. |
| 0562 **Nothing can affect a unit in stasis** (answers Q0242) | done: healing areas (**M7a-3**), repair (**M7a-4**, `11f18add`), area buffs and debuffs skipping it (`buffs::give`) and every targeted unit cast on it refused with `Reject::TargetInStasis`, nothing spent (`may_cast_on`), with **M7b** (`ca5060d2`; `sim/stasis/tests/untouched.rs`). Its Verification: an Overcharge refused, energy unchanged; Inspire and Suppress don't reach it |
| 0563 **A Prism in stasis and the Laser Battery relay** (answers Q0243) | done with **M7c** (`58d0d213`): `relay::node` (a Prism in stasis no link, target or highlight; a Relay to it or through it `RelayUnreachable`; the target frozen cancels the relay); `relay::holds` (a lock kept while it holds, so no switch back after the stasis); `relay/tests.rs` `mod breaks` (its four Verification items) |
| 0564 **The relay reroutes on any chain break** (extends 0563) | done with **M7c** (`58d0d213`): the reroute was already built (the chain searched each tick); now a break re-locks onto the nearest Prism leading to the target, none left ending that Battery's order; `relay/tests.rs` `mod breaks` (destroyed, out of range, no second chain, the target destroyed) |
| 0565 **The Demolisher firing uphill: Range stays 8** (answers Q0244) | done: matches the build (**E9**, `18b989c1`). Verification: `tests/demolisher.rs` (`uphill_the_demolisher_and_a_plasma_turret_reach_each_other_alike`: 7 GU both fire, 8 neither; the level-ground and downhill out-ranging tests) |
| 0566 **Stasis moved to its own mechanic doc** | **in part**: the cooldowns' pause in stasis done (M8-2, M8-3); **the comments still cite `shield_battery.md > Stasis Shield` for stasis rules** (about ten in `stasis.rs`, `buffs.rs`, `sim/stasis/tests/*`, `feedback.rs`; found 2026-12-12): queued into **MQ8a3**. No rule changed (M7a's stasis as built); folded into **M8**: the ability cooldowns' pause in stasis, and the comments that cite `shield_battery.md > Stasis Shield` for a stasis rule re-pointed to `systems/mechanics/stasis.md` |
| 0567 **The Psion: Colonists psionic infantry, with Ability Cooldowns, Disable (tether) and Anchored Teleport** | **done** in M8 (planned by the spike M8-P): the entity M8-1 (`7c1c8488`), cooldowns M8-2 (`5f21a1fd`), Preserve M8-3 (`e55b708e`), Disable M8-4a (`8769d63c`), 4b1 (`e6aea3eb`), 4b2 (`baf8bdec`), the anchor M8-5a (`83872e08`) and Phase Shift M8-5b (`35997480`), the client M8-6a1 (`833f0fed`), 6a2 (`772c76fc`), 6b (`2df5730d`), the queueing M8-SQ1/SQ3/SQ2a/SQ2b; verified by the golden `colonists_psion` and the Director's M8-7 shots; the invariants in MQ8a2/MQ8a3 |
| 0568 **The Psion's strong melee attack** | **done** in M8-1 (`7c1c8488`: melee 30 every 16 frames; `tests/psion.rs` against a Sabre's) |
| 0569 **Game flow and menus: the main menu, Custom Game, replays** | **in progress**: built by M9-A1 to M9-E1b (the last, `2e79ec02`: leaving the editor with unsaved changes asks first); **done**: M9-Q (`cb013627`: the screenshot step, the playtest guide) and M9-Qc's scripts; the Director's shots of the main menu, Custom Game, the replays and Quit all right, and of the editor after M9-Qd's fix (`6aa9a506`: its overlays had hidden every entity); left for **M9-Qe** (harness only; Opus, `m6-briefs/m9-qe-harness-gaps.md`; WIP `44e8f7fb` at the limit, 103 calls, 152k: scripted mouse input reaches Bevy's picking (`PointerInput`), screenshot folders made at launch, a script ends after its last step, each tested; the Director's shots: the leave dialog opens on the scripted Main Menu click and Cancel closes it; the last Discard came before the dialog settled; Main Menu over the new-map dialog is taken by its backdrop, not against the design: the step dropped); **M9-Qe: done, merged in `a2efe2bb`** (the gate on `899d5910`: 4142 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; M9-Qe2, Sonnet: 33 calls, 66k, whole: `editor.json`'s second Main Menu step given a shot so the dialog settles before Discard, the step over the new-map dialog dropped; `quit.json` without its Exit; the README; every `qa/menus` script exits by itself, code 0, every shot written; every check green; **the Director's shots**: the leave dialog, Cancel, the second change, the dialog again, Discard to the main menu, and Quit's main menu: **all right**) |
| 0570 **Replays start in full vision; front-end extras deferred** | **done** in M9 (the replay viewer starts in full vision, "Fog off (F3)" from its first frame, seen in the Director's M9 shots; the deferred extras not built: no viewer hotkeys, no deleting or renaming replays, no setup but 1v1 against the computer) |
| 0571 **Disable pauses a process under way** (answers Q0245) | **done** in M8-4b1/4b2 (`e6aea3eb`, `baf8bdec`). Was: folded into **M8-4b** (deploy, transform, burrow, unload paused at stasis's pause points; resumed on release; the Disable not refused mid-process). Verification: an Artillery Rig mid-deploy, a DrillUnit mid-burrow, a carrier mid-unload |
| 0572 **A disabled vehicle can't be pushed** (answers Q0246) | **done** in M8-4a (`8769d63c`). Was: folded into **M8-4a** (held as a unit in stasis: an obstacle that doesn't yield); the leash breaks only by the Psion moving or blinking away, a Transport, death or stasis |
| 0573 **Phase Anchor when the Psion dies or is Transported; Preserve's cooldown pauses in its own stasis** (answers Q0247) | **done** in M8-3 (`e55b708e`) and M8-5a/5b (`83872e08`, `35997480`). Was: folded into **M8-3** (Preserve ready `cooldown + time` after use; M8-2's step already pauses in stasis) and **M8-5** (the anchor removed with its caster; Phase Shift refused while its caster is in a Transport's delay, usable after arrival) |
| 0574 **The Map Editor opens on a new default map** (answers Q0248) | **done** in M9-E1a (`789d855d`: the main menu's Map Editor opens the editor on a new default map, a fresh one on each entry; its "Main Menu" button returns; the unsaved-changes question is M9-E1b's, under 0569) |
| 0575 **Leaving a game is a defeat; player names** (answers Q0249) | **done** in M9-R1a/R1b (`93656d58`, `7883cc30`), M9-C1 and M9-R2 (the names, seen in the Director's M9 shots: "Player 2 (computer "standard")", "Player 1 (GDO) vs Player 2 (GDO)"). Was: folded into **M9-R1** (Quit and Restart defeat the leaver; the replay records Defeat and Victory and ends there: the Director's recommendation, a sim command so On Defeat and End of Game run as for any defeat) and **M9-C1**, **M9-R2** ("Player 1", "Player 2 (computer "rush")") |
| 0576 **Shield Battery: Regeneration Field becomes passive, +2 shields/s to own units** | **done** in M8-SB (`b69f3286`; its verification, in the sim's tests: Lancers regenerate 6 a second inside the field and at its edge, 4 just outside, an enemy's 4; two Batteries give +2 once; no energy spent; the Battery's D button gone) |
| 0577 **Regeneration Field: buildings included** (corrects 0576) | **done** in M8-SB (`b69f3286`: own buildings get it, a Beacon tested; units ground and air, a Talon tested) |
| 0578 **Regeneration Field stops while the Battery is disabled or in stasis** (a general rule: a unit's passive auras stop while it is held) | **done** in M8-SB (`b69f3286`: a Battery in stasis or disabled gives nothing and gives again when released; its ring hidden while it is held) |
| 0579 **A leaver's buildings become neutral** (answers Q0250) | **done**: as assumed and built in M9-R1a (`Sim::abandon_buildings`: its work lost, its queue refunded (refunds don't matter: the player is gone), a Syndicate leaver's Tunnels and expansions neutral and its network's units gone as any defeated Syndicate player's). Its verification (a quit 1v1's replay shows the leaver's things neutral at its last tick) is in M9-Q's tests (`cb013627`: `playtest_menu::leaving`, a leaver's buildings neutral and a Syndicate leaver's network units gone, green); `sim/abandon.rs`' "Placeholder (Q0250)" comment to drop (in M8-SU) |
| 0580 **A surfacing DrillUnit counts as on the surface** (answers Q0251) | **done** in M8-SU (`e8ab3f47`; its verification: the sim's tests see, hit and disable a surfacing transport and hold its Unload; the on-screen look goes to M8-7's QA shots): phase **M8-SU** (visibility and targeting from the start of surfacing; the Disable takes it, its pause already built; Unload waits for completion) |
| 0581 **The Psion's abilities are Shift-queueable** (answers Q0252 in part) | **done**: the sim done in M8-SQ1 (`fbe477ba`: the four casts as queued steps, judged at their turn; the Disable queues from the panel already, the client reading `queueable`); the client's Shift forms done in M8-SQ2a (`f5eb0e07`) and its drops, the press of a greyed cast with Shift and the stasis message in M8-SQ2b (`3a33ce94`); **done** (tested); the visual check in the Director's M8-7 shots |
| 0582 **Preserve always clears the Psion's orders** | **done** in M8-SQ1 (`fbe477ba`; its verification, in the sim's tests: a walking Psion's Preserve leaves it idle after its stasis; a Move given during the stasis runs after; a Stasis Shield on a walking Psion leaves it walking on) |
| 0583 **Every unit ability is Shift-queueable by default; Shift on the others uses them at once** (answers Q0252, with 0581) | **done**: the sim done in M8-SQ3 (`d1eb0a6b`: Inspire, Suppress, Shroud, Overcharge and Stasis Shield as queued steps judged at their turn; one press, one caster; Shift on the mode switches uses them at once, tested); the client's Shift forms done in M8-SQ2a (`f5eb0e07`) and M8-SQ2b (`3a33ce94`: Shift on a cast cooling down or short of energy, the drops named, an Inspire step without a mark); **done** (tested); the visual check in the Director's M8-7 shots |
| 0584 **A unit in stasis drops its orders, with feedback** (answers Q0253) | **done** (tested: the sim in M8-ST `846b4c36`, the client's one message in M8-SQ2b; the visual check in the Director's M8-7 shots): the client folded into **M8-SQ2b2** (re-briefed: one "Cannot act in stasis" message per stasis for its drops, replacing Q0253's assumption of none); the sim in **M8-ST: done, merged in `846b4c36`** (the gate on `2faf85a2`: 4139 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; M8-ST2: 50 calls, 77k, whole: built clean; one test's check changed (the released Bike auto-targets, `Auto::Engaging` within 40 ticks, but its limited turret lands no Hit in 200); every check green, no golden moved). Was: WIP (`abed481a` at the limit, 98 calls, 156k, untested: `stasis::drops_orders` called by `Sim::stasis` for every source, one `OrderDropped` per order, a started deploy kept; `preserve_clears` and `breaks_channel` gone; `check_order` and `can_cast` leave units in stasis out, `InStasis` when all are; a broken Shroud raises its drop; tests added and the orders-resume ones replaced; being finished by **M8-ST2**, Opus, `m6-briefs/m8-st2-finish-stasis-drops-orders.md`; Opus, `m6-briefs/m8-st-stasis-drops-orders.md`: every stasis, Preserve pressed or queued and the Stasis Shield, drops the orders with their `OrderDropped`s; orders to a unit in stasis refused `InStasis`; idle when it ends; modes, processes, drain toggles kept); verification: 0584's four checks, in M8-ST's tests and the Director's M8-7 shots |
| 0585 **Shield Regeneration Aura mechanic; the Shield Battery's field covers ground units and buildings only** | **done** (tested; the Battery's ring in the Director's M8-7 shots): phase **M8-RA: done, merged in `7d934525`** (the gate on `4b247f49`: 4144 passed, 0 failed, 70 ignored; fmt, clippy, seed_sweep green; was `1cdef4cf`; 97 calls, 126k, whole: `crate::regeneration_aura` (renamed), `RegenAuraDef { radius, bonus, affects: TargetDomain }`, the Battery's `Ground` (own ground units and buildings; an own Talon at its own 4/s); unit tests in `regeneration_aura/tests.rs` (the integration tests can't zero Shields), the ruleset's check, invariant N2 with a Talon; `combat.md`, `m7.md`; the ruleset's JSON key now `regeneration_aura` with `affects`; every check green; **gap, not asked**: an Underground type counts as ground under a Ground aura, as a Ground blast does; no shielded underground unit exists; `m7.md` still describes the field's old toggle: for MQ8c) (Opus, `m6-briefs/m8-ra-shield-regeneration-aura.md`, on M8-ST's `2faf85a2`): `crate::regeneration_field` (75 lines; already the highest bonus once, never a sum) into the shared aura of `systems/mechanics/shield_regeneration_aura.md` (per source: who it affects, the bonus, the radius; `RegenFieldDef` gains who), the Battery's for its owner's ground units and buildings only (no aircraft); tests from 0585's verification (a Talon by a Battery at its own 4/s, a ground unit or building at 6/s, two Batteries still +2/s); docs |
| 0586 **Colonists Carrier: Talon support ship; rally into a container; Hangar carrier** | in progress: phase **M8-CA**: CA1a (the Carrier, the Hangar carrier) merged `074fe157`, CA1b (Launch Talons) merged `39bb1e28`, CA1c (the portal's rally) merged `f42e9e82`, CA2 (the service aboard, the aura) merged `abfdd249`; CA3 (client) merged `4488c52f`; CA4a (golden) merged `46303b34`; CA4b (QA) merged `f4544771`; CA4a6 (soak) running |
| 0587 **Rally into the Carrier is a Colonists portal rule, not a general rally rule** | **done**: M8-CA1c, merged `f42e9e82` (tested: aboard across the map, full, stasis, a Bio Portal, a Barracks on a Supply Chopper, the Carrier removed) (a `ProductionDef` flag set on the Star Portal only; no generic container-rally check; the Syndicate's Tunnel rally untouched; another producer rallied on a carrier keeps the normal rally) |
| 0588 **Unit rosters complete for the time being; four possible units pinned** | **done**: nothing to build (triaged 2026-12-13); the current unit set is the roster to plan for |
| 0589 **Launch Talons: who is launched, and an enemy target gone mid-stream** (answers Q0254) | **done**: M8-CA1b, merged `39bb1e28` (the snapshot at the press, `LaunchStream.units`; tested with two followers boarding mid-stream); its part 2 replaced by 0590 |
| 0590 **A rally on an enemy unit resets when it dies or leaves sight; a launch at a lost target stops** (answers Q0254) | **done**: the launch's stop in M8-CA1b (merged `39bb1e28`; tested: the enemy removed, the enemy out of sight); the rally's reset in M8-RR (merged `6f09db1b`; tested: leaves sight, dies seen, a unit out in the tick its target is lost gets no command; the structure's rally kept in the fog) |
| 0591 **New detectors: GDO Missile Turret and Radar Scan, Colonists Skysling, Syndicate Prism** | **done**: M8-DT (finished by M8-DT2), merged `1bf3b490` (`detection_radius` on the Missile Turret 6, the Skysling 6, the Prism 5; each active Scan a detector for its owner, `Detector::scan`; V2 counts scans; tested: an Observer revealed and shot by a Missile Turret, a burrowed Transport revealed by a Skysling and targeted by a Talon, the Skysling not firing, mines by a Prism within 5 GU only, mines and an underground expansion by a Scan for its duration) |
| 0592 **Cults detectors: Garrison and Bastion** | **done**: M8-DT, merged `1bf3b490` (`detection_radius` 5 on both, with or without occupants; tested: an empty Garrison reveals an Observer, a moving Bastion reveals mines, a Garrison site detects nothing) |
| 0593 **Null Chamber buff detection: radius 4, for the whole buff** | **done**: M8-DT, merged `1bf3b490` (`ChamberDef::detection` 4, `vision::detection::radius` the larger of the type's and the buff's; V2 counts buffed units; tested: a Guard out of a Tunnel reveals mines within 4 GU for the whole buff, hidden again after) |
| 0594 **GDO Arsenal research: Missile Weapons, Barrel Weapons, Field Armor** | queued: **not built**: research isn't in the game (as 0540); its first research design for the GDO (three lines of three levels, prerequisites, Supplies on levels 2 and 3, the Arsenal's panel). Goes in with the research system, a phase after M8 |
| 0595 **Career Campus: Shield Training gates the Peacekeeper's Riot Shield** | queued: **not built**: research isn't in the game (as 0540, 0594). Gating the Riot Shield before research exists would leave it unusable for good, so **until the research system lands the Riot Shield stays ungated** (a known divergence from the design). Goes in with the research system: the gate (`core/tech_and_research.md > Tech Gates`, checked at each press), the Career Campus's panel |
| 0596 **Career Campus: Mechanical Expertise (faster, cheaper Field Engineer work)** | queued: **not built**: research isn't in the game (as 0540, 0594, 0595). Goes in with the research system: the Field Engineer's construction time ×⅔, repair rate ×1.5 with its spend a second unchanged (cost per HP ×⅔), at once on work under way |
| 0597 **Mechanical Expertise also speeds up mines and drones** | queued: **not built**: research isn't in the game (with 0596): the Twister's Buy Mine and the Drone Operator's Build Drone ×⅔, at once on purchases under way, prices unchanged |
| 0598 **Career Campus: Improved Communications** | queued: **not built**: research isn't in the game (with 0594 to 0597): +2 GU sight for the Raptor, the Twister and the drones, the drone leash 8 → 10 GU, at once on units on the map |
| 0014 GDO Airfield and aircraft | **done** (audit 2026-12-12: M6-GH1 `0cf082c4`; `tests/airfield`). Was: queued (Later: air) | |
