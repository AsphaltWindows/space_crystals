# Task M17-Jb: the infantry's start jitter (the second part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master, with the simulation at 32 frames a second (every test and golden game at 32, the infantry's new damage and attack phases); its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache and build the tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a243f770a4425e967/target target && cargo test --workspace --no-run 2>&1 | grep -E '^error|^warning' | head -5; echo built`

## The design (cite locations, never quote)
- `systems/units.md > StrideMovement > Rules`, Start jitter and its three sub-rules (whose orders; queued orders, as in Brood War; a unit already walking), and the Stopping and Turning rules; `core/scale.md > FramesPerSecond`. In short: each command given to a unit (any player's, a computer player's too; immediate or Shift-queued) marks it; the next time a marked StrideMovement unit sets off on an order (an immediate order, or a queued one it reaches), it waits 0, 1 or 2 frames and the mark clears, so each command gives one wait, at the next set-off. Movement a unit starts by itself (a chase of a target it acquired, its way to a rally point, a push) is never marked. During its wait the unit carries on as it was (walking its old path, standing or turning); the order is the unit's at once (its marker, anything that reads its current order), only the switch to the new path waits.

## What M17-J left you (a map from reading the code; no code written)
M17-J read the code and planned this; check each line against the code as you go, then build it.
1. **The option**: `start_jitter` in `SimConfig` (`crates/sim/src/sim.rs` about 40–79, with the `DEBUG` const), hashed under its own tag (`crates/sim/src/hash.rs` about 296–318, and its test about 385–405). Struct literals needing the field: `crates/game/src/cli.rs:234`, `crates/game/src/cli/tests.rs` 10, 71 and 428, `crates/game/tests/replay.rs:429`, `crates/sim/tests/command_gate.rs:123`.
2. **The seed**: the `Sim` keeps its `rng`, not `GameSetup::seed`: a `jitter_seed: Option<u64>`, `Some` only while the option is on (left out of files while `None`, hashed while `Some`), in the `Sim` struct (`sim.rs` about 90–150), in `SimState` and its `TryFrom` (`sim/load.rs` about 71–120), set where `try_new` seeds the rng (`sim.rs` about 221).
3. **The mark**: set in `apply_command`'s `Checked::Order` branch (`sim/commands.rs` about 25–36), after `give_order`, on stride units only (`MovementAttrs::Stride`); `give_order` also runs for orders the sim gives itself (aircraft, landing, holding, supply runs), which never mark.
4. **The unit's state**: `Mover.jitter` (`movement/mover.rs` about 203; its `Default` about 421; hashed in `mover/hash.rs` about 82; every `Mover {` literal): `marked`; `fresh` (the current order hasn't set the unit off yet); `went` (`go_to`, about 475, consumed `fresh`); `wait` (an optional box: the end tick and the old `Mover`). `stop()` (about 517) clears `wait`, so a Stop, a Hold or an attack in range ends the old walk at once.
5. **Phase 5a** (`orders/run.rs`): `update_unit` (about 122–156) sets `fresh` before each `start()` and clears it when the unit goes idle. In `update()` (about 31–120), before `update_unit`, a snapshot of what the unit is really doing (the stashed `Mover` if it is mid-wait, else its `Mover`): first, as Move-to-object and other orders call `stop()` in their start, before `go_to` (`travel.rs` about 440–452). After it, if `went` and marked: the mark clears and the wait is a hash of (seed, id, tick) mod 3; a wait above 0 stashes the snapshot (its own jitter reset) until tick + wait; a wait of 0 drops any stash.
6. **Phase 5d** (`movement.rs` about 275, `step`, called from `sim/phase.rs` about 219): before the scratch pre-pass, each waiting unit's stashed `Mover` swapped in (the live `speed_factor` copied into it; the live `brake`, `turn_to`, `creep_to` taken), swapped back after the step; then the walk's state (velocity, locomotion, orientation, stride, momentum, pressed, exit, exit_heading) copied into the live `Mover` and its `last_progress` advanced as `wait()` does (about 775); the stash dropped once its end tick is reached.
7. **Later legs** of an order (a patrol's next leg, a re-chase of the ordered target) don't wait: the mark is spent at the order's first set-off, whenever that comes (an attack on a target in range keeps the mark until the unit first sets off for it).
8. **Not checked yet**: that the client draws an order's marker from the order, not from the unit's movement.
If a simpler way holds the same rules (a unit's switch to its new path delayed, its order its own at once), take it and say why in your report.

## What you build
1. **`SimConfig::start_jitter`**, as `start_explored` is (`crates/sim/src/sim.rs`): off by default and in files without it (the replays and goldens recorded before it replay as recorded), left out of files and of the hash while off; the client turns it on for every game it launches (`crates/game/src/cli.rs`, `crates/game/src/front_end/launch.rs`: as `start_explored`; a flag to turn it off like `--unexplored` only if the client's options have such flags for QA). The tests' scenarios keep it off unless a test turns it on.
2. **The mark and the wait**, with it on: every command that gives a unit an order marks it (`Sim::apply_command` / `Sim::give_order` in `crates/sim/src/sim/commands.rs` fill the queues; phase 5a starts the orders). When a marked stride walker sets off on an order (its path for the order starts), it draws 0, 1 or 2 ticks from a stateless hash of the game's seed (`GameSetup::seed`), the unit's id and the tick, never from the game's `Rng` (a draw from it would move every later draw), and the mark clears. Until the wait is over the unit's movement goes on as it was; then its new path starts, its stride at its first step (the existing rule). The mark and the wait are part of the game's state (saved, hashed while on); a replay plays them alike.
3. **Not waiting**: a non-stride unit; movement a unit starts by itself (neither marked by it nor clearing the mark); a queued order reached after the unit already set off on an order since the last command; an order that doesn't set the unit off (a Stop, a Hold, an attack on a target in range): the unit keeps its mark for its next set-off.
4. **The order's marker at once**: check that the client draws an order's marker from the order or the command, not from the unit's movement; fix it if not.

## Tests (each a check of the rule, derived by hand)
- The draw: deterministic (the same seed, unit and tick give the same wait), each of 0, 1 and 2 among a group's units; with the option on, a game's other random draws are unchanged.
- A group of Peacekeepers ordered together sets off over the three ticks after the order, each unit at its own wait; with the option off, all at once.
- Twelve Peacekeepers told Hold, then Shift-Move: they set off on the Move over 0 to 2 ticks, not in lockstep.
- A Move, then a Shift-Move given while the units walk: each unit waits 0 to 2 ticks when it reaches the queued Move; a queued order with no command since the unit last set off: no wait.
- A computer player's group ordered to move sets off staggered.
- Twelve walking Peacekeepers redirected: none stops; each walks its old path for its wait, then turns onto the new one, within 0 to 2 ticks, staggered; a standing one stands for its wait.
- No wait: a chase of an acquired target; a rally point; a vehicle; Stop and Hold (each keeping the mark).
- A replay with the option replays to its hash; a file without it reads as off; the client's games have it on.
- A new golden game with the option on (`crates/sim/tests/golden/`: a group sent across a small map, re-ordered while walking), recorded, its scene checks derived; its sentence in `docs/architecture/replays-and-golden-hashes.md`.

## Docs
`docs/architecture/movement-and-collision.md`: the wait (where it is drawn, what it delays, what it doesn't); `docs/architecture/commands-events-replays.md` and `docs/architecture/qa-mode.md` where `start_explored` is described; a playtest guide's entry if the playtest docs list such rules (`UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs`).

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: green, every golden but your new one unchanged.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Another agent makes a turn in place, once begun, finish in place, in its own worktree, in the same movement code (`movement/stride.rs`, `movement/follow.rs`, a state of its own in `Mover`): keep your change to the start jitter; other agents may work in their own worktrees; the Art Director's and the Designer's sessions commit their own files to master (`art/`, `artifacts/`).

## Commit
One commit of your own (`M17-J: the infantry's start jitter`), made once the option and the wait work, amended as you go (`git commit --amend`; never a second commit). Its message ends with:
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
At most 12 lines: the option and where the client turns it on; the draw and where the wait lives; what waits and what doesn't; the marker; the tests and the new golden; any gap in the design; the checks, each green or not; your commit's hash.
