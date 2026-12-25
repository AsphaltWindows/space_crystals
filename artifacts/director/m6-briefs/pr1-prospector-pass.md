# Task PR1: the Prospector's numbers pass, and W: Reverse on two panels

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The rest of the Prospector's numbers pass (its movement numbers and size are built already), and Reverse on two custom panels. Six design changes:
- **Armour** (`factions/gdo/units/prospector.md`, Placeholder stats: PointArmor; `factions/gdo/structures/outpost.md`, Placeholder stats: PointArmor, FullArmor): the Outpost's PointArmor 1 → 2, its FullArmor by the area rule (`systems/units.md > FullArmor`, about 128.7); the Prospector keeps PointArmor 2 (FullArmor by the area rule at 160 × 104, about 58.1).
- **MaxHP 300** kept (`factions/gdo/units/prospector.md`, Placeholder stats: MaxHP); damage carries into the Outpost (600 minus the damage taken).
- **Sight 6 grid units** kept, **Deploy into Outpost 4 → 5 s** (160 ticks) (`factions/gdo/units/prospector.md`, Placeholder stats: SightRange, Deploy; `> Deploy into Outpost (ability)`): permanent, targeted, uncancellable once started; the build area grows only when it ends.
- **Cost 200 Space Crystals + 8 Supplies, 25 s** (800 ticks) (`factions/gdo/units/prospector.md`, Placeholder stats: Cost; `factions/gdo/structures/factory.md`, its Prospector line): both paid at queueing, both refunded on cancel; it can't be queued without the 8 Supplies.
- **Unit Control 3, freed when deploying starts** (`factions/gdo/units/prospector.md`, Placeholder stats: UnitControlCost; `factions/gdo/structures/factory.md`; `factions/gdo/overview.md > Unit Control`, its exception note): UnitControlCost 2 → 3, reserved when production starts as for every unit. **A new rule**: its 3 Unit Control is freed on the first tick of its Deploy into Outpost, not when the Outpost appears, and freed room starts a waiting production at once. Destroyed before deploying, it frees it on death as usual. The Outpost costs none. The Colonists Drone's Beacon Capacity during deployment (`factions/colonists/economy.md > Beacon Capacity during deployment`) is the same idea, if the build has it, reuse its shape.
- **W: Reverse on two custom panels** (`factions/gdo/units/prospector.md`, Panel; `factions/syndicate/units/subterranean_transport.md`, Panel; `systems/controls/interface.md`, AwaitingTarget[Reverse]): the Prospector's panel is Q Move, W Reverse, X Stop, R Deploy into Outpost; the Subterranean Transport's is Q Move, W Reverse, X Stop, R Burrow / Surface, F Unload All, with W **hidden while it is burrowed and while it is surfacing**, back once surfacing ends. W enters AwaitingTarget[Reverse], as on the other treaded vehicles' panels.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then build and run the Prospector's and the panels' tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4d3b06f9b58ee25b/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'cargo test --workspace --lib -- prospector outpost production command_ui 2>&1' | grep -E '^error|FAILED|^test result' > target/pr1_base.txt`

## The map
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml`. Find the program holding a test module with `grep -n 'mod <name>' crates/sim/tests/sim_*.rs`.
- The Prospector: `crates/sim/src/defs/gdo/units/prospector.rs` (its `unit_control_cost` ~40, its `VehicleDeploy` ~42, its def test ~87). The Outpost: `crates/sim/src/defs/gdo/structures/outpost.rs`. The Factory's list: `crates/sim/src/defs/gdo/structures/factory.rs` (or where `grep -rn 'Prospector' crates/sim/src/defs/gdo/structures/` finds it).
- Deploying: `crates/sim/src/deploy.rs` (the vehicle deploy, its targeted form). Unit Control: `ArmyResource::UnitControl` and the production queue (`crates/sim/src/production/`, `queue.rs`), and where a unit's death frees it (`grep -rn 'UnitControl' crates/sim/src/production crates/sim/src/player.rs`).
- FullArmor's area rule: `crates/sim/src/combat/` (`grep -rn 'fn full_armor\|area' crates/sim/src/combat/*.rs`).
- The panels: `crates/game/src/command_ui/interface/templates/gdo.rs` and `gdo/`, `templates/syndicate.rs` and `syndicate/` (the Transport's, with its Unload All), `templates/parts.rs` (the shared parts; ~225 the deploy buttons). How the other treaded vehicles get W: Reverse: `grep -rn -i 'reverse' crates/game/src/command_ui/interface/templates/`. AwaitingTarget[Reverse] resolution: `crates/game/src/command_ui/resolution.rs` ~408.
- Floats: the methods `crates/sim/clippy.toml` disallows have deterministic twins in `crate::math`.

## Your goals, in this order (one commit of your own, `PR1: the Prospector's numbers pass; W: Reverse on its and the Transport's panels`, amended after each)
1. **The base**: your first command's output.
2. **The numbers**: the Outpost's PointArmor and FullArmor, the Prospector's FullArmor if the build doesn't take it from the area rule, Deploy 5 s, cost 200 + 8 Supplies, build time 25 s, Unit Control 3. HP 300 and sight 6 stay; check them.
3. **The Unit Control rule**: freed on the first tick of Deploy into Outpost; a waiting production starts at once; freed on death if it never deployed; never taken back.
4. **The panels**: W: Reverse on the Prospector's and the Transport's, hidden on the Transport while burrowed or surfacing.
5. **Tests** from each change's Verification:
   - a single-target hit on an Outpost does 2 less; a blast on it subtracts about 128.7 × the fraction of the blast circle it covers;
   - a fresh Prospector shows 300/300; a direct Artillery Rig shell destroys it; a Prospector at 200/300 deploys into an Outpost at 500/600;
   - ordered to deploy at a site, it drives there, deploys for 5 s (160 ticks), then is an Outpost; the GDO build area grows only after the 5 s; it reveals 6 grid units;
   - queueing one takes 200 Space Crystals and 8 Supplies; with 7 Supplies it can't be queued; it rolls out 25 s (800 ticks) after production starts; cancelling refunds both;
   - building one raises used Unit Control by 3; the moment deploying begins it drops by 3, not 5 s later; a Factory queue waiting for 3 Unit Control starts production on that tick; a Prospector killed before deploying frees its 3;
   - in the client: a selected Prospector's W is Reverse and a click backs it there; a surfaced Transport's W is Reverse, burrowed it has no W, surfaced again W returns.
6. **Every test your change moves**: settle each from its cause (a longer deploy, a cheaper Prospector), and list any your change doesn't explain. Change no scene to make one pass. Then the goldens:
   - record them with `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, then run them again without it, green;
   - make sure each golden's scene checks hold, or re-derive the ones that rest on the old numbers (say which; never open a `.json`);
   - then run `cargo test --workspace --test game replay::golden_games_play_back_in_the_client`.
7. **The docs**: `docs/` where it gives the Prospector's numbers, its deploy or Unit Control's release.
8. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` (cargo-nextest runs every program's tests in parallel) and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: TR1 (the Subterranean Transport's pass: its numbers, burrowing, surfacing, rear hatch; it doesn't touch the client's panels) and TV2 (eight tracked test scenes and perhaps Pursuit braking). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the test programs your change touches** (`--lib` with a filter, the one `--test` program a test lives in, `--test sim_golden`), not the whole suite: each full run holds the one lane for minutes and other agents wait behind it. `cargo fmt` runs at once, without the lane.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each goal after it. Its message names each number as built, the Unit Control rule and where it lives, the panels, the tests, the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond these changes**: the Prospector's movement numbers or size, the Subterranean Transport's numbers or behaviour (another task builds them; only its panel's W is yours), other units' numbers, upgrades, the design.
- **Automatic reversing**, anywhere: reversing is the player's alone.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words: the design-citation tests fail on a copied run of ten words and on design text after a citation.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the base;
- each number as built; the Unit Control rule (where it lives, how a waiting production hears of it);
- the panels;
- the tests and their measurements;
- every other test that moved, its cause and what you did;
- the goldens recorded and their scene checks;
- the checks.
