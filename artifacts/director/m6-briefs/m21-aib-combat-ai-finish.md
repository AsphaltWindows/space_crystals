# Task M21-AIb: finish the Arena's combat AI: each unit's aim, the client, the docs

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M21-AI's work in progress (one commit: `CombatAi`, its tests green), seed your build cache from its worktree, and build, in the background:
`git cherry-pick 2884648ce && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6d54cd0922aabc39/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md`, section "The fight" (about 12 lines). Yours: `core/arena.md > The fight` (Combat AI modes: attack-move and hold position; the smarter micro is later and not designed).

The Arena is a test mode for fights. A fight is an ordinary game from a scenario built by `Scenario::arena` (`crates/sim/src/scenario/arena.rs`, in master, with the Arena's rules on: full vision, power-free, defeat when nothing is left). The computer side plays it with no economy: it only fights with what was placed.

## What the Director decided (technical)
`S/` is `crates/sim/src/`, `A/` is `crates/ai/src/`, `G/` is `crates/game/src/`. The line numbers come from a survey of the code and drift: code from them, don't trace first; trace only what then fails.
- **`sc_ai::CombatAi { player, mode: CombatMode }`**, `CombatMode` one of `AttackMove` and `Hold`: no economy, no faction hook, no build or research. `think(&Sim) -> Vec<PlayerCommand>` through `View` and `Turn`, as `Ai` thinks (`A/lib.rs` about 37 to 44 and 92 to 133; `View`, `A/view.rs` about 135 to 380, `known` about 257 to 278; `Turn::give`, `A/turn.rs` about 63 to 72).
- **Hold**: on its first think, one Hold order to every own unit on the map; then nothing. Units held in a structure fire by themselves. Idle units engage whatever their acquisition reach finds, so Hold needs the order.
- **Attack-move**: each unit's target is the enemy object nearest the centroid of its army on the map **that the unit can hit**, ties broken by the lower `ObjectId`, or the nearest of all when it can hit none; a unit keeps its target while the target lives and it can hit it. A unit is sent (attack-move at its target's position) when its target changes, and, at rest, when its target is more than 1 grid unit (64 su) from where it was last sent. So ground units go for the ground army, not an aircraft hovering over them, and a unit at rest beside a target it can't reach isn't ordered again each tick. The command: `Command::Order { units, kind: OrderKind::AttackMove(Vec2), queue: false }` (`S/command.rs` about 26 to 30; `S/orders/registry.rs` about 280 to 285). `army::attack_move` (`A/army.rs` about 295 to 303) is private: reuse it by making it `pub(crate)`, not by copying.
- **The client**: `AiPlayers` (`G/ai_players.rs` about 30 to 55, `AiSlot { player, profile }`, `Vec<Ai>`; `think` runs before `StepSim`, about 82 to 108) holds a combat AI beside the full ones: an enum of the two, or a second list, your choice, said in the docs. How a fight chooses its combat AI is the client phase's (the setup screen); give `AiPlayers` the constructor it will need (a slot with a `CombatMode`), and leave `Profile::ALL`, Custom Game's dropdown (`G/front_end/custom_game.rs` about 247), `--ai` and the replay's info (`G/front_end/launch.rs` about 101 to 103) as they are.
- **Determinism**: its commands depend only on the sim's state (no clock, no randomness of its own).
- **Not yours**: the client's screens, the Arena's types and rules, the full AI's profiles, any number in the defs.

## What is done (M21-AI's commit; `cargo test --workspace --lib combat::tests` and `cargo test --workspace --test ai combat::` green)
- `crates/ai/src/combat.rs` (re-exported from `lib.rs`): `CombatMode`, `CombatAi { player, mode, held, target }`, `CombatAi::new(player, mode)`, `think(&Sim)` through `View` (no starts) and `Turn` (default `Profile`); `hold` (about 88) gives each own unit on the map (`units`, those with `orders`) one Hold on the first think; `attack_move` (about 103) takes the enemies from `View::known` (another owner, some HP), `aim(current, army, enemies)` (about 132) keeps the current target or takes the nearest to `centroid` (about 147), and sends the units at rest (`army::at_rest`) or all of them when the target is new; `army::attack_move` and `army::at_rest` made `pub(crate)`.
- Its unit tests: `crates/ai/src/combat/tests.rs`; the brief's four tests: `crates/ai/tests/combat.rs`, registered in `crates/ai/tests/ai.rs`.

## Goals, in this order (amend your commit after each)
1. **Each unit's aim** (the rule above): per unit, its target among the enemies it can hit, by the gate's own test (`combat::weapons(o, research, &mut combat::WeaponSlots::default()).can_hit(combat::object_domain(target))`, as in `crates/sim/src/sim/gate/orders.rs` about 129; make `combat::weapons` `pub` if it isn't); per unit, its target and where it was sent (a `BTreeMap<ObjectId, …>` in `CombatAi`, its dead units dropped). Unit tests: a Peacekeeper aims at the nearest ground enemy, not an aircraft nearer the centroid; a unit that can hit none aims at the nearest of all; two thinks in a row send a unit at rest once; it is sent again when its target dies, and when its target is more than 64 su from where it was sent. The four tests in `crates/ai/tests/combat.rs` stay green.
2. **The client**: in `crates/game/src/ai_players.rs`, `CombatSlot { player, mode }`; `AiPlayers` keeps a second list, `combat: Vec<CombatAi>` (empty from `start`); `AiPlayers::fight(&[CombatSlot])`; `controls` checks both lists; `think` (about 102) runs both. Its module docs follow. A test beside the computer players' (`crates/game/tests/commands/computer.rs`): a game whose `AiPlayers` comes from `fight` with Hold steps with its commands (its player's Hold order shows in `orders(app)`, as about 491 and 509 there read orders).
3. **The docs**: `docs/architecture/computer-players.md`, a section between "### The client" (about 62) and "### Tests" (about 78): the combat AI's modes, each unit's aim, when a unit is sent, where the client holds it.
4. **The checks** (below).

## Checks, once each at the end
- The full run, first: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`; again at the end, green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-AI: the Arena's combat AI: attack-move and hold` (drop the `WIP `). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The client's screens** (the Arena's setup, the fight's menu), **the Arena's types and rules**, **prices**: other phases'. **Any number** in the defs.
- **The full AI** (`Ai`, its profiles and plans): unchanged, besides `army::attack_move` and `army::at_rest` made `pub(crate)`; every AI game and AI test keeps its result.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- each unit's aim and when a unit is sent: what you built, its tests;
- the client: `CombatSlot`, `fight`, its test;
- the docs;
- the checks, each green or not;
- any gap.
