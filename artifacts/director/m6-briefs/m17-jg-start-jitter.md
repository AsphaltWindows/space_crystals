# Task M17-Jg: the start jitter's last doc and its checks (the seventh part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The map below is checked against the code: every line number and name in it was checked by the agent before you. Don't verify it and don't survey: open only the lines you change (about 15 around each), and the `Mover` struct once. Write code from your first calls: the agents before you who verified their maps spent their whole context reading; the one who trusted its map built the mechanism.** Read only the lines each edit needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal of yours is done, or when the Director's context message comes; never after your first run alone.**

**Hand back only when every goal of yours is done, or when the Director's context message comes; never after your first run alone.**

**Hand back only when every goal of yours is done, or when the Director's context message comes; never after your first run alone.**

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take the work (one commit, yours to amend: every test of it green) and seed your build cache from the last agent's worktree; no build yet:
`git cherry-pick 48b061e4e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad2a4a276595323e9/target target && echo seeded`

## What the commit has
The infantry's start jitter, built and tested: the option `SimConfig::start_jitter` (on in the client's games, `--no-jitter` to turn it off), the mark, the wait, its eleven tests (`crates/sim/tests/start_jitter.rs`), the Custom Game's exploration on, and a new golden game, `start_jitter` (`crates/sim/tests/golden/start_jitter.rs`, `start_jitter.json`, `golden_start_jitter` in `crates/sim/tests/golden/main.rs`): a dozen Peacekeepers with the option on, ordered at tick 4 and re-ordered while walking at tick 44; its checks: the draws of both orders include waits of 0, 1 and 2; each unit stands until tick 4 plus its wait and sets off then; from tick 44 each walks on for its wait without turning, then turns; each new order is the unit's at once; at the end all stand idle within 2 tiles of the point. The docs of `movement-and-collision.md`, `commands-events-replays.md`, `qa-mode.md` and `map-editor.md` are written.

## Your goals (amend your commit after each)
1. **The golden game's sentence** in `docs/architecture/replays-and-golden-hashes.md`: the golden hashes' list (lines 60 to 80: its count of games, "sixty-four", is stale: count the test functions named `golden_` in `crates/sim/tests/golden/main.rs` and write that number in words) and the games' sentences (near 324 to 330, after `syndicate_grenade`'s): one sentence for `start_jitter`, its ticks and what it checks, from the game's module doc (`crates/sim/tests/golden/start_jitter.rs`). Edit those lines only: the list is one long item; never reflow it.
2. **The playtest docs**: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test game playtest_docs 2>&1 | grep -E 'FAILED|test result|panicked' -A5 | head -20`; if it fails for docs out of date, `UPDATE_DOCS=1` the same command, then the command again without it, green.
3. **The checks**: `cargo fmt --all -- --check` (if it fails, `cargo fmt --all`, then check again); `cargo clippy --workspace --all-targets -- -D warnings` (each warning fixed in the commit's own code); comment lines at most 120 columns in the files the commit touches (`git show --stat HEAD`, then a check of each added line's length).

Then amend: the subject `M17-J: the infantry's start jitter` (no `WIP`), its body listing what the commit does in a few lines; and report.

## Running beside you
Another agent works on the turn in place in its own worktree; the Designer's and the Art Director's sessions commit their own files to master.

## Commit
Your one commit: the one you take (`WIP M17-J: the infantry's start jitter`), amended as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any value** (damage, phases, speeds, ranges, sight, HP, costs), **any rule but the start jitter's**, **the computer players' code**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs, and no phase names: cite design locations only, never quote them.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: each goal done and green or not; anything that failed and how you fixed it.
