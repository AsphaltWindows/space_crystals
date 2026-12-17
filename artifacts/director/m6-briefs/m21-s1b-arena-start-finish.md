# Task M21-S1b: finish the Arena part of a scenario and the start it gives

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M21-S1's work in progress (one commit: the types), seed your build cache from its worktree, and build, in the background:
`git cherry-pick aa0db0d21 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-adee0830296e0611f/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`
Expected: one warning, `radians` unused (the start will use it).

## The design (cite locations, never quote)
- `core/arena.md` (Setup; Vision and energy): read it whole, it is 38 lines (`artifacts/designer/design/core/arena.md`). The Arena is a test mode for fights: two sides, each with a faction, their units and defensive structures placed by hand, their research set, played by the player against a combat AI.
- The sections you build: `core/arena.md > Setup` (No map, and the terrain the player shapes with the map editor's tools; Placement by hand, its Facing; What can be placed, its occupants and aircraft; A side starts with no resources; Research per side) and `core/arena.md > Vision and energy` (Casters' starting energy).

## What the Director decided (technical)
- **The arena's ground** (`core/arena.md > Setup`; its size is the Director's) is the setup's own terrain, a `MapDef`:
  - it starts as a flat, open map of 64 by 64 tiles, every tile open ground at one height, with no objects, and two slots (start positions a third of the way in from the west and east edges, the camera's start at the middle); the sim makes it (`scenario::arena::ground()`);
  - the player may then shape it with the map editor's terrain tools (high ground, cliffs: the client's, a later phase), so the sim takes the ground as given: `Scenario::arena(ground: MapDef, start: ArenaStart) -> Scenario` makes the whole scenario: the ground, a `GameSetup` with the two sides' factions at slots 1 and 2, and the Arena part;
  - a ground has no spawns, no Starting Layouts and no symmetry.
- **A fight is an ordinary game** built from a `Scenario` with an Arena part: `Scenario { map, setup, arena: Option<ArenaStart> }`. It has a serde default and is left out when `None` (`skip_serializing_if`), so old replays and goldens stand unchanged.
- **`ArenaStart`**, in a new `crates/sim/src/scenario/arena.rs`. It holds one side per player (the player at a map slot):
  - The side's **techs**: a `BTreeSet<Tech>`, each tech's requirements included (`TechDef::requires`, a line's lower levels among them).
  - The side's **objects**. Each has:
    - its kind;
    - for a unit, its point and facing; for a structure, its tile and orientation (`SpawnAt`, `BuildingOrientation`, as `Spawn` has them);
    - for a structure, its occupants: each a unit kind with its own energy and augmentation;
    - for a caster, its energy in points (`None` is the kind's normal start);
    - for a Cults unit, its augmentations (`Augmentation`, none by default).
  - All serde with `deny_unknown_fields`; defaults are left out.
- **The start of an Arena scenario**:
  - No Starting Layout is placed, and the ground has no spawns of its own.
  - The sides' objects are created, structures complete and in operation as spawns are.
  - Each side's techs are in `Player::techs` before any object is inserted, so creation-time effects follow.
  - After insertion and before `settle_start`:
    - each unit's facing (`facing` and `prev_facing`);
    - each caster's energy;
    - each Cults unit's augmentation (`augmentation::set`);
    - each structure's occupants, created and taken in through the entry path's checks and steps: admitted, room, a Peacekeeper's shield lowered, `take_off_map(.., Place::Building(b), true)`.
  - Each side's bank starts at 0 of everything.
  - An aircraft starts in the air, fully armed.
- **Validation** (`Scenario::validate`). Each problem names the side and the object's index. It catches:
  - a unit on blocked ground, overlapping another unit, or under a footprint;
  - a structure off the map, off flat ground where its kind needs flat ground, or overlapping;
  - a kind from another faction than the side's;
  - occupants that a structure doesn't admit, or more than it has room for;
  - energy for a kind without a pool, or above its maximum after the side's research;
  - augmentation on a kind that can't take it;
  - a tech from another faction's research, or one whose requirements are missing.
  - a structure that isn't a defensive one (`core/arena.md > Setup`, What can be placed: a structure with a weapon of its own, one whose occupants fire from inside, or an energy structure that acts on units in a fight: the Shield Battery, the Laser Battery, the Shrine). One predicate in the arena module; its test is a table, each faction's placeable structures listed by kind from the defs against the design's criteria, so a new structure must be placed in or out on purpose.

  The client will ask for one object's problems, as the map editor's Layout tool does (`crates/game/src/editor/layouts/check.rs:184-244`), so keep each problem tied to its object.
- **Not yours**: the Arena's rules (full vision, power, the end of a fight: the next phase's `SimConfig` flags), prices, the client, the computer players.

## The map (from a survey of the code: line numbers drift; code from it, don't trace first; trace only what then fails)
`S/` is `crates/sim/src/`.
- **The start**:
  - `Sim::try_new` (`S/sim.rs:153-166`) takes `Scenario::start_objects` (`S/scenario/validate/start.rs:45-142`).
  - Those are the map's `Spawn`s (`S/scenario/mapdef.rs:200-211`), then each player's Starting Layout (`start.rs:92-122`; a layout's Cults units get their Hall's lineage, 152-161).
  - Then `insert_object`/`new_object` (`S/sim.rs:420-485`) and `settle_start` (`S/sim/navigation.rs:34-49`). `Sim::empty` is at `S/sim.rs:175-205`.
  - Each player needs a slot of its own (`start.rs:52-58`).
  - `Scenario` (`S/scenario.rs:61-66`), `GameSetup` (`S/scenario/setup.rs:18-26`) and `SimConfig` derive serde with `deny_unknown_fields`.
  - A replay is the scenario and the inputs (`S/replay.rs:41-62, 217-219`).
- **What refuses the map's own spawns**: `OwnedOnSkirmishMap` (`S/scenario/validate.rs:198-200`); symmetry, checked against each spawn's images (57-61); complete Starting Layouts on Skirmish maps. The Arena's objects are a list of their own, so none of these apply to them.
- **Structures and units**:
  - Structures come out complete and in operation (`S/sim/capabilities.rs:133-147`).
  - Units are checked by `paths::misplaced` (`S/paths/misplaced.rs:21-70`). `place_spawn` (`S/scenario/validate.rs:207-225`) places a spawn.
  - A unit is created facing east (`S/object.rs:316-324`; `facing: f32`, `prev_facing`, 48-49). Setting both is enough, since a turret's aim is relative to its base (`S/combat/turret.rs:53-55`). Models: `put_on_map` (`S/sim/network.rs:168-181`) and `TestSim::face` (`S/testing.rs:256-267`).
- **Occupants**:
  - They are held in `Sim::held` as `Held { object, place: Place::Building(b), since, entered, .. }` (`S/network.rs:68-112`).
  - Entering is `room(b) > 0`, then `lower_shield_to_fire`, then `take_off_map(unit, Place::Building(b), true)` (`S/sim/network/entries.rs:286-311`). `take_off_map` (`S/sim/network.rs:115-159`) is `pub(super)`.
  - The checks are `holding::admits` (`S/holding.rs:70-81`) and `Sim::room` (`S/sim/holding.rs:86`).
  - The Bunker holds GDO infantry (4); the Garrison holds the Recruit, Militant, Gunner and Disciple (4).
  - A test that puts a unit in a Bunker: `S/sim/tests/healing.rs:200-212`.
- **Research**:
  - `Player::techs: BTreeSet<Tech>` (`S/player.rs:73-74`). Each level of a line is its own tech (`S/defs/research.rs:25-126`; `ResearchLine::techs` 439-508; `TechDef` 573-607).
  - Creation-time effects: `S/sim.rs:463-478`, `S/energy.rs:216-219`, `Fresh::players`. `give_tech` (`S/sim/producers/research.rs:152-200`) is for completion during a game: not needed at the start.
  - Techs have no faction field: a faction's techs are its structures' `StructureDef::research.techs` (`S/defs/structures/research.rs:16-27`).
- **Energy**: `Object::energy: Option<u32>` in `energy::ONE` units (`S/object.rs:141-152`); `energy::start`, `max_of` and `units` (`S/energy.rs:50-64`).
- **Augmentation**: `Object::augmentation: Augmentation { constitution, metabolism }` (`S/object.rs:139-140`; `S/augmentation.rs:85-93`); `augmentation::set(o, aug, research)` (`S/augmentation/stats.rs:342-351`, `pub(crate)`); `is_augmentable` (68-70).
- **Tests** live in modules of the sim's test programs. Yours is `crates/sim/tests/arena/`, a module of `sim_game` (`crates/sim/tests/sim_game.rs`).

## What is done (M21-S1's commit, coded from this map: don't trace first; trace only what then fails)
`S/` is `crates/sim/src/`. The workspace builds; no test written yet.
- **The types** (`S/scenario/arena.rs`): `ArenaStart { sides }`, `ArenaSide { faction, techs: BTreeSet<Tech>, objects }`, `ArenaObject { kind, at: SpawnAt, facing: Rotation, orientation, occupants, energy: Option<u32> (points), augmentation }`, `ArenaOccupant { kind, energy, augmentation }`; all `deny_unknown_fields`, defaults left out. Side n is player n. Facing is a `Rotation` (R0 east, clockwise: R270 is north), as `core/arena.md > Setup` turns objects (as structures in the map editor, east until turned). `radians(Rotation)` (`pub(crate)`), `GROUND_SIDE = 64`, `ground()` (64 by 64, a Custom map, slots on (21, 32) and (42, 32), the camera in the middle, no spawns) and `Scenario::arena(ground, start)`. `Scenario::arena: Option<ArenaStart>` (serde default, skipped while `None`); re-exported from `scenario.rs` and `lib.rs`; `arena: None` added at the 12 `Scenario { .. }` literals.
- **The start, M21-S1's map**: `Sim::try_new` (`S/sim.rs` about 153). Before the insertion, each side's techs into `Player::techs` and the banks zeroed (`Player::set_banks`, `S/player.rs`). `StartObject` (`S/scenario/validate/start.rs` about 21) gets `arena: Option<ArenaObject>`. After the insertion and before `settle_start`: the facing into both `facing` and `prev_facing`; the energy, points times `energy::ONE`; `augmentation::set(o, aug, Research::new(&players))`; occupants: `insert_object` at the building's centre, their energy and augmentations set, `holding::admits` and `self.room(b) > 0` checked, then `take_off_map(id, Place::Building(b), true)`. All of it in a new `S/sim/arena.rs` (a child of `sim`, so it reaches `take_off_map`). A Peacekeeper going in lowers its shield as `lower_shield_to_fire` does (`S/sim/network/entries.rs`, private): make that one function `pub(crate)` and call it; don't copy it. Aircraft need nothing: a new one is airborne (`landing: None`) with full ammunition.
- **Validation, M21-S1's map**: in `start_objects` (`S/scenario/validate/start.rs` about 46), when `arena` is `Some`, skip the layout loop (about 92 to 122) and add the sides' objects through `place_layout_object` and `occupied.take`; generalise `from_layout` into a source enum, so the `misplaced` problems (about 125) name the side and the index. The checks in a new `S/scenario/validate/start/arena.rs`: the faction (`def().faction`); occupants (`def().doors()`, its `accepts` and `capacity`); the energy maximum (the kind's MaxEnergy plus `tech_effects::capacity`, `Effect::Capacity` of Energy, over the side's techs' effects, `S/energy.rs` about 75); augmentation (`augmentation::is_augmentable`); a tech's faction (the faction's structures' `structure.research.techs`); its requirements (`requires`, in the set); the number of sides and each side's faction against the setup. New `ScenarioProblem` variants in `S/scenario/problems.rs`, each with its `Display`; the client's matches follow.
- **Tests**: `mod arena;` in `crates/sim/tests/sim_game.rs` (with `#[path]` for a directory).

## Goals, in this order (amend your commit after each)
1. **The types' tests**: an `ArenaStart` with every field set goes through serde JSON and comes back equal; a scenario's JSON from before still loads.
2. **The start**, as decided. Tests, each piece:
   - a Rocketman placed facing north starts facing north;
   - a Disciple placed at 200 energy starts with 200 (the design's check), and one with no energy given starts at its normal start;
   - a Gunner with both augmentations starts with both, its HP at its raised maximum;
   - a Bunker with two Peacekeepers holds them, their shields lowered, and they fire from it at an enemy in range;
   - a side's techs act on its units from the start (say, a weapon level's damage);
   - the ground is 64 by 64 tiles of open ground with nothing on it but the sides' objects;
   - on a ground with a raised patch (made as the map editor's terrain tool makes high ground, `crates/sim/src/map/edit.rs`), a turret placed on the high ground, and a unit attacking it from below fires at its Range minus 1 (the elevation rule as built: the design's check);
   - a placed aircraft starts in the air, fully armed;
   - the banks are at 0;
   - an Arena game recorded as a replay plays back to the same hashes, and the same scenario started twice gives the same hash.
3. **Validation**, each problem with a test.
4. **The rest**:
   - the docs: `docs/architecture/sim-scenarios-and-tests-setup.md` gets a section on the Arena part (what it holds, how the start uses it, what validation checks);
   - the full run, the checks.

   **No golden may move and no existing test's expectation may change**: an Arena part that is `None` changes nothing, so a failure is a fault in your change.

## Checks, once each at the end
- The full run, first: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`; again at the end, green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch. It edits `S/scenario/validate.rs`, `S/paths/misplaced.rs` and `S/sim/network/entries.rs`: in those, nothing but making `lower_shield_to_fire` `pub(crate)`. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-S1: the Arena part of a scenario and the start it gives`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The rules** (vision, power, the end of a fight), **prices**, **the client**, **the computer players**: other phases'. **Any number** in the defs.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the start: each piece, and anything that needed more than the map said;
- validation: the problems, the defensive structures' predicate;
- the tests, each green or not;
- the docs;
- the checks, each green or not;
- any gap.
