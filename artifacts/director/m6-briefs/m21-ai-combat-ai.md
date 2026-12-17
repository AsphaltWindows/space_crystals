# Task M21-AI: the Arena's combat AI: attack-move and hold

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7e9a6855ba6a5c7f/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "The fight" (about 12 lines). Yours: `core/arena.md > The fight` (Combat AI modes: attack-move and hold position; the smarter micro is later and not designed).

The Arena is a test mode for fights. A fight is an ordinary game from a scenario built by `Scenario::arena` (`crates/sim/src/scenario/arena.rs`, in master, with the Arena's rules on: full vision, power-free, defeat when nothing is left). The computer side plays it with no economy: it only fights with what was placed.

## What the Director decided (technical)
`S/` is `crates/sim/src/`, `A/` is `crates/ai/src/`, `G/` is `crates/game/src/`. The line numbers come from a survey of the code and drift: code from them, don't trace first; trace only what then fails.
- **`sc_ai::CombatAi { player, mode: CombatMode }`**, `CombatMode` one of `AttackMove` and `Hold`: no economy, no faction hook, no build or research. `think(&Sim) -> Vec<PlayerCommand>` through `View` and `Turn`, as `Ai` thinks (`A/lib.rs` about 37 to 44 and 92 to 133; `View`, `A/view.rs` about 135 to 380, `known` about 257 to 278; `Turn::give`, `A/turn.rs` about 63 to 72).
- **Hold**: on its first think, one Hold order to every own unit on the map; then nothing. Units held in a structure fire by themselves. Idle units engage whatever their acquisition reach finds, so Hold needs the order.
- **Attack-move**: its idle units attack-move at the enemy object nearest the centroid of its army on the map, ties broken by the lower `ObjectId`; they are re-aimed when that object is gone. The command: `Command::Order { units, kind: OrderKind::AttackMove(Vec2), queue: false }` (`S/command.rs` about 26 to 30; `S/orders/registry.rs` about 280 to 285). `army::attack_move` (`A/army.rs` about 295 to 303) is private: reuse it by making it `pub(crate)`, not by copying.
- **The client**: `AiPlayers` (`G/ai_players.rs` about 30 to 55, `AiSlot { player, profile }`, `Vec<Ai>`; `think` runs before `StepSim`, about 82 to 108) holds a combat AI beside the full ones: an enum of the two, or a second list, your choice, said in the docs. How a fight chooses its combat AI is the client phase's (the setup screen); give `AiPlayers` the constructor it will need (a slot with a `CombatMode`), and leave `Profile::ALL`, Custom Game's dropdown (`G/front_end/custom_game.rs` about 247), `--ai` and the replay's info (`G/front_end/launch.rs` about 101 to 103) as they are.
- **Determinism**: its commands depend only on the sim's state (no clock, no randomness of its own).
- **Not yours**: the client's screens, the Arena's types and rules, the full AI's profiles, any number in the defs.

## Goals, in this order (amend your commit after each)
1. **`CombatAi`** and its two modes, with unit tests in `crates/ai` where the logic is pure (the target choice: nearest to the centroid, ties by id; re-aimed when gone).
2. **The tests** (the AI crate's test program, `crates/ai/tests/ai.rs` and its modules; `cargo test --workspace --test ai <filter>`), each on an Arena scenario (`Scenario::arena`, `arena::ground()`), the combat AI's commands applied each tick as the client does:
   - attack-move closes in and wins against a weaker placed army (the player's side idle);
   - hold keeps its units where they were placed, firing at an enemy that comes into reach, and its units don't move;
   - the same sim gives the same commands (two runs, equal command lists and hashes);
   - it never commands the other side's objects.
3. **The client**: `AiPlayers` can hold a combat AI; a client test beside the computer players' (`crates/game/tests/commands/computer.rs`) that a game whose AI slot holds one steps with its commands.
4. **The docs**: `docs/architecture/computer-players.md` gets a section on the combat AI: its modes, its target rule, where the client holds it.
5. **The checks** (below).

## Checks, once each at the end
- The full run, first: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`; again at the end, green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-AI: the Arena's combat AI: attack-move and hold`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The client's screens** (the Arena's setup, the fight's menu), **the Arena's types and rules**, **prices**: other phases'. **Any number** in the defs.
- **The full AI** (`Ai`, its profiles and plans): unchanged, besides `army::attack_move` made `pub(crate)`; every AI game and AI test keeps its result.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- `CombatAi`: its modes, the target rule, what you reused;
- the client: how `AiPlayers` holds it;
- the tests, each green or not;
- the docs;
- the checks, each green or not;
- any gap.
