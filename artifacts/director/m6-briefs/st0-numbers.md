# Task ST0: the infantry's and the Drone's numbers

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Your base is master with one commit on top, not yet on master: the stuck rule's fix (another agent's; never amend it). Cherry-pick it, seed your build cache from another agent's idle worktree, and build, in the background:
`git cherry-pick 005aa657a && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac0027370c4be39ec/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`
Then make your own commit on top, `ST0: the infantry's and the Drone's numbers`, amended as you go.

## The design (cite locations, never quote)
Seven change entries, each short: read each whole for its values and its checks (`artifacts/designer/changes/`): `0755-infantry-speeds.md`, `0767-mirage-25-empowerment-shroud.md`, `0773-psion-speed-hp-shields.md`, `0799-drone-speed-192.md`, `0803-recruit-mining-1s-final.md`, `0826-field-engineer-drone-operator-speed.md`, `0827-support-infantry-sight-7.md`. Each unit's design doc (`factions/<faction>/units/<unit>.md > UnitBaseAttributes`) is the source the entries point at: cite it, not the entry. `core/scale.md > Units in the design docs`: a value given a frame is a 16 fps frame's.

## The map
- The defs: `crates/sim/src/defs/<faction>/units/<unit>.rs` (`grep -rn 'max_speed' crates/sim/src/defs/ | cut -c1-140`); each def file has its own test of its values. The Riot Shield's raised speed: `grep -rn -i 'riot' crates/sim/src/defs/`. The Drone: `crates/sim/src/defs/colonists/units/drone.rs` (its accelerations, drag, turn rate). Mirage and the Recruit's mining: `grep -rn -i -E 'mirage|mining_duration' crates/sim/src/defs/`.
- **The drag held a second**: `crates/sim/src/movement/drag.rs`, `Drag::of`, applies keep = 1 − drag each tick, where the design's drag is a 16 fps frame's (`factions/colonists/units/drone.md`): at 32 ticks a second it loses more speed a second than the design gives. The rule: keep a tick = (1 − drag)^(16 / TICKS_PER_SECOND), the thrust a tick scaled by (1 − keep a tick) / drag so the top speed holds; `a_frame_s` keeps the unscaled thrust, so `movement::creep_speed` holds. `movement::share_a_tick` and `movement::creep_speed` show how other per-tick rules were made to hold a second. Every DragMovement unit takes it.
- The client's InfoPanel and its tests (`grep -rln -i 'infopanel\|info_panel' crates/game/src crates/game/tests | head`).

## Your goals, in this order (your commit, amended after each)
1. **The numbers**, each as its entry gives it: the infantry speed tiers and the Riot Shield's raised speed (0755; strides scale with MaxSpeed, as built: check it); the Psion's MaxSpeed, MaxHP and MaxShields (0773); the Drone's two accelerations (0799; its drag and turn rate unchanged; Low-Latency Control's +20% on top, as built: check it); the Field Engineer's and the Drone Operator's speed and other movement values (0826), their SightRange and acquisition reach, the drone's own sight (0827); Mirage's energy cost (0767); the Recruit's MiningDuration (0803). Each def's own test follows its values.
2. **The drag held a second**, with a lib test in `drag.rs`: the speed after one second from rest, and the top speed, computed by the rule at 16 and at 32 ticks a second, are the same (within float rounding).
3. **The entries' checks as tests**, each where its unit's tests live, each bound derived from the rule (its terms in the comment), never a run's value plus a margin: 0755's three walks of 9 grid units; 0767's Disciple; 0773's two (its pace; the client's InfoPanel showing 90 HP and 25 Shields); 0799's two; 0803's trip; 0826's three arriving together; 0827's sight. A walk's check starts with the unit facing its way.
4. **The fallout**: once, at the end, `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/st0_failures.txt`. **Don't re-derive the moved tests** (most infantry timings move: the line's slices re-derive them once, after the walkers' turning rule and the deviation rule join this line). Count them per target, and look into any that shows a fault rather than a moved number (a panic, a unit that never arrives). The golden games fail: never re-record one.
5. **Docs**: the lines of `docs/architecture/` and `docs/playtest/` that give an old number you changed (never `docs/playtest/controls.md`, generated).
6. **The checks**, once each at the end: `cargo test --workspace --lib`; your new tests green; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**ST1**, another agent on the same base, rebuilds the walkers' turning (`movement/follow.rs`, `movement/stride.rs`, the mover): not your files. Two gates and two small tasks also run; your cargo runs wait for the build lock while theirs run.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Beyond the goals**: any other number, unit or rule; the walkers' movement code (ST1's); the stuck fix's code. **Moved tests**: never loosen or re-derive one. **The goldens.**
- **Comments**: no question numbers, change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote. Comment lines at most 120 characters.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: each entry's values, set or found already set; the drag's rule and its test; the checks' tests, by name; the fallout per target (counts; any fault); the docs; the checks; your commit's hash.
