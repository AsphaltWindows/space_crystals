# Task M17-G2a: the golden games at 32 frames a second: four air games

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take the switch to 32 frames a second, gathered, and the infantry's new damage and attack phases (fifteen commits), then M17-G2's commit (the sixteenth: the Cults' and the Syndicate's games; it carries the Director's fix to the harness, `golden_json` writing the rate); none of the sixteen is yours: never amend them. Then seed your build cache and run the goldens, in the background:
`git cherry-pick bb9df48eb..ce0518beb && git cherry-pick 8e7f66e62 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6c23ce316598f7c9/target target && cargo test --workspace --test sim_golden --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/first_run.txt; grep -c FAILED target/first_run.txt`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds (`> Units in the design docs`): a game that orders something at a time orders it at the same seconds at 32. `systems/units.md > Infantry relationships` gives the infantry's damage and attack phases your base now has. Each game's own design locations are in its module's docs.

## What you do
The golden games (`crates/sim/tests/golden/`, `docs/architecture/replays-and-golden-hashes.md`) were written and recorded at 16 frames a second, with the infantry's old damage and phases, and every one fails now. Yours are the four air games of `airfield.rs`, `anti_air.rs`, `dragonflies.rs` and `drones.rs` (the test functions in `main.rs` name each game and its module). For each game:
- **Its script, re-timed to the same seconds**: a tick that means a time (an order's tick, a wait, the game's `END`, a scene check's tick) doubles, written through `secs(..)` where the game means seconds; an amount a tick halves (through `per_sec`); a literal meaning one tick (the next tick) stays 1. A tick in a doc or a name says its value at 32.
- **Its scene checks** (`expect`s, asserts on what happens): each re-derived from its cause at 32 and the new values (which unit, which hit, which phase), never copied from a run without its cause; a tick-exact check to its new tick, its doc saying why. An outcome that is the game's point (the game's doc and name say it) is kept by the least change of setup (a unit more, an order a few ticks earlier), with its reason in the doc; an outcome beside its point takes the new one.
- **Its description** in `docs/architecture/replays-and-golden-hashes.md` (the golden hashes' list: one long list item; edit only your games' sentences, never reflow the item): its ticks and times at 32, from your game.
- **Its recording**: `SC_BLESS=1 cargo test --workspace --test sim_golden golden_<name>`, once its script and checks are right; then the game again without `SC_BLESS`, green.
- **Not yours**: `harness.rs` (its checkpoint every 32 ticks stays), the shared helpers (`crates/sim/src/testing.rs`, `crates/sim/src/testing/`), the sim's code and defs, and every other game (the Cults' and the Syndicate's, done in the sixteenth; the GDO's, the Colonists' and the small games, done in another worktree). A game failing for a reason that is not its script, its checks or the values (a panic, an invariant broken in the sim's code): report it, with the tick and the cause you found.

## What the others left you
- `airfield.rs` and `anti_air.rs`: re-timed in the sixteenth commit (M17-G2c), neither green nor recorded. `anti_air` failed at line 222 (tick 1485): a Sparrow died before `LOCK` (1830), shot by a cause not found yet (find which Rocketman's missile killed it and why it comes sooner at 32: the Rocketman's attack phases are new, `systems/units.md > Infantry relationships`). The game's point is the Target Locks: keep them by the least change of setup (a later rally or Move), its reason in the doc.
- `dragonflies.rs`, `drones.rs`: not started. Their productions' waits (`+319`, `+639`) take `+639`, `+1279`; rises, descents, ejects and a rearm of 64 frames double.
- Every other golden of the Cults and the Syndicate is done in the sixteenth, their sentences in the goldens doc too; the GDO's, the Colonists' and the small games are done in another worktree and fail in yours: leave them.

## Goals, in this order (amend your own commit after each game)
1. **Each of your four games green**, in the order above, each with its sentence in the goldens doc at 32 (a line at a time, never reflowing the list item: a line that grows past 120 columns moves its last words to the next line, that line only).
2. **The checks**, once each at the end: `cargo test --workspace --test sim_golden --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (only the GDO's, the Colonists' and the small games fail, none of yours); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 columns (`git diff HEAD~1 -- crates | grep '^+' | awk 'length > 121' | grep -c '//'` prints 0).

Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Running beside you
The GDO's, the Colonists' and the small games, in another worktree: edit no file of theirs, nor any other game's sentence in the goldens doc. The Art Director's and the Designer's sessions commit their own files to master (`art/`, `artifacts/`).

## Commit
One commit of your own on top of the sixteenth (`M17-G2a: the four air games at 32 frames a second`), made once your first game is green, amended after each game (`git commit --amend`; never a second commit; never amend the sixteenth), its message listing each game re-recorded and, for each scene check that moved, its cause in a few words. It ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The design's numbers or rules**, **the sim's code and defs**, **the client's code**: never change one to make a game pass.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs, and no phase names: cite design locations only, never quote them.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: each game (green or not; each scene check moved and its cause; any setup changed to keep a game's point, and why); anything not a script's or a value's; the checks, each green or not.
