# Task SB1: the Shadebringer's numbers, its trail and drain; Refract 4 s

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the Syndicate's tests of the trail and Refract, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a820a3607b869edd1/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock sh -c 'cargo test --workspace --test sim_syndicate -- refract sludge smoke 2>&1; cargo test --workspace --lib -- patches shadebringer refract 2>&1' | grep -E '^error|^test .* FAILED|^test result' > target/sb1_base.txt`

## The design (cite locations, never quote)
The spec is `factions/syndicate/units/shadebringer.md` (its `> Placeholder stats`, `> Refract (ability)`, the toggles), `systems/mechanics/refract.md`, `systems/mechanics/energy_and_effects.md > Drain toggle`, `systems/units.md > Non-treaded vehicle relationships`, and the Vehicle Assembly's list (`factions/syndicate/structures/vehicle_assembly.md`). The change entries (`artifacts/designer/changes/`, each short) say what changed and give each check:
- `0921` the Shadebringer's movement (FixedTurnRadius: ForwardMaxSpeed 240 su/s, ForwardAcceleration 300, Deceleration 480, ReverseMaxSpeed 160, ReverseAcceleration 320, MinimumTurnRadius 128);
- `0923` **the trail laid every frame, the drain by how much is laid** (the one rule change: below);
- `0926` its size and toughness (Silhouette 104 × 60, a rectangle; MaxHP 150, PointArmor 1, FullArmor by the area rule);
- `0929` the Sludge pieces 64 su wide (SightRange 6, TunnelSpaceCost 2 and the smoke's width checked);
- `0930` Refract 4 s for every unit that has it (the Assault Bike, Shadebringer, Phantom, Specter), its cooldown 30 s;
- `0931` the smoke pieces last 15 s (the sludge's 10 s checked);
- `0932` its cost, 175 crystals and 20 s at the Vehicle Assembly, a Vault needed;
- `0922` Refract switches the toggles off and a toggle switched on ends Refract (built: `refract::start`, `patches::Tank::switch_off`); its check has no test yet;
- `0933` the network's refill of 10 a second with a Vault, and Armored Chassis +1 PointArmor a level with FullArmor by the area rule: check the code has both.

## The trail and its drain (`0923`)
While a toggle is on, its unit lays a fresh piece **every tick** near its rear, stretched over the distance it moved that tick (parked, the same spot refreshed), and each toggle drains `0.390625 × (1 + d ÷ 64)` a tick, `d` the su it moved that tick: 12.5 a second parked, about 14 at 240 su/s, double with both toggles on. The tank stays 200 (250 with Pressurized Tanks). It replaces the flat 10 a second and the laying by spacing.
- **The code**: `crates/sim/src/patches.rs` (`lay`: a piece once the point behind the unit is the patches' spacing from the last; `Toggle`'s last piece) and `crates/sim/src/patches/tank.rs` (the tank's fixed-point charge and each toggle's drain a tick). The patches' own rules (how a piece slows, hides, lasts, and how pieces overlap or merge) are the design's and stay as built: change only how often a piece is laid, its stretch over the tick's move, and the drain.
- **Performance**: a piece a tick per toggle is more pieces than the spacing laid. If overlapping pieces of one trail are many, refresh or stretch the newest instead of adding one where the design's coverage is the same (your call, said in the module docs). `smoke_perf.rs` (`crates/sim/tests/`) measures the smoke; run it before and after and give both timings in your report.

## The map
- **The defs**: `crates/sim/src/defs/syndicate/units/shadebringer.rs` (movement, Silhouette, HP, armour, the toggles' pieces and the tank, Refract), `assault_bike.rs`, `phantom.rs`, `specter.rs` (each one's Refract `time` and cooldown), the recipe at the Vehicle Assembly (`crates/sim/src/defs/syndicate/structures/vehicle_assembly.rs`); durations through `secs`, speeds and rates through `per_sec`, accelerations through `per_sec2`.
- **Tests**: `crates/sim/tests/refract/`, `sludge/`, `smoke/` (the `sim_syndicate` target), `patches/tests.rs`; `grep -rln -E 'Shadebringer|Refract|AssaultBike|Phantom|Specter' crates/sim/tests crates/game/tests crates/game/src` for the values that move.
- **The goldens** are recorded by `SC_BLESS=1 flock …/build.lock cargo test --workspace --test sim_golden --no-fail-fast`, then run again without `SC_BLESS` (green); each has scene checks in its `golden/<name>.rs` that must still hold (never open a `.json`); the client plays them back (`crates/game/tests/replay.rs`' `golden_games_play_back_in_the_client`, recorded again the way its test says).

## Your goals, in this order (one commit of your own, `SB1: the Shadebringer's numbers, its trail and drain; Refract 4 s`, amended after each)
1. **The base**: your first command's list.
2. **The values** of `0921`, `0926`, `0929`, `0930`, `0931`, `0932`, each as its entry and the docs give it.
3. **The trail and its drain**, with unit tests beside the code.
4. **The design's checks** as tests, each entry's Verification where a sim or client test can show it: the movement checks (240 su/s in about 0.8 s, the stop in about 0.5 s, the reverse up to 160 su/s, its turn wider than a Raptor's and tighter than an Assault Bike's); through a one-tile gap between two buildings; 150 HP, and damage after armour by the area rule; a sludge and a smoke trail side by side, each a grid unit wide; a smoke piece clears 15 s after it is laid; parked with Cover on from a full tank it empties in 16 s; at top speed with Cover on it empties in about 14.3 s and leaves a trail with no gaps; both on halves both; Refract hides it for 4 s unless it fires or uses an ability, with its cooldown 30 s from the cast; Sludge and Cover on, then Refract: both toggles off and the trail stops at once; refracted, Cover switched on: it is seen; queued with a Vault owned, 175 crystals taken, out after 20 s.
5. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. A moved test: re-derive it from the new values and rule (its terms in the comment); a bound that is the test's own measure is measured again and pinned with its margin, its doc comment saying so. A golden game: record it, then make sure its scene checks hold, or re-derive the one that rested on an old value (say which). Any other failure: find its cause; one your change doesn't explain is listed.
6. **Docs**: the module docs of `patches.rs` and `patches/tank.rs`, and `docs/playtest/` or `docs/architecture/` lines giving an old value (never `docs/playtest/controls.md`, generated; `docs/playtest/placeholders.md` regenerated by `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs::` if a mark changed).
7. **The checks**, once each at the end: the whole workspace green (the command above); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
Other agents work on master in their own worktrees: the stuck rule and the turn planner (`movement/`, `mover.rs`, `nav/`), and the numbers of the Twister, mines, Prayer-mobile, Warden, Seeker and Raptor (their defs, `Footprint`). Leave those files. The Director merges, and the agent merged second records the goldens again. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit as soon as the values are in, and amend after each goal. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the goals**: any other unit's values, the patches' own rules, the AI, the design. A golden game only by its recording (goal 5), never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer", "at 16"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines: the base; the values set; the trail and its drain as built (and the smoke's timings before and after); the checks' tests; every test that moved, its cause and what you did; the goldens recorded and their scene checks; anything listed; the docs; the checks; your commit's hash.

## Decided later by message (these stand over anything above)
- **The parked lay point** (part of the trail rules): `factions/syndicate/units/shadebringer.md > Cover (toggle)` says a parked Shadebringer lays where it stands and so is blind, and `> Trail rules` (Standing still lays too) says where it stands for both effects. In a tick it doesn't move, it lays its piece at its own centre, for Sludge and for Cover; moving, the piece stays behind it as the doc's placeholder gives. Tested: parked with Cover on, its centre is in its smoke and it sees nothing; it drives off, and the trail's head goes back behind it. Not listed for the Designer.
- **Two goldens' spawn points** (`syndicate_sludge`, `syndicate_grenade`), which the 104 × 60 Silhouette keeps from spawning: only those spawn points move (and B's goal with it), never the commands; each golden's doc comments and `docs/architecture/replays-and-golden-hashes.md` give the new positions; the scene checks that move are re-derived from their causes.
