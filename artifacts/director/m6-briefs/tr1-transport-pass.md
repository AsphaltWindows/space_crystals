# Task TR1: the Subterranean Transport's pass

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The Subterranean Transport's pass: its doc (`factions/syndicate/units/subterranean_transport.md`) has been rewritten section by section, and the build still has the old unit. Build it as the doc gives it now. The parts:
- **Size and treads** (Placeholder stats: Silhouette, FullArmor, treads and TrackWidth): Silhouette 72 × 48 → **128 × 88** (a rectangle; too wide for one-tile gaps), treads 32 su each, **TrackWidth 56**. Its spin under law F (`systems/units.md > SpeedTurnRadiusMovement`, The turning law), already in the shared code, follows from its length and TrackWidth: about 123° a second at rest.
- **Above-ground handling** (Placeholder stats: above-ground movement): MaxSpeed 192, **Acceleration 128 su/s²** (top speed in 1.5 s), **Deceleration 384 su/s²** (a stop in 0.5 s), **ReverseMaxSpeed 192**. The build has the old per-frame values.
- **Underground** (Placeholder stats: underground movement; `> Burrow (ability)`): MaxSpeed 56 → **160**, with the **same** Acceleration and Deceleration and law F evaluated at 160 (about 102° a second at rest). Its path runs on drillable tiles only (`core/map.md > DefaultTilePresets`: Mountain and Water are not), which the build already does (`NavClass::Underground`); buildings, cliffs and hidden objects are not obstacles to it; it is planned for its 88 su width. **No Reverse underground** (`> No reversing underground`; `systems/units.md > DrillUnit > CanReverse`; `systems/controls/commands.md > Reverse`): the order is unavailable to a burrowed Transport, with the usual unavailable-command feedback; surfaced it reverses like any tracked vehicle.
- **Burrow and Surface** (Placeholder stats: Burrow and Surface; `> Burrowing and surfacing drive it forward one length`; `> Surface (ability)`; `> Entering the Tunnel Network loaded`; `systems/units.md > Underground Collision > Reserved while surfacing`):
  - each takes **2 s** (64 ticks), the automatic surfacing before entering a Tunnel too;
  - during each it moves **one of its lengths (128 su) straight forward**, evenly over the 2 s, drill bit leading, and ends burrowed (surfaced) there; both stay Deploy-archetype orders (queueable, uncancellable once started, the mode changing on completion); it is visible and targetable on the surface at its moving position from the start of surfacing and until burrowing completes;
  - **Burrow** is available only when the footprint one length ahead is on drillable tiles; surface obstacles ahead don't matter (it passes beneath them);
  - **Surface**'s checks (no building, ground passable for a tracked vehicle, no above-ground unit overlapping) and its **reservation** apply to the footprint **one length ahead** along its heading, not where it is;
  - an Enter on a burrowed Transport surfaces it from where it is, ending one length ahead; where that end spot fails the checks, it drives on underground towards the Tunnel and surfaces at the first spot on the way whose end spot passes.
- **The rear hatch** (`> Rear hatch`; `systems/mechanics/carrying.md > Used by`): on an Enter, infantry walk round to its **rear** and each boards on reaching its back edge, following it to its rear if it moves; Unload All places passengers on the **nearest free spots behind it**, searched from its rear outwards, behind only; with no room behind they stay aboard, even with room in front or at the sides. Unchanged: it loads and unloads above ground only, stops first when moving, capacity 4.
- **HP and armour** (Placeholder stats: MaxHP, PointArmor, FullArmor): MaxHP 300 → **275**, PointArmor 3 → **2**, FullArmor by the area rule (`systems/units.md > FullArmor`; about 39.4 at 128 × 88).
- **Kept**: sight 5 grid units, TunnelSpaceCost 3, capacity 4 (Placeholder stats: SightRange, TunnelSpaceCost, Capacity).
- **Cost and time** (Placeholder stats: Cost; `factions/syndicate/structures/vehicle_assembly.md`, its Produces list): 200 Space Crystals kept, build time 25 → **20 s** (640 ticks).

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then build and run the Transport's tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4d3b06f9b58ee25b/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'cargo test --workspace --lib -- transport underground burrow 2>&1; cargo test --workspace --test sim_syndicate 2>&1' | grep -E '^error|FAILED|^test result' > target/tr1_base.txt`

## The map
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml`. Find the program holding a test module with `grep -n 'mod <name>' crates/sim/tests/sim_*.rs`.
- The Transport's defs: `crates/sim/src/defs/syndicate/units/subterranean_transport.rs` (above ground and `SUBTERRANEAN_TRANSPORT_BURROWED`; its `LENGTH` constant feeds both its Silhouette and law F). The tracked numbers' tests: `crates/sim/tests/tracked/numbers.rs`.
- Underground: `crates/sim/src/underground.rs` (its path, `NavClass::Underground`; burrowing, surfacing, the reservation: `grep -n 'fn ' crates/sim/src/underground.rs`), and its tests (`grep -rln 'burrow\|Burrow' crates/sim/tests | head`).
- Carrying: `crates/sim/src/carry.rs` and `carry/` (Enter's target point, Unload All's spot search).
- The Reverse order's availability: `grep -rn 'Reverse' crates/sim/src/orders crates/sim/src/command.rs | head`; the client's unavailable-command feedback: `grep -rn -i 'unavailable' crates/game/src/command_ui | head`. The Transport's panel button for W is another task's; the order's availability in the sim and the feedback are yours.
- The Vehicle Assembly's list: `grep -rn -i 'transport' crates/sim/src/defs/syndicate/structures/`.
- Floats: the methods `crates/sim/clippy.toml` disallows have deterministic twins in `crate::math`.

## Your goals, in this order (one commit of your own, `TR1: the Subterranean Transport's pass`, amended after each)
1. **The base**: your first command's output.
2. **The numbers**: size, TrackWidth, above-ground and underground rates and speeds, HP, armour, build time; check sight, Tunnel Space, capacity and cost. For each number its doc still gives per frame, say what you did.
3. **No Reverse underground.**
4. **Burrow and Surface**: 2 s, one length forward, the drillable check ahead, the end spot's checks and reservation, the Enter's surfacing.
5. **The rear hatch**: boarding and Unload All.
6. **Tests** from the Verification lines below (one test each unless two share a scene):
   - its selection box and collision are 128 × 88; stopped, it turns 180° in place in about 1.5 s; from rest it reaches 192 su/s in about 1.5 s; from full speed it stops in about 0.5 s (about 48 su); a Reverse order backs it at up to 192;
   - burrowed, it reaches 160 su/s in about 1.25 s, stops in about 0.4 s, turns 180° at rest in about 1.8 s; it travels under buildings and cliffs; ordered across a Mountain or a lake, it drives round it underground; burrowed, no Reverse order can be given (refused, with the usual feedback); surfaced, Reverse backs it;
   - Burrow in the open: over 2 s it creeps one body length forward, nose first, and vanishes there; Surface: it rises over 2 s while moving one length forward and ends there;
   - parked nose-first one tile short of a building, Burrow dips it under and it ends partly beneath the building; facing undrillable ground within one length, Burrow is refused; burrowed under open ground with a building one length ahead, Surface is refused, and turned to face open ground it works and comes up one length ahead; while it surfaces, other ground units can't move onto the end spot;
   - 4 Guards in front of a surfaced Transport ordered to enter walk round and board at its back; Unload All in the open puts them behind it; its rear backed against a wall, Unload All brings nobody out, and turned round it does;
   - a fresh Transport shows 275/275; one direct Artillery Rig shell leaves it at about 23 HP; four centred Rocketman missiles destroy it and kill anyone aboard;
   - surfaced, it reveals 5 grid units; building one uses 3 Tunnel Space; it holds 4 infantry and a fifth stays outside; queueing one takes 200 Space Crystals and it rolls out 20 s (640 ticks) after production starts.
7. **Every test your change moves**: settle each from its cause (a bigger, faster Transport; a shorter burrow that moves it), and list any your change doesn't explain. Change no scene to make one pass unless the scene can't hold the new size, and then say why. Then the goldens:
   - record them with `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, then run them again without it, green;
   - make sure each golden's scene checks hold, or re-derive the ones that rest on the old Transport (say which; never open a `.json`);
   - then run `cargo test --workspace --test game replay::golden_games_play_back_in_the_client`.
8. **The docs**: `docs/` where it gives the Transport's numbers, burrowing, surfacing or unloading.
9. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` (cargo-nextest runs every program's tests in parallel) and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: PR1 (the Prospector's numbers, the Outpost's armour, and W: Reverse on the Prospector's and the Transport's panels in the client) and TV2 (eight tracked test scenes and perhaps Pursuit braking). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the test programs your change touches** (`--lib` with a filter, `--test sim_syndicate`, the one `--test` program a test lives in, `--test sim_golden`), not the whole suite: each full run holds the one lane for minutes and other agents wait behind it. `cargo fmt` runs at once, without the lane.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each goal after it. Its message names each number as built, the burrow and surface rules and where they live, the rear hatch, the tests, the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond the Transport**: the turning law itself, other units' numbers, the Tunnel's path widths (the design hasn't set them), the Transport's panel buttons in the client (another task's), upgrades, the design.
- **Automatic reversing**, anywhere: reversing is the player's alone.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words: the design-citation tests fail on a copied run of ten words and on design text after a citation.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 14 lines:
- the base;
- each number as built;
- the burrow and surface rules and the rear hatch, where each lives;
- the tests and their measurements;
- every other test that moved, its cause and what you did;
- the goldens recorded and their scene checks;
- the checks.
