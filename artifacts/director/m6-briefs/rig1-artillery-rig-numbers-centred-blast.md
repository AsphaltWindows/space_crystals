# Task RIG1: the Artillery Rig's numbers; a centred blast counts as side-on

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the Artillery Rig's tests and the directional armour's as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa8fbe2a48a351df6/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --no-fail-fast -- artillery directional 2>&1 | grep -E '^error|^ +Running|FAILED|test result' > target/rig1_base.txt`

## The design (cite locations, never quote)
The Rig's doc is the spec, `factions/gdo/units/artillery_rig.md > Placeholder stats`, with `systems/units.md > SpeedTurnRadiusMovement` (the turning law; ReverseMaxSpeed's default) and `systems/combat.md > DirectionalArmor` (a blast centred on a unit). The change entries (`artifacts/designer/changes/`, each short) say what changed and give each check:
- `0983`: the Silhouette 184 × 120 su, a rectangle turned with the facing; deployed, it keeps it (the doc).
- `0985`: ReverseMaxSpeed equals MaxSpeed by default for SpeedTurnRadiusMovement: the Rig's 128. Only the Rig changes here; the other treaded vehicles keep theirs until their own numbers come.
- `0986`: MaxSpeed 128 su/s, Acceleration 128 su/s over 1.5 s, Deceleration 256 su/s², TrackWidth 90 (`0987` defines it between the treads' centre lines: the def's `track_width` is the doc's value).
- `0988`: the shell, 750 in all over a radius of 96 su (1.5 grid units).
- `0989`: the cost, 350 Space Crystals and 5 Supplies. Its 3 s cycle is replaced by `0990`'s 4 s, split by `0991`: Aim 0.5 s, Firing 0.5 s, Cooldown 1.5 s, Reload 1.5 s.
- `0993`: a blast centred exactly on a unit counts as side-on; the Rig's PointArmor 2 (FullArmor by the area rule, about 77). Its MaxHP 600 is replaced by `0994`'s 500.
- `0995`: SightRange 8; Barrel Weapons +50 of the shell's total a level; Vehicle Plating +1 PointArmor a level; Reinforced Barrels' Range 12 to 14 and the build time of 30 s kept.
- `0996`: the deployed turret's TurnRate 135° a second; UnitControlCost 6; Range 12, MinRange 3, Deploy and Undeploy 3 s kept.

## The map
- **The def**: `crates/sim/src/defs/gdo/units/artillery_rig.rs`, both types, the mobile Rig and the deployed one (MaxSpeed 0: it neither drives nor turns its hull; its TrackWidth the mobile's). Durations go through `secs`, speeds through `per_sec`, accelerations through `per_sec2`, as the defs give them. Its MaxHP, armour, sight, upgrades (`armor_upgrade`, the attack's `upgrade`), cost and Supplies are in the same file; check the Factory's list too (`crates/sim/src/defs/gdo/structures/factory.rs`).
- **FullArmor by the area rule** comes from the Silhouette (`combat::area`): set the Silhouette and check the FullArmor the code computes against the doc's figure. A gap over 2% is a fault: list it.
- **The centred blast**: `combat::damage::directional_multiplier` gives a source right on top of the unit the front multiplier (its doc comment calls that a placeholder reading). By `systems/combat.md > DirectionalArmor` it is the side multiplier, and the doc comment follows (present tense, cited). An area attack centred on a target that hasn't moved has its source right on top of it, so expect the damage figures of such hits in tests and goldens to move from the front multiplier to the side one.
- **Tests that pin the Rig**: `grep -rln -E 'ArtilleryRig|artillery_rig' crates`, then `grep -n` the values (read only the lines that pin a changed value). The client's: `crates/game/tests/commands/artillery_rig_ui.rs`, `crates/game/src/command_ui/interface/tests/artillery_rig.rs`, `crates/game/src/hud/info_panel/tests.rs`.
- **The goldens**:
  - Record them with `SC_BLESS=1 flock …/build.lock cargo test --workspace --test sim_golden --no-fail-fast`, then run again without `SC_BLESS`: it must be green.
  - Each golden has scene checks in its `golden/<name>.rs` that must still hold. Never open a `.json`.
  - `gdo_artillery` (`golden/artillery.rs`) is the Rig's own: its debug command gives the Rig's cost, and its positions and ticks follow from the Rig's size, speed and cycle.
  - The client plays them back: `crates/game/tests/replay.rs`' `golden_games_play_back_in_the_client`, recorded again the way its test says.
  - `docs/architecture/replays-and-golden-hashes.md` describes each golden. Where it states a value or a tick that moved, it follows.

## Your goals, in this order (one commit of your own, `RIG1: the Artillery Rig's numbers; a centred blast counts as side-on`, amended after each)
1. **The base**: your first command's list.
2. **The values**, each as its entry and the Rig's doc give them, and **the centred blast** as the side multiplier.
3. **The design's checks** as tests, each entry's Verification where a sim or client test can show it:
   - **the movement**: from a standstill, 128 su/s in about 1.5 s; from top speed, a stop in about 0.5 s; stopped, a turn round in about 1.1 s (the law's SpinRate, 2 × 128 ÷ 90 radians a second); a Reverse order backs it up at up to 128 su/s, turning by the law as it would going forward;
   - **the size**: it fits through a two-tile gap but not a narrower one;
   - **the shell**:
     - light infantry fully inside the blast takes its share: about 15 by the doc, derived from the code's area attack and armour;
     - one shell every 4 s;
     - the blast lands 0.5 s after the spot locks, and 1 s after an attack starts on a target already in the turret's arc;
   - **the centred blast**: a shell landing exactly on a stationary Rig's centre does its side-on share, derived from the code's rule (about 471 by the entry; a gap over 2% is listed);
   - **the sight and the upgrades**: it reveals 8 grid units round it; with Barrel Weapons at level 3 its shell does 900 in all; Vehicle Plating's level adds 1 PointArmor;
   - **the turret and Unit Control**: a deployed Rig's turret turns a full circle in about 2.7 s; a Rig uses 6 Unit Control;
   - **the panel and the cost**: the HP an InfoPanel shows (500), and the cost at the Factory (350 and 5 Supplies).
4. **What moves**: run `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`.
   - **A moved test**: re-derive it from the new values or the side-on rule (its terms in the comment).
   - **A golden game**: record it, then make sure its scene checks hold, or re-derive the one that rested on an old value or the old multiplier (say which).
   - **Any other failure**: find its cause. One that your values and the rule don't explain is listed.
   - **A planner fault**: a Rig that stalls, can't turn where its path asks it to, or never arrives is listed, with what happens and where, not fixed.
5. **Docs**: `docs/playtest/` and `docs/architecture/` lines giving an old value or the old multiplier (never `docs/playtest/controls.md`, generated; `docs/playtest/placeholders.md` regenerated by `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs::` if a mark changed).
6. **The checks**, once each at the end:
   - the whole workspace green (the command above), except the faults you list;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
Other agents work on master in their own worktrees: the stuck rule and creeping turns (`movement/`, `mover.rs`, `nav/`), the client's sprites with the render tool (`crates/game/src/sprites`, `combat_effects`, `tools/render`), and three small fixes (the Drones' patch waiters, Surface's fit check, the Agents' hatch test). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit as soon as the values are in, and amend after each goal. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the goals**: any other value in the defs, any other unit, the AI, the design, code outside the defs but `directional_multiplier`. A value the defs can't express is listed, not built. A golden game changes only by its recording (goal 4), never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase or task names, or history words ("now", "was", "before", "no longer", "at 16"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines:
- the base;
- the values set;
- the centred blast;
- the checks' tests;
- every test that moved, its cause and what you did;
- the goldens recorded and their scene checks;
- any value or fault listed;
- the docs;
- the checks;
- your commit's hash.
