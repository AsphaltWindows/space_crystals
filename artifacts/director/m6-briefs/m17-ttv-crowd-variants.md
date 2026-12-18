# Task M17-TTv: the crowd test over eight variants of its scene

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The map below is checked against the code: every line number and name in it was checked by the agent before you. Don't verify it and don't survey: open only the crowd test (about 130–170 of `movement_crowds.rs`) and the lines you change. Write the test from your first calls.** Read only the lines each edit needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal of yours is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take the turn-in-place work (one commit; you don't change it: yours goes on top) and seed your build cache from the last agent's worktree (built for that commit); then run the crowd test as it fails now, in the background:
`git cherry-pick 84823dad8 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1b83ea7dd4978449/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_movement movement_crowds::eighteen_walk_through_eighteen_idle 2>&1 | grep -E '^error|panicked|left|right|test result' -A2 | head -20`

## What is known (checked)
- The crowd test `movement_crowds::eighteen_walk_through_eighteen_idle` (`crates/sim/tests/movement_crowds.rs`, about 130–170) sends eighteen walkers through eighteen idle units and bounds how far the idle units end from where they stood: the mean at most 40 su, the farthest at most 96.
- One scene's scatter is chance: the last agent played it in eight variants, the idle units' block moved dx = 0, 1, … 7 su along x (the walkers' destination unchanged), with the commit's rule and without it. Moving the block 1 su changes the mean by up to 30 su; the bounds fail in 4 of the 8 variants without the rule and 5 of 8 with it; no walker failed in any.
- Its figures with the commit (dx: mean, farthest): 0: 41.3, 101.9; 1: 28.5, 92.0; 2: 26.8, 89.7; 3: 55.4, 159.9; 4: 46.5, 153.8; 5: 39.5, 120.9; 6: 30.3, 91.7; 7: 50.0, 124.7. The average of the means 39.8 su; the farthest of all 159.9.

## Your goals (one commit of your own on top of the one you take, `M17-TT: the crowd test over eight variants of its scene`)
1. **The test over eight variants**: the scene played eight times, the idle block moved dx = 0 to 7 su along x as above (a helper taking dx; the walkers' destination unchanged); each variant keeps the test's checks other than the two bounds; across the eight, the average of the means at most 48 su and the farthest of all at most 192 su (20 % over the figures above). Its doc says what it checks and why eight variants (one scene's scatter is chance), with your run's two figures. Keep its name or rename it to say it plays eight variants (then grep for other uses of the name).
2. **Run it**: green, your figures matching the ones above; the time it takes (say so if it is over 10 s).
3. **The checks**: `cargo test --workspace --test sim_movement --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (all green); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 columns.

## Running beside you
Two other agents work in their own worktrees, one on the same commit (other tests, not this one). Your cargo runs wait for the lock while their builds run.

## Commit
One commit of your own on top of the one you take (never amend that one), amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Anything but the crowd test** (its file's other tests, the sim's code, any value, the goldens, the design).
- **Comments**: no question numbers, change-entry numbers, phase names or history words ("now", "was", "before"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the test's name and shape; your figures (each variant's mean and farthest, the two across the eight); its run time; the checks; your commit's hash.
