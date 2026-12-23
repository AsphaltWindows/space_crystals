# Task LF-D: the docs at 32 frames a second

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The 32 fps line is a chain of commits on master's `80ef6f056`, not yet merged: it moves the sim from 16 to 32 frames a second, with the movement rules, silhouettes and tests that go with it. The doc comments and `docs/architecture/` were brought to 32 on the line, but three docs outside that folder still give 16 fps figures:
- `ARCHITECTURE.md > Time, space and units`: "the sim runs at 16 ticks per second".
- `docs/movement.md` (about 1,470 lines, the movement technical design that code comments cite by section number): section 1's table (16 ticks/s, speeds in su a tick), the gaps table of section 2, and sections 5 and 6 (stuck after 24 ticks, re-route waits of 8, 16 and 32 ticks, a give-up at 104 ticks, `Movement::jammed_ticks` = 12, and per-tick distances).
- `docs/tuning.md` (a few tick figures).

This pass brings those three docs to the code at 32 frames a second, and rewrites their sentences that record history to say the rule as it stands. **Docs only**: no file under `crates/` changes.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line on it, seed your build cache from the line's last pass, then run the doc checks, in the background:
`git cherry-pick 80ef6f056..f44fa760a && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a9659cf4b647f9875/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock sh -c 'cargo test --workspace --test sim_game design_citations --no-fail-fast 2>&1; cargo test --workspace --test game playtest_docs --no-fail-fast 2>&1' | grep -E '^test .* FAILED|^test result|panicked' > target/lfd_base.txt`
(If a cherry-pick stops on a conflict, stop and report it; don't resolve it.)

## Where the values come from
- **Time**: `crates/sim/src/units.rs` (`TICKS_PER_SECOND` = 32, `secs`, `per_sec`). A duration in the code is `secs(x)`, which is `x × 32` ticks rounded to the nearest tick.
- **Tuning**: `crates/sim/src/tuning/*.rs` (`movement.rs`: `stuck_ticks` = `secs(1.5)`, `jammed_ticks` = `secs(0.75)`, `repath_waits`, `give_up_ticks()`, `yield_wait_ticks()`; `gathering.rs`: `leg_retry_ticks` = `secs(2.0)`; and so on). Read each value the doc names, `grep -n` then `sed -n`.
- **Defs**: `crates/sim/src/defs/**` give speeds and accelerations per second (`per_sec(…)`); a speed per tick is the speed a second ÷ 32, an acceleration per tick per tick ÷ 32².
- **Measured values**: a doc figure measured by a test (the doc often names the test or the scene) takes that test's value at 32 frames a second (the line re-derived its tests): `grep -rn` the test, read its constant or its assertion and the arithmetic in its doc comment.

## Your goals, in this order (one commit of your own on top of the line, `LF-D: the docs at 32 frames a second`, amended after each)
1. **The base**: your first command's list. Both checks pass.
2. **Every figure in ticks, frames or su a tick** in the three docs (`grep -nE '\b[0-9]+(\.[0-9]+)? (ticks?|frames?|su a tick|su per tick|su/tick)\b|_ticks\`? = [0-9]+|ticks/s' <file>`, then the sentences round each hit), checked against the code:
   - A rule's timing is given in seconds, as the design gives it; its ticks at 32 are added only where the code counts ticks (a tuning value: `stuck_ticks` = `secs(1.5)`, 48 ticks).
   - A speed or an acceleration is given in su a second (su a second² for an acceleration), from the def.
   - A measured figure takes its test's value at 32, or, where no test or rule gives it, the sentence keeps its point without the figure.
   - A figure you can't source is listed in your report, with its line, and left as it is.
3. **History**: every sentence of the three docs that records history says the rule as it stands, or goes: what the code or the docs did before (`no longer`, `used to`, `is gone`, `was replaced`, `until the design`, `the first approved text`, `before the …`, `now` and `was` in that sense), old figures and the measurements of an earlier build. Milestone, phase and slice names go too: `docs/movement.md`'s title (`M1 …`) and its section tags (`(Y)`, `(H1)` and the like). The status line, the decisions list and the gaps table at the top of `docs/movement.md` stay as sections, each row saying the rule as it stands and its design citation. **The meaning stays**: a rule, a reason or a design citation is kept, reworded.
4. **The checks**, once each at the end:
   - the two doc checks of your first command: both pass;
   - every line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- ARCHITECTURE.md docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing (a table row excepted);
   - section numbers unchanged (code comments cite `docs/movement.md > 6.5` and the like): `grep -nE '^\*\*[0-9]+\.[0-9]+ ' docs/movement.md` lists the same numbers before and after.

## Running beside you
One other pass works on the line in its own worktree: it fixes two golden games' faults in the code and may touch `docs/architecture/` and a paragraph of `docs/movement.md`. The Director merges your commit with it. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own on top of the line, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Never amend the line's commits. Commit as soon as `ARCHITECTURE.md` is done, and amend after each goal. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the three docs**: no file under `crates/`, `docs/architecture/`, `docs/playtest/` or `docs/economy_oracle.md` (run on demand, its figures not maintained).
- **Docs**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words. Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the base;
- per doc: the figures changed (a count, and three examples with their source), the history sentences rewritten (a count);
- the figures you couldn't source, with their lines;
- the checks;
- your commit's hash.
