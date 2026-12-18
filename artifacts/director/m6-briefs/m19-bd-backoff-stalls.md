# Task M19-Bd: the Gunner's back-off at its new phases, and why the doorways' random game no longer stalls

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take seventeen commits in one cherry-pick (none of them yours: never amend them): the switch to 32 frames a second (thirteen), what the switch's commits needed together (the fourteenth), batch-1 infantry's new damage and attack phases (the fifteenth, `M19-B: ...`) and the tests they move (the sixteenth and seventeenth). Seed your build cache from a worktree that built them and run the two failing tests' targets, in the background:
`git cherry-pick bb9df48eb..8ddd3998d && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ae696b83a21b14341/target target && cargo test --workspace --test sim_cults --test sim_construction --no-fail-fast -- cults_combat production 2>&1 | grep -E '^test .* FAILED|^test result|panicked' > target/first_run.txt; cat target/first_run.txt`

## The design (cite locations, never quote)
- `systems/units.md > Infantry relationships` (the infantry's damage and phases); `factions/cults/units/gunner.md > AttackAttributes` (its phases, MinRange 2); `systems/combat.md > MinRange - number`.
- `core/entities.md > Entrance and exit (production and research buildings)` (a finished unit waits inside while its exit is blocked).

## What you know
- **The values**: the Gunner: Damage 14, Aim 18, Firing 2, Cooldown 14, Reload 14 ticks (a 48-tick cycle); the Peacekeeper: Damage 8, Aim 4, Firing 2, Cooldown 4, Reload 22 (32 ticks).
- **How the engine counts a unit's moves** (from `combat/phases.rs`): the movement step runs before the attack step, so a unit also moves in the tick its next Aim begins: it moves for Reload + 1 ticks and stands still for Cooldown ticks after a hit.
- **`cults_combat::a_gunner_backs_off_from_a_target_inside_its_min_range_then_fires`** (`crates/sim/tests/cults_combat.rs`, its assert at 146) passes on the switch alone, with the Gunner's old phases, and fails with the new ones.
- **`production::stalls::a_random_game_around_the_doorways_keeps_every_invariant`** (`crates/sim/tests/production/stalls.rs`, about 196–330) passes on the switch alone; with the values no tick has a unit held inside (`waiting`, in `production/doors.rs`), and it needs more than 50. Its seed, 0xd00e, was chosen for a game with many stalls; both players' Peacekeepers fight in it, so the values change its whole course. The agent before you saw no tick held with seeds 0xd00e, 0xd00f and 0x1234, and other failures (which, unknown) with 0xd010, 0xd011 and 0xbeef.

## Goals, in this order (one commit of your own, `M19-Bd: <what you did>`, on top of the seventeen, made once the first goal is green, amended after the second)
1. **The Gunner's back-off green**: its expected ticks derived by hand from the new phases and the move counting above, its doc saying why where it gives numbers; a failure the phases don't explain is a fault: report it.
2. **The random game**: find out why no unit is held, with evidence (what the game does now; its only units are Peacekeepers, whose values on the switch alone were Damage 10 and Reload 24 ticks: to compare, edit those two back in `crates/sim/src/defs/gdo/units/peacekeeper.rs` for a run, then edit them forward again). Either its course changed and it no longer stalls (then the least change that gives it back its stalls: a seed found by trying seeds against the test's own checks, its comment saying the scene needs many stalls; never a lower threshold), or a rule's behaviour changed (a fault: pin it with a test and report it). For each seed that fails otherwise: which check fails, in which tick. An invariant broken in a doorway is a finding to report with its seed and tick, not to fix here.

## Checks, once each at the end
- `cargo test --workspace --test sim_cults --test sim_construction --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure but those the other agent is fixing (in `sim_construction`: `cults_research`, `research`, `structures`, `repair`).
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Another agent, in its own worktree on the same seventeen commits, moves the tests of `sim_construction`, `sim_game` and the client: edit no test file but `cults_combat.rs`, `production/stalls.rs` and, for a helper, `production/doors.rs`. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
Your one commit on top of the seventeen (`git commit --amend` as you go: amending your own commit is allowed and expected; never amend the seventeen, never a second commit of yours). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any value** (damage, phases, speeds, ranges, sight, HP, costs: balance values to playtest, never changed to make a test pass), **the client's code**, **the computer players' code**. A rule of the simulation only with a fault proven by a test, and said in your report.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs, and no phase names: cite design locations only, never quote them.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the back-off (the ticks moved and why); the random game: its cause and the evidence, the fix (the seed, if new); each other seed's failure (the check, the tick); any fault; the checks, each green or not; your commit's hash.
