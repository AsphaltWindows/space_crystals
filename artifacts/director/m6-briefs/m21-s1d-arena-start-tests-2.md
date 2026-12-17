# Task M21-S1d: finish the Arena part of a scenario and the start it gives: the tests, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M21-S1's work in progress (one commit: the types, the start, the validation; it builds, clippy clean), seed your build cache from M21-S1c's worktree, format, and build the test program, in the background:
`git cherry-pick 637606554 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-adf9d724ac895fd8b/target target && cargo fmt --all && cargo test --workspace --test sim_game --no-run 2>&1 | grep -E '^(error|warning)' -A7 | head -30`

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

## What is done (M21-S1's and S1b's commit; it builds, clippy clean: code the tests from this map, trace only what then fails)
`S/` is `crates/sim/src/`.
- **The types** (`S/scenario/arena.rs`): `ArenaStart { sides }`, `ArenaSide { faction, techs, objects }`, `ArenaObject { kind, at, facing: Rotation, orientation, occupants, energy: Option<u32> (points), augmentation }`, `ArenaOccupant`; `deny_unknown_fields`, defaults left out; side n is player n; facing R0 east, clockwise (R270 north); `radians`, `GROUND_SIDE = 64`, `ground()` (64 by 64, slots on (21, 32) and (42, 32), no spawns), `Scenario::arena(ground, start)`, `Scenario::arena: Option<ArenaStart>` (serde default, skipped while `None`).
- **The start** (`S/sim/arena.rs`, `mod arena;` in `S/sim.rs`): `Sim::start_sides` sets each side's techs and zeroes its banks before the insertion; `Sim::place(id, &ArenaObject)`, after the insertion and before `settle_start`, called from `try_new`'s lineage loop (about 153): a unit's `facing` and `prev_facing`; `set_up`: the energy (points times `ONE`, capped at `max_of`) and `augmentation::set`; `occupy`: `holding::admits` and `room` checked, the occupant inserted at the building's centre, `lower_shield_to_fire` (now `pub(crate)` in `S/sim/network/entries.rs`), then `take_off_map(.., Place::Building, true)`.
- **Validation** (`S/scenario/validate/start.rs`: `enum Source { Map, Layout, Arena(PlayerId, usize) }` in place of `from_layout`; `StartObject::arena: Option<ArenaObject>`; the layout loop skipped for a fight; `add_sides` in `start/arena.rs`). Problems (`S/scenario/problems.rs`, each with its `Display`): `ArenaSides` (two sides, one a player), `ArenaFaction`, `ArenaForeignTech`, `ArenaTechMissing`, and `ArenaObject { side, index, occupant: Option<usize>, kind, problem: ArenaProblem }`, `ArenaProblem` one of `Spawn`, `Overlap`, `Faction`, `NotPlaceable`, `NotAdmitted`, `NoRoom`, `NoEnergyPool`, `TooMuchEnergy`, `NotAugmentable`; `ScenarioProblem::arena_object()` gives one object's (side, index) for the client; the client's match (`crates/game/src/editor/objects.rs` about 169) gives `(None, None)` for the new variants.
- **The defensive structures** (`scenario::arena::placeable(kind)`): a unit; or a structure with `structure.attack`, with `occupants_fire`, or with an energy pool and `abilities` (only the Shrine, in the defs). The Shield Battery and the Laser Battery are units in the defs, so placeable as the design wants.


## The tests' map (M21-S1c's)
- **Wiring**: `crates/sim/tests/arena/main.rs` with the modules `types`, `start`, `validation`, `placeable`; `#[path = "arena/main.rs"] mod arena;` in `crates/sim/tests/sim_game.rs` (its modules in alphabetical order).
- **Setup**: `Scenario::arena(arena::ground(), ArenaStart { sides })`, `ArenaSide::new(faction)`, `ArenaObject::new(kind, SpawnAt::Point(..) or SpawnAt::Tile(..))`; started with `TestSim::new`, checked at tick 0. A tile is 64 su. Models: `crates/sim/tests/combat_range.rs` about 7 to 64 and 160 to 172 (elevation, Hold), `crates/sim/tests/arsenal_research/weapon_lines.rs` about 21 to 60 (hits) and 312 to 319 (`weapon_damage` through `sim.research()`), `crates/sim/tests/determinism.rs` about 90 to 112 (the replay).
- **What each start check reads**: the facing, `Object::facing` (R270 gives minus pi/2); the energy, `sc_sim::energy::of(o)` in points, `energy::start(kind)` the normal start; augmentation, `o.augmentation`, and `o.hp == o.max_hp_with(sim.research())`, above `o.max_hp()`; occupants, `sim.held_in(bunker)[i].object`, `riot_shield::mode(&held.object)` Lowering or Lowered (`ObjectKind::PeacekeeperShielded` is the shield up, `Peacekeeper` down); the banks, `player.banks() == Banks::default()`; an aircraft (a Hornet), `!landing::down(o)` and `o.aircraft.ammo == aircraft::def_of(kind).max`.
- **The raised patch**: `Map::set_corner_heights` (`crates/sim/src/map/edit.rs` about 73), the corners at 1: a plateau on tiles x 28 to 32, y 28 to 36; a Missile Turret (1 by 1) on tile (32, 32); a Peacekeeper below it to the east, on Hold, (Range minus 1) grid units from x 2112: it fires; 1 su further, it doesn't.
- **Validation** (`Scenario::validate()`): blocked ground, a tile set to `TilePresetId::WATER` (or `MOUNTAIN`); units overlapping or under a footprint come as `Spawn(OverlapsUnit)`, `Spawn(Blocked)`, `Spawn(CoversUnit)` through `misplaced` (`crates/sim/src/scenario/validate/start.rs`); each problem's test checks `arena_object() == Some((side, index))` where it names an object.
- **The defensive structures' table**: in, the GDO's Bunker and Missile Turret, the Syndicate's Laser Turret, the Cults' Garrison and Shrine, the Colonists' Plasma Turret and Skysling; every other structure out; the table covers every faction structure in `ObjectKind::ALL`. The First Aid Tent heals infantry in a fight but is none of the design's three kinds: out, its row marked `Placeholder (Q0302)` while the question is open.

## Goals, in this order (amend your commit after each)
1. **The tests**, by the map above, each run by name as you write it:
   - the types: an `ArenaStart` with every field set goes through serde JSON and comes back equal; a scenario's JSON from before still loads;
   - the start, each piece: a Rocketman placed facing north starts facing north; a Disciple placed at 200 energy starts with 200 (the design's check), and one with no energy given at its normal start; a Gunner with both augmentations starts with both, its HP at its raised maximum; a Bunker with two Peacekeepers holds them, their shields lowered, and they fire from it at an enemy in range; a side's techs act on its units from the start (a weapon level's damage); the ground is 64 by 64 tiles of open ground with nothing on it but the sides' objects; the raised patch (the design's check); a placed aircraft starts in the air, fully armed; the banks are at 0; an Arena game recorded as a replay plays back to the same hashes, and the same scenario started twice gives the same hash;
   - validation: one test per problem, each naming its side and index;
   - the defensive structures' table.
   A test that fails because the start or the validation is wrong: trace it; a fix of a few lines in `crates/sim/src/sim/arena.rs` or `crates/sim/src/scenario/validate/start/arena.rs` is yours, said in your report; anything larger, report it with a map.
2. **The docs**: `docs/architecture/sim-scenarios-and-tests-setup.md` gets a section on the Arena part (what it holds, how the start uses it, what validation checks).
3. **The checks** (below).

**No golden may move and no existing test's expectation may change**: an Arena part that is `None` changes nothing, so a failure is a fault in the change.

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
- the build: what needed fixing;
- the tests, each group green or not, and anything in the start or validation they found wrong;
- the docs;
- the checks, each green or not;
- any gap;
- what is left, if anything, as a map for the next agent.
