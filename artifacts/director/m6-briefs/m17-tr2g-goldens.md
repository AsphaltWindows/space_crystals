# Task M17-TR2g: the golden games the drag's frame-thrust fix moves

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take the drag's fix (one commit, `WIP M17-TR2: …`, yours to amend), seed your build cache from the worktree that gated it (built for that commit), then run the golden games, in the background:
`git cherry-pick 8ef920539 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a465ab9c27ab00e3e/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_golden --no-fail-fast 2>&1 | grep -E '^test .* FAILED|panicked|test result' | head -30`

## What is known (checked)
- **The commit**: a unit braking by drag alone (the aircraft: `systems/units.md > DragMovement`) holds still, and lands on its approach, at a frame's thrust of 16 frames a second, not a tick's: at 32 frames a second it stops drifting and lands sooner than before (up to about 0.4 s). Its gate: fmt, clippy, the seed sweep and 4957 tests green; 10 failing, all from this:
- **Nine golden games** (`crates/sim/tests/golden/`, `docs/architecture/replays-and-golden-hashes.md`): `golden_colonists_observer`, `golden_colonists_transporter`, `golden_colonists_carrier`, `golden_gdo_airlift`, `golden_gdo_air`, `golden_gdo_drones`, `golden_gdo_labs`, `golden_syndicate_air`, `golden_gdo_supplies`. Seven differ only in their recorded hashes (`harness.rs`, about 168). Two fail a scene check of their own: `golden_colonists_carrier` (`colonists.rs`, about 1495) and `golden_gdo_supplies` (`supplies.rs`, about 257).
- **The client's** `replay::golden_games_play_back_in_the_client` (`crates/game/tests/replay.rs`, about 505), which plays the recorded games back: green again once they are re-recorded.

## Your goals, in this order (amend your commit after each)
1. **The two scene checks**: for each, the value it gets now and its cause (the unit, the event that moved, and how an aircraft holding still or landing sooner moved it: print what you need from a scratch copy of the check, never committed); the check re-derived from that cause, with its comment saying the cause; never a value copied from a run without its cause. If the cause is not an aircraft's stopping or landing, stop there and report it.
2. **Record the nine**: `SC_BLESS=1 flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_golden golden_<name>` for each (one cargo run at a time), then all nine again without `SC_BLESS`, green. A description in `docs/architecture/replays-and-golden-hashes.md` that states a tick or a time that moved: that sentence only (never reflow the list item).
3. **The client's replay**: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test game replay::` green.
4. **The checks**, once each at the end: `cargo test --workspace --test sim_golden --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (all green); `cargo fmt --all -- --check`; comment lines at most 120 characters.

Then amend: the subject without `WIP` if all are green; its message lists the nine games re-recorded and each scene check that moved, with its cause.

## Running beside you
Three agents work in their own worktrees: two on the infantry's turn in place, one on the Assault Bike's test. Your cargo runs wait for the lock while their builds run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit: the one you take, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **The sim's code, any value, any test but the nine games' scripts and checks**, the design.
- **Comments**: no question numbers, change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the two scene checks (old value, new value, cause); the nine recorded and green; the client's replay; the checks; your commit's hash.
