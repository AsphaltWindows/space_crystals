# Task M15-EN1: infantry ordered into a building or onto a carrier together all go in: the tests, the cause, the fix (the first of two phases)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master (infantry's turn by the fastest sequence and their walked moves merged). Seed your build cache from the last phase's worktree (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aace01a67f470ce70/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- Entering: `systems/controls/commands.md > Enter`; `systems/mechanics/garrisoning.md` (Door, Entering); boarding: `systems/mechanics/carrying.md > Loading`.
- The stuck rule: `systems/controls/command_behaviors.md > MovingToLocation > Failure` (24 frames without getting closer, three re-route attempts after waits, then the walk fails).
- Infantry's movement: `systems/units.md > StrideMovement` (Rules: the turn by the fastest sequence, curve or turn in place); `systems/units.md > UnitCollision` (Collision Response, Ground Collision: making way, the push-apart).
- `systems/controls/behaviors.md > Core principle: predictable, not optimal`.

## The fault
The last merge made infantry turn by the fastest sequence and walk the make-way sidestep (to a spot fixed where it starts, `Sidestep::to`) and the push-apart nudge in strides. Since then:
- **The Bunker** (`crates/sim/tests/golden/bunker.rs`): of four Peacekeepers (ids 2 to 5) ordered to Enter in one tick, **two give up outside its door**. Before the merge all four went in, ordered at `ENTER` (420), the attack at 620 (`git show 65c8f4ba8:crates/sim/tests/golden/bunker.rs`). The script was changed to order them in 60 ticks apart.
- **The Bastion** (`crates/sim/tests/golden/cults_bastion.rs`): its Recruits need more than 120 ticks to board; `DRIVE` was moved from `BOARD + 120` to `BOARD + 240`.

## The map
- `crates/sim/src/orders/enter.rs`: `begin` (the walk to `network::EntryPath::stand`; a carrier: `carrier_goal`), `run` (the walk ends with the move, `Arrived` or `Failed`); the module doc: nothing orders a line, looks for another spot or holds a unit.
- `crates/sim/src/sim/network/entries.rs` (`step_entries`: who goes in, and when).
- `crates/sim/src/movement/stuck.rs` (the stuck rule: `STUCK_TICKS`, the attempts, `after_move`); `mover/schedule.rs` (`stuck_clock`).
- `crates/sim/src/movement/stride.rs` (`walks_curve`, `walk_to`), `movement/follow.rs`, `movement/yielding.rs` (`sidestep`, `apply`, `can_yield`), `movement/separate.rs` (`step`, `overlapping`), `mover/sidestep.rs`.
- Tests of entering and boarding: `grep -rln 'OrderKind::Enter' crates/sim/tests | head`.

## Goal, in this order (amend the commit after each; stop at the end of goal 5)
1. **Tests that fail today**, beside the existing entering and boarding tests: four Peacekeepers ordered into a Bunker in one tick, from the golden's spots, all four inside (each one's tick measured); the Bastion's Recruits ordered aboard in one tick, as the golden's script, all aboard (each one's tick measured). Run them: both fail now.
2. **The cause**: trace the units that give up or are slow (each tick: position, facing, the mover's status, the stuck clock and attempts, any sidestep or nudge under way, who blocks whom), from the order to the give-up. Name the rule at fault and the ticks that show it (the turn in place, the walked sidestep and its fixed spot, the walked push-apart, or how one of them meets the stuck rule). A short trace goes in your report.
3. **The fix**, in the movement code, within the design: the units go in with no line ordered, no spot looked for and no unit held at the door; not by changing the stuck rule's numbers, nor by sending the orders apart. **If the design's own rules give the jam** (the code does what the design says), don't fix it: stop here and report the trace, for the Director to take to the Designer.
4. **The two scripts restored**: the Bunker's four ordered in one tick at `ENTER`, `ATTACK` and `FALL` as before the merge (`git show 65c8f4ba8:crates/sim/tests/golden/bunker.rs`), its doc comment likewise; the Bastion's `DRIVE` at `BOARD + 120`. Their own asserts must hold: re-record these two (`SC_BLESS=1 cargo test --workspace --test sim_golden bunker`, then `cults_bastion`) and read their asserts' results. Bounds in your new tests: each from what the walk gives (distance over the stride's average speed, the turns), checked by hand, its doc saying so.
5. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`: it cuts a whole run's later failures), then `grep -c FAILED` and `grep -c 'test result'` on it, and `grep FAILED` for the list. A failure outside the goldens: moved by the fix (checked by hand, its doc saying so) or a fault, reported. The goldens that move: list them, don't re-record them (the next phase does).

## Checks, once each at the end
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M18-R1b** (Range from the attacker's centre: `crates/sim/src/combat/`, most of `crates/sim/src/orders/`, `shape.rs`). Keep out of those but for `orders/enter.rs`. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the movement code, entering, their tests and the two goldens.

## Commit
One commit, `M15-EN: infantry ordered in together all go in`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The stuck rule's numbers**, **orders sent apart** in a test or a golden, **a line ordered, a spot looked for or a unit held at the door**, **vehicles' and aircraft's movement**, **Range** (the other task's), **the client**, **the computer players**, **re-recording a golden** but the two above.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the new tests (each failing before the fix, green after, the ticks); the cause (the rule, the ticks that show it); the fix (where, what); the two scripts (their asserts); the full run (the two counts; the failures by target, the goldens that move by name, any other and what you found); fmt and clippy; any gap.
