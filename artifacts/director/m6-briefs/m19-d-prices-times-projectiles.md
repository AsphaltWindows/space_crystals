# Task M19-D: the Peacekeeper's price and the build times of the Peacekeeper, the Rocketman and the Guard; the Rocketman's missile and the Grenadier's grenade speeds

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a43d8b3ec48330ce5/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- `factions/gdo/structures/barracks.md` (Produces; Q: Build Peacekeeper; W: Build Rocketman); `factions/gdo/units/rocketman.md > Placeholder stats` (Cost; Normal attack); `factions/syndicate/structures/hideout.md` (Produces); `factions/syndicate/units/guard.md` (Not spammable); `factions/syndicate/units/grenadier.md > AttackAttributes` (ProjectileSpeed); `systems/units.md > Infantry relationships > Projectile speeds`.

## The values (balance values to playtest; never change one to make a test pass)
| What | Build | Design |
|---|---|---|
| Peacekeeper (Barracks recipe, `defs/gdo/structures/barracks.rs` about 33) | 50 Space Crystals, 5 s | **70 Space Crystals, 7 s** (its Shielded form is the same unit: no recipe of its own) |
| Rocketman (Barracks recipe, about 40) | 100, 10 s | 100, **7 s** |
| Guard (Hideout recipe, `defs/syndicate/structures/hideout.rs` about 48) | 125, 7.5 s | 125 (kept), **10 s** |
| The Rocketman's missile (`defs/gdo/units/rocketman.rs` about 58: `projectile_speed`); its Target Lock missiles take it from there (`combat::target_lock::attrs`: the weapon's own, homing; the def's test about 140 checks they match) | 256 su/s | **832 su/s** |
| The Grenadier's grenade (`defs/syndicate/units/grenadier.rs` about 62, and the Sonic Grenade's `projectile_speed` about 103, "its attack's grenade") | 128 su/s | **512 su/s** |

## Goal, in this order (amend your commit after each)
1. **The values**, as the table; each def's doc comment giving a number says the new one; the defs' own tests that pin them moved, citing the doc; `grep -rn` the old numbers in `docs/` (the playtest guides and the architecture docs: a doc giving a price, a build time or a projectile's speed says the new one) and `crates/ai/` (say what you found).
2. **The design's checks as tests**, in the test files beside each unit's (`grep -rln 'Peacekeeper\|Rocketman' crates/sim/tests | head`): at the Barracks, Build Peacekeeper takes 70 and the unit comes out 7 s later; a Rocketman comes out 7 s after it is queued; a Guard comes out of a Hideout 10 s after it is queued; the grenade's flight over 5 grid units is 0.625 s, 10 frames (`combat::flight_ticks`, as the Grenadier def's own test does for 4 grid units about 168, which moves from 32 frames to 8: the build's Range is still 4 grid units, the numbers pass moves it to 5), and a grenade thrown in a scene at 4 grid units lands 8 frames after it leaves; a Rocketman's missile over its Range of 6 grid units flies 8 frames, a Target Lock missile over its LockRange of 7, 9 (`combat::flight_ticks`: the distance over 52 su a frame, rounded up).
3. **The rest**: the full run (below); each test the values move (a unit's arrival tick, a projectile's landing tick, a fight's winner, an AI's first wave): its expectation moved, checked by hand (the new time against the old), its doc saying why; a failure the values don't explain is a fault: report it. **The goldens**: for each that moves, the first tick a value of the table touches it (a Peacekeeper, Rocketman or Guard queued, a missile or grenade fired), against the tick where it first differs; re-record (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`), each listed in your commit message with what moves it; a script's assert that moves: a tick-exact one to its tick, its doc saying why.

## Checks, once each at the end
- The full run, first: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`; again at the end, green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the five values, their tests and the goldens they move.

## Commit
One commit, subject `M19-D: the Peacekeeper's price, three build times, two projectile speeds`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any other number** (MaxSpeed, damage, ranges, timings, upgrade bonuses: other phases'), **any rule**, **the movement**, **the client's code** beyond what its tests need, **the computer players' code** (they read the prices; their timing moves: report it).
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the values (what `docs/` and `crates/ai/` held); your tests (each, green or not); the tests the values moved (each, why); the goldens re-recorded (each, the first touched tick against the first changed one); the AI games' first waves if you ran them; the checks (each, green or not); any gap.
