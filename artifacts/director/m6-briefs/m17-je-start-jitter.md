# Task M17-Je: the start jitter's tests, the Custom Game's exploration and the order's marker (the fifth part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The map below is checked against the code: every line number and name in it was checked by the agent before you. Don't verify it and don't survey: open only the lines you change (about 15 around each), and the `Mover` struct once. Write code from your first calls: the agents before you who verified their maps spent their whole context reading; the one who trusted its map built the mechanism.** Read only the lines each edit needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal of yours is done, or when the Director's context message comes; never after your first run alone.**

**Hand back only when every goal of yours is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take the work so far (one commit, yours to amend: it builds without warnings, its tests green) and seed your build cache from the last agent's worktree; no build yet:
`git cherry-pick 3d9d430c1 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a11743e20e8bb91fe/target target && echo seeded`
Then write goal 1 at once, and run the start jitter's tests (`flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_movement start_jitter 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -40`, in the background).

## The design (cite locations, never quote)
- `systems/units.md > StrideMovement > Rules`, Start jitter and its three sub-rules (whose orders; queued orders, as in Brood War; a unit already walking), and the Stopping and Turning rules; `core/scale.md > FramesPerSecond`. In short: each command given to a unit (any player's, a computer player's too; immediate or Shift-queued) marks it; the next time a marked StrideMovement unit sets off on an order (an immediate order, or a queued one it reaches), it waits 0, 1 or 2 frames and the mark clears, so each command gives one wait, at the next set-off. Movement a unit starts by itself (a chase of a target it acquired, its way to a rally point, a push) is never marked. During its wait the unit carries on as it was (walking its old path, standing or turning); the order is the unit's at once (its marker, anything that reads its current order), only the switch to the new path waits.

## What the commit has (checked)
- **The option and the seed**: `SimConfig::start_jitter` (`crates/sim/src/sim.rs`: off by default, left out of files and of the hash while off); on in the client's games (`cli::into_config` unless `--no-jitter`; the Custom Game's `build_launch`, `crates/game/src/front_end/custom_game.rs` about 302); `Sim::jitter_seed: Option<u64>` (saved, hashed while `Some`).
- **The state**: `crates/sim/src/jitter.rs`: `Jitter` (`marked`, `fresh`, `went` not saved, `wait: Option<Box<Wait>>`), `is_clear` 49, `snapshot` 55 (the stashed walk while waiting, else a clone with its own jitter cleared), `Wait { until, walk }`, `draw` 68, phase 5d's `swap_in` 83 and `swap_back` 107 (the unit's own `Mover` held in a local `Aside` list). `crates/sim/src/mover.rs`: the field `jitter` after `through`; `go_to` sets `went` while `fresh`; `stop` clears `wait`; `forget` a free function, applied to the stashed walk, then to the unit's own. `crates/sim/src/mover/hash.rs`: tag 24 at 260.
- **The mark**: `crates/sim/src/sim/commands.rs:48` (the `Checked::Order` arm only, while `jitter_seed` is `Some`, StrideMovement units only).
- **5a**: `crates/sim/src/orders/run.rs`: the snapshot before the `Unit` literal (about 91), `set_off` 133 called at 120, `fresh` cleared at 169 and set at 178; `crates/sim/src/orders/world.rs`: `World::jitter_seed`, `with_jitter`. **5d**: `crates/sim/src/sim/phase.rs`: `with_jitter` 146, the swaps at 221 and 237.
- **Tests**: `crates/sim/tests/start_jitter.rs` (a module of the `sim_movement` program): seed 7, the order in tick 3; a unit has set off in the first tick its position or facing changes, checked against the order's tick plus its draw; with the option off all twelve set off in tick 3; the game's `rng` (from the state's JSON) the same with the option on and off. Add your tests there.
- **How it behaves at the edges** (keep, and say so in the tests' docs where one shows it): a `stop()` or `finish()` of the unit's own movement during its wait drops the wait, so the unit stops at once (a failed path, a lost target, a halt); a set-off on an order the game gives (an eject, a supply run) uses a mark left by a command, as the design reads now (a question to the Designer is open on it: don't change it).

## Your goals (amend your commit after each that builds)
1. **Two comment lines over 120 columns**: the doc of `Mover`'s `jitter` field (`mover.rs`) and the doc beginning "any, the start jitter's seed while it is on" (`sim.rs` or `hash.rs`): each at most 120 columns, reflowed.
2. **The tests left** (each check derived by hand from the rule and the draw, in `start_jitter.rs`):
   - twelve Peacekeepers told Stop, then Shift-Move: each sets off on the Move in the tick its draw gives (a Shift-Move queued behind a Hold never starts: the Hold never completes; the design's example of it is with the Designer);
   - a Move, then a Shift-Move given while the units walk: each unit waits its draw when it reaches the queued Move; a queued order reached with no command since the unit last set off: no wait;
   - a computer player's command (the same command, given for a computer player) sets its group off staggered;
   - twelve walking Peacekeepers redirected: none stops; each goes on along its old path for its wait (its positions on the old line), then turns onto the new path; a standing one stands for its wait;
   - no wait: a chase of a target the unit acquired; a produced unit going to its rally point; a vehicle; a Stop and a Hold, each keeping the mark (a later Move waits);
   - saved mid-wait: a JSON save in the wait's tick, loaded, and the original and the loaded game stepped in lockstep: the same hashes, the unit setting off in the same tick; a replay with the option replays to its hash; a file without the option reads as off.
3. **The Custom Game's exploration**: its `build_launch` starts its games with `SimConfig::default()`, so unexplored, against the design's default (`core/vision.md > Starting exploration`: on): turn `start_explored` on there too, with a test that a Custom Game's launch has both options on.
4. **The order's marker at once**: check that the client draws an order's marker from the order or the command, not from the unit's movement (`crates/game/src/`: grep for the marker); if it reads the movement, make it read the order, with a test.

Then amend (subject `WIP M17-J: the start jitter's mechanism and tests`) and report. The rest is the next agent's: the new golden game, the docs and the final checks.

## Running beside you
Another agent makes a turn in place, once begun, finish in place, in its own worktree: it adds `turns_in_place` to `Mover` (tag 23 in `mover/hash.rs`) and edits `crates/sim/src/movement.rs`, `movement/follow.rs`, `movement/stride.rs`, `separate.rs`, `yielding.rs`, `mover/schedule.rs` and the stride and collision tests: keep to your lines. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
Your one commit: the one you take (`WIP M17-J: the start jitter's mechanism`), amended as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any value** (damage, phases, speeds, ranges, sight, HP, costs), **any rule but the start jitter's**, **the computer players' code**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs, and no phase names: cite design locations only, never quote them.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: each goal done and passing or not; what is left; a map for the next agent (files, functions, line numbers, any test failing and why).
