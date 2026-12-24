# Task LF-C: the code comments at 32 frames a second

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The 32 fps line is a chain of commits on master's `80ef6f056`, not yet merged: the sim runs at 32 ticks a second (`crates/sim/src/units.rs`, `TICKS_PER_SECOND`), with the movement rules, silhouettes and tests that go with it. Its docs are at 32. Some code comments still give speeds per tick from 16 frames a second, for instance:
- `crates/sim/tests/movement_crowds.rs`: the Peacekeeper "2 su per tick" and the Guard "2.5 su per tick", and a walk of "624 su at 2 su per tick is 312 ticks" behind a test bound; the def gives the Peacekeeper `per_sec(144.0)`, 4.5 su a tick at 32;
- `crates/sim/src/movement/tracked/corner.rs`' module docs: the Hand of Heaven's corner speeds "4.5 su a tick, 45° at 3.9, a right angle at 2.8".

About 214 such figures sit in 117 files; many are right at 32, some aren't. Five module docs also begin with a slice tag (`//! (G) Crowds`, `//! (A1) …`). This pass checks every per-tick figure in the comments against the code at 32 and removes the slice tags. **Comments**, and a test bound only where it rests on a wrong figure.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line on it, seed your build cache from the line's last pass, then run the comment checks, in the background:
`git cherry-pick 80ef6f056..43cc9c1da && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a9659cf4b647f9875/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_game design_citations --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result|panicked' > target/lfc_base.txt`
(If a cherry-pick stops on a conflict, stop and report it; don't resolve it.)

## Where the values come from
- **Time**: `crates/sim/src/units.rs` (`TICKS_PER_SECOND` = 32, `secs`, `per_sec`, `per_sec2`).
- **Speeds and accelerations**: the defs (`crates/sim/src/defs/**`) give them per second (`per_sec(…)`, `per_sec2(…)`); a speed per tick at 32 is the speed a second ÷ 32, an acceleration per tick per tick ÷ 32².
- **Measured figures**: a comment's figure measured by a test takes that test's value (its constant or its assertion and the arithmetic in its doc comment; the line re-derived its tests).

## Your goals, in this order (one commit of your own on top of the line, `LF-C: the code comments at 32 frames a second`, amended after each)
1. **The base**: your first command's list (it passes).
2. **Every per-tick speed or acceleration in a comment** (`grep -rnE '[0-9.]+ su (a|per) tick|[0-9.]+ su/tick' crates --include=*.rs`, then the lines round each hit), checked against the code at 32:
   - a right figure stays;
   - a wrong unit speed is given in su a second from its def, or in su a tick at 32 where the comment follows the code's arithmetic per tick;
   - a measured figure takes its test's value, or, where no test or rule gives it, the comment keeps its point without the figure;
   - **a test bound that rests on a wrong figure** is re-derived from its terms, a margin meant as time kept in seconds (a margin of N ticks at 16 frames a second is 2N ticks at 32), and the test run alone: green, or listed in your report with its run's value (never loosened past the derivation).
3. **Every mention of 16 frames a second in a comment** (`grep -rnE '16 (frames|ticks) a second|16 fps|at 16\b' crates --include=*.rs`): one that gives the design's own frame-based rule (a frame's acceleration at the design's 16 frames a second, read as a rate a second) stays; a stale figure is fixed as in goal 2.
4. **The slice tags**: the five module docs that begin with one (`grep -rnE '^//! \([A-Z][0-9]?\) ' crates`) begin with what the module is.
5. **The checks**, once each at the end:
   - `cargo test --workspace --test sim_game design_citations --no-fail-fast` passes, and every test whose file's code you changed (a bound) passes, run by name;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings` (its doc lints read comments);
   - every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
One other pass works on the line in its own worktree, on two golden games' faults: **leave its files**: `crates/sim/src/movement/collide/contact.rs`, `crates/sim/src/movement/collide/contact/tests.rs`, `crates/sim/src/movement/follow.rs`, everything under `crates/sim/tests/golden/`, `crates/game/tests/replay.rs` and `docs/`. A figure you find there goes in your report instead. The Director merges. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own on top of the line, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Never amend the line's commits. Commit as soon as the first file is done, and amend after each goal. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the goals**: no code but a test bound of goal 2; no defs; no golden.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to", "at 16" as history). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the base;
- the figures checked, changed (a count, three examples with their source) and dropped;
- each test bound re-derived, and its run;
- the mentions of 16 frames a second kept and fixed (counts);
- the slice tags;
- figures in the other pass's files, with their lines;
- the checks;
- your commit's hash.

## Decided later by message (these stand over anything above)
- **One more goal, after goal 4 and before the checks: the tick counts in comments outside the test modules.** List them with `grep -rnE '^\s*//.*\b[0-9]+ ticks?\b' crates/*/src --include=*.rs | grep -v '/tests' | grep -v 'tests.rs'` (about 49). Check each against the code at 32, as goal 2 does. For example, `crates/sim/src/suppress.rs`' module docs say the status "lasts 64 ticks", but its def gives `duration: 4.0` seconds, which is 128 ticks at 32. A right count stays. A wrong one is given in seconds, with its ticks at 32 where the code counts ticks. Leave the other pass's files as before. The report gives a count for these too.
