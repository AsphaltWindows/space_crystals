# Task TV1: tracked top speeds and the turning law F

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
Two design changes to tracked vehicles (SpeedTurnRadiusMovement), built together because the second rests on the first's numbers:
- **Top speeds**: every tracked vehicle's MaxSpeed and ReverseMaxSpeed as its doc gives them (160 su/s at least; the Subterranean Transport above ground and the Hand of Heaven 192), and the Artillery Rig's Acceleration (about 106.7 su/s²) and Deceleration (320 su/s²). ReverseMaxSpeed equals MaxSpeed unless a unit's doc gives a slower one.
- **The turning law F** (`systems/units.md > SpeedTurnRadiusMovement`, The turning law, its spin-rate bullet and the TrackWidth, SpinFactor and Placeholder TrackWidth items): the spin rate when stopped comes from the vehicle's **length** and its length-to-track-width ratio, with a per-vehicle SpinFactor (3 by default) and the Limit 3. The code still uses the law it replaces, `2 × MaxSpeed ÷ TrackWidth` (`MovementAttrs::spin_rate`). The sharpest turn at speed v (SpinRate × (1 − |v| ÷ MaxSpeed)) and everything built on the spin rate follow: the corner choice's speeds (`movement/tracked/corner.rs`), the speed plan (`movement/tracked/plan.rs`), the creep.

The tracked vehicles: the Artillery Rig, Prospector (GDO), Demolisher, Shield Battery (Colonists), Bastion, Hand of Heaven (Cults), Laser Battery, Subterranean Transport above ground (Syndicate). Each one's doc (`factions/<faction>/units/<unit>.md`, its SpeedTurnRadiusMovement lines) gives its numbers. **The Prospector's own numbers are not yours**: the Designer is still setting them (its size, armour, TrackWidth and rates), and another task builds them. Law F reaches it through the shared code. Update its def test's spin figure to what the law gives at its present numbers, and change nothing else of it.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then build and run the tracked tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0126ad79a3aafdb4/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'cargo test --workspace --lib -- defs:: 2>&1; cargo test --workspace --test sim_movement -- tracked vehicles 2>&1' | grep -E '^error|FAILED|^test result' > target/tv1_base.txt`

## The map
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml`. Find the program holding a test module with `grep -n 'mod <name>' crates/sim/tests/sim_*.rs`.
- `crates/sim/src/defs/units/movement_attrs.rs`: `MovementAttrs::SpeedTurnRadius` (its fields, ~47) and `spin_rate` (~195). Law F needs the vehicle's length (its Silhouette's) and SpinFactor: decide how they reach `spin_rate` and keep one source for each number.
- The defs: `crates/sim/src/defs/{gdo,colonists,cults,syndicate}/units/<unit>.rs`. A deployed or underground form keeps its own rules (a deployed Rig or Laser Battery doesn't turn its hull; the Transport underground is a DrillUnit).
- `crates/sim/src/movement.rs` (~115, ~126: where the spin rate is read), `movement/tracked.rs` (the tread law: `rate`, `reaching`, `approach`), `movement/tracked/corner.rs`, `movement/tracked/plan.rs`.
- `docs/movement.md` 6.11 and 6.12 describe the tracked turns as built.
- Floats: the methods `crates/sim/clippy.toml` disallows have deterministic twins in `crate::math`.

## Your goals, in this order (one commit of your own, `TV1: tracked top speeds and the turning law F`, amended after each)
1. **The base**: your first command's output.
2. **Law F** in the shared code, with SpinFactor per vehicle (3 unless its doc gives another) and TrackWidth from each doc (¾ of the Silhouette's width where a doc gives no tread). Nothing else of the turning law changes.
3. **The numbers**: each tracked vehicle's MaxSpeed, ReverseMaxSpeed, Acceleration, Deceleration, TrackWidth and SpinFactor as its doc gives them now (not the Prospector's: see above). For each number a doc still gives per frame, convert it as the doc says or keep it, and list it.
4. **Tests** from the two changes' Verification and the docs' own figures:
   - on a long straight each tracked vehicle tops out at its MaxSpeed, and on a Reverse leg at its ReverseMaxSpeed;
   - a stopped Artillery Rig turns a full circle in about 3.8 s, turns about 48° a second at half speed, and drives a straight line at full speed;
   - each spin figure a doc gives (the Rig's 95° a second, the Laser Battery's, Bastion's, Shield Battery's and the others' where their docs give one) as a def test, from the law, with the doc's rounding as the tolerance.
5. **Every test your change moves**: settle each from its cause (a faster vehicle arrives sooner; a slower spin takes longer), and list any your change doesn't explain. Change no scene to make one pass. Then the goldens:
   - record them with `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, then run them again without it, green;
   - make sure each golden's scene checks hold, or re-derive the ones that rest on the old speeds (say which; never open a `.json`);
   - then run `cargo test --workspace --test game replay::golden_games_play_back_in_the_client`.
6. **The docs**: `docs/movement.md` where it gives the spin law or tracked speeds; `docs/architecture/` where it does.
7. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` (cargo-nextest runs every program's tests in parallel) and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: RI1 (infantry become round: collision, sidesteps and crowd steering in `crates/sim/src/movement/` for infantry, the Agent's reach; it records every golden again). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the test programs your change touches** (`--lib -- defs::`, `--test sim_movement`, `--test sim_golden`, a filter), not the whole suite: each full run holds the one lane for minutes and other agents wait behind it. `cargo fmt` runs at once, without the lane.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 3, and amend after each goal after it. Its message names the law as built, each vehicle's numbers, the tests, the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond the two changes**: the Prospector's numbers, the tight-spot search, turn costs in the route search, the push rule, the corner choice's own rule, wheeled or hover vehicles, other units' numbers, the design.
- **Automatic reversing**, anywhere: reversing is the player's alone.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words: the design-citation tests fail on a copied run of ten words and on design text after a citation.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the base;
- the law as built (where the length and SpinFactor come from), and each vehicle's numbers in one line each (MaxSpeed, Reverse, Acceleration, Deceleration, TrackWidth, k, spin when stopped);
- the tests and their measurements;
- every other test that moved, its cause and what you did;
- the goldens recorded and their scene checks;
- the checks.
