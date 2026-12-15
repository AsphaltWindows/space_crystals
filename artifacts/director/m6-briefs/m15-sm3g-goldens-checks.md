# Task M15-SM3g: infantry's turn and walked moves: the goldens, the checks (the last of seven phases of M15-SM3)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master (limited-arc turrets merged). Bring in the earlier phases' commit (rebased onto it by the Director), seed your build cache from the last phase's worktree (built at nearly its code) and build, in the background:
`git cherry-pick 063565290 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a956775f4118ab8f3/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement > Rules` (Turning: standing or walking, a stride walker that changes direction takes the fastest sequence: it walks the curve, turning up to its TurnRate each frame then stepping, or it stops at once, turns in place without stepping and sets off with its stride at its first step; how fastest is found is ours) and (Unordered moves are walked too) and `> UnitCollision` (Friendly yielding; Units that already overlap > Idle units push apart): a StrideMovement unit's sidestep and its push-apart nudge are walked like any walk: it turns towards where it must go at its TurnRate, strides there, and ends facing that way. A yielding HoverVehicle keeps its behaviour. The design's frame numbers are at 16 frames a second.

Also `systems/units.md > Friendly yielding` and `> StrideMovement > Rules` (Unordered moves are walked too: the unit turns towards where it must go and strides there, ending facing that way; Turning, its Details: the fastest sequence, settled).

## What is done (commit `063565290`, WIP)
The fastest turn, the two unordered moves walked (the sidestep to a spot fixed where it starts, `Sidestep::to`, in the state hash), their tests, the tests they moved, the gathering figures, the docs. Its last full run (before its fixes) failed 48: 21 moved by the rules and fixed; **27 goldens** (`sim_golden`: plasma_turret, warden, altar, psion, mirage, carrier, temple, duel_3v3, bastion, cults_vehicles, gdo_bunker, anti_air, drones, mines, hand_of_heaven, patrol, riot_shield, gdo_labs, colonists_vs_gdo, gdo_supplies, syndicate_null_chamber, cults_opening, syndicate_transport, gdo_opening, cults_vs_syndicate, syndicate_opening, syndicate_vs_gdo) and the client's `replay::golden_games_play_back_in_the_client` are left. `docs/playtest/placeholders.md` is master's copy (the rebase's one conflict): it must be regenerated.

## Goal, in this order (amend the commit after each)
1. **The list**: `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs`.
2. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`: it cuts a whole run's later failures), then `grep -c FAILED` and `grep -c 'test result'` on it, and `grep FAILED` for the list. Only the goldens and the client's replay should fail. Any other failure: find why; moved by the rules (an infantry unit turning in place or walking aside), move it, checked by hand, its doc saying so; else report it.
3. **The goldens**: `cargo test --workspace --test sim_golden 2>&1 | grep -E 'FAILED|first differ|diverg|tick' > target/goldens.txt` and read each golden's first differing tick from it; for each, check that an infantry unit is turning in place, stepping aside or being pushed apart there, or that a sidestep is under way (its spot is in the state hash). Then re-record those (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`, or all at once with no name), and run the client's replay test (`cargo test --workspace --test game replay`): green once the goldens are.
4. **The checks** below, the full run first.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` as in goal 2: no failure;
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs`.

## Running beside you
**M18-R1a** (Range from the attacker's centre: `combat/`, `orders/`, `shape.rs`; no goldens yet). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the goldens, the client's replay, the generated list and the checks.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-SM3: infantry turn by the fastest sequence; they walk the make-way sidestep and the push-apart nudge`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Vehicles' yielding** (a HoverVehicle's sidestep stays), **the strides' rhythm** (`stride.rs`' steps and pattern), **the start jitter** (after the rate's switch), **infantry's shapes** (round, a later phase's), **the client**, **the computer players**.
- **The goldens' causes**: a golden whose first difference has no infantry unit turning, stepping aside or pushed apart near it isn't re-recorded: it goes in your report.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the full run (the two counts; any non-golden failure, what you found); the goldens (how many re-recorded; any whose cause you couldn't find, by name, with its first differing tick); the client's replay; the checks (each, green or not); any gap.
