# Task M19-E: the Disciple trains in 5 s

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-afef8b4ab27533387/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- `factions/cults/structures/cathedral.md` (Trains); `factions/cults/units/disciple.md` (Cost).

## The value (a balance value to playtest; never change it to make a test pass)
| What | Build | Design |
|---|---|---|
| Disciple (the Cathedral's recipe, `defs/cults/structures/cathedral.rs` about 43) | 75 Space Crystals and a Recruit, 20 s | 75 and a Recruit, **5 s** (80 frames) |

## Goal, in this order (amend your commit after each)
1. **The value**: the recipe; a doc comment giving the time says the new one; the defs' own tests that pin it moved, citing the doc; `grep -rn` the old time in `docs/` (a playtest guide or an architecture doc giving it says the new one) and `crates/ai/` (say what you found).
2. **The design's check as a test**, beside the Cathedral's or the Disciple's tests (`grep -rln 'Disciple' crates/sim/tests | head`): a Disciple comes out of the Cathedral 80 frames after it is queued.
3. **The rest**: the full run (below); each test the value moves (a Disciple's arrival tick, a Shroud's first tick, a fight's winner): its expectation moved, checked by hand (220 frames sooner), its doc saying why; a scene's setup moves only to keep what the scene shows, its doc saying so; a failure the value doesn't explain is a fault: report it. **The goldens**: for each that moves, the first tick a Disciple is queued, against the tick where it first differs; re-record (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`), each listed in your commit message with what moves it; a script's assert that moves: a tick-exact one to its tick, its doc saying why; the client's playback (`cargo test --workspace --test game golden_games_play_back_in_the_client`).

## Checks, once each at the end
- The full run, first: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`; again at the end, green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the one value, its tests and the goldens it moves.

## Commit
One commit, subject `M19-E: the Disciple trains in 5 s`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any other number** (the Disciple's price, its other numbers, any other unit's: other phases'), **any rule**, **the movement**, **the client's code** beyond what its tests need, **the computer players' code** (they read the prices; their timing moves: report it).
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the value (what `docs/` and `crates/ai/` held); your test; the tests the value moved (each, why); the goldens re-recorded (each, the first touched tick against the first changed one); the checks (each, green or not); any gap.
