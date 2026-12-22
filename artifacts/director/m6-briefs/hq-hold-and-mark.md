# Task HQ: a queued Hold, and the jitter's mark at a game's order

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's idle worktree, then run the start jitter's tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac0027370c4be39ec/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_movement start_jitter 2>&1 | grep -E '^error|FAILED|test result' | head -20`
(If `start_jitter` isn't in `sim_movement`, find its target: `grep -ln 'mod start_jitter' crates/sim/tests/*.rs`.)

## The design (cite locations, never quote)
`artifacts/designer/changes/0844-hold-queueable-never-completes.md` and `0845-jitter-mark-any-setoff.md` (each short: read both whole, their Verification above all). The doc: `systems/controls/commands.md > HoldPosition` (its queueing note); `systems/controls/command_behaviors.md > HoldingPosition`; `systems/units.md > StrideMovement > Rules` (Start jitter, its queued orders and its example). Both entries change no rule: the sim does what they say; you add their checks as tests.

## The map
- `crates/sim/tests/start_jitter.rs`: its helpers (`standing`, `units`, `order_at`, `set_offs`, `drawn`, `move_to`, `place`) and its test `stop_then_shift_move_sets_each_unit_off_after_its_wait` (0844's check 2), whose doc (about 160–163) says the design's example queues the Move behind a Hold.
- Hold: `crates/sim/tests/behaviours_idle.rs` (`a_unit_on_hold_attacks_what_it_reaches_and_never_moves`). The jitter's mark: the mover's fields (`grep -n jitter crates/sim/src/mover/*.rs`). Transports and ejecting: `grep -rln -E 'Eject|Unload' crates/sim/tests | head`.

## Your goals, in this order (one commit of your own, `HQ: a queued Hold and the jitter's mark at a game's order`, amended after each)
1. **0844's check 1**: a group told Hold, then Shift-Move: for 10 s none moves, each on Hold with the Move still queued.
2. **0844's check 3**: a Hold Shift-queued after a Move: the units walk to the destination, then hold there (their order Hold from their arrival; they stay). The walk's bound derived from the rule (distance over speed, its terms in the comment), never a run's value plus a margin; no exact tick or place pinned beyond what the check needs.
3. **0845's check**: a Peacekeeper inside a transport, marked there by a command that doesn't set it off (a Stop), then ejected: it sets off after waiting 0, 1 or 2 ticks (the draw's), and carries no mark after. If the sim refuses a command to a carried unit, report it and test the nearest case that marks a carried unit, if any (say which).
4. **The doc** of `stop_then_shift_move_sets_each_unit_off_after_its_wait`: the design's example is Stop, then Shift-Move; the Hold case is goal 1's test.
5. **The checks**: the target green; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Other agents work on the walkers' movement and the units' numbers (another base), and on the Arena's Tunnels; two gates run. Your cargo runs wait for the build lock while theirs run.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **The sim's code**: tests only. A check the sim fails goes in your report, the test kept and ignored with what differs. **Other tests.** **The goldens.**
- **Comments**: no question numbers, change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote. Comment lines at most 120 characters.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: each check's test, by name; anything the sim refused or failed; the doc; the checks; your commit's hash.
