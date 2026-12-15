# Task M13-B1c: the Blight Payload's game tests, part 1 (continuing M13-B1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Then read lines 9 to 22 of `/home/iv/dev/space_crystals/artifacts/director/m6-briefs/m13-b1-blight-payload-sim.md` (the rules and the design's locations; this brief replaces the rest of it). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read only the lines each edit needs (`grep -n`, then `sed -n 'A,Bp'`, 30 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from theirs (idle, built at this code), and build, in the background:
`git cherry-pick b2af1278d && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aaf9ff32694949960/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What the commit has (built, unit-tested, the goldens unmoved)
- **The tech** `Tech::BlightPayload` (the Grease Pit's E); **the toggle** `Ability::Payload { blight: bool }` (refused with `Reject::RequiresTech(Tech::BlightPayload)` before the research; a switch that keeps orders); `Object::payload`; the payload fixed in a missile at its launch (`Projectile::blight`).
- **`crate::blight`** (`crates/sim/src/blight.rs`): `Patch` (8 su world-aligned cells whose centres lie in its circle), its pickup and cleaning, `Blights`, `Poisoned` (the timer; 3 HP a second straight to HP; paused in stasis), `Object::blight`; unit tests in `crates/sim/src/blight/tests.rs` (the arithmetic: don't repeat it).
- **The tick step** `Sim::step_blight` (`crates/sim/src/sim/blight.rs`): expiry; the due Blight missiles lay their patches; the pickup at the landing by whole shape (buildings too) and the reveal; ground units' pickup each tick; the poisoning, on the map and held. `Sim::blights()` reads the patches.

## Goal: game tests, in a new module `crates/sim/tests/cults_research/blight.rs` (registered in that program's `main.rs`, as `last_resort` is; program `sim_construction`)
Model them on the Hand of Heaven's missile tests (`grep -rln HandOfHeaven crates/sim/tests | head -3`) and `cults_research/last_resort.rs` (`TestSim`, `grant_at`). Each test's doc comment says what it shows; cite design locations, never quote them. Amend the commit after each passing test:
1. The toggle refused before the research, and switching after it, the unit's orders kept.
2. After the switch, the next missile lands with no hits (no HP lost by the objects in its circle in the landing tick) and lays a patch at its landing point (`Sim::blights()`).
3. A missile in flight keeps its payload when the toggle is pressed: a Smite missile launched, then the toggle pressed, lands with its blast; the next one launched lays a patch.
4. A Militant standing in the circle at the landing is poisoned for its cells' share of the patch's 12 s (9 cells: 9/64 of it, about 1.7 s), losing 3 HP a second; a Colonists unit with Shields in the circle keeps its Shields while its HP drops.
5. A Militant walking 3 grid units through the fresh patch afterwards is poisoned for about 13 s; a second one following its track picks up nothing, while a third crossing beside the track does.
6. An aircraft over the patch is untouched; a building in the circle at the landing is poisoned for its footprint's share (a long time).
Then `cargo test --workspace --test sim_construction cults_research::blight`.

A test that shows a fault in the mechanics: fix the mechanics, keep the test, and say so in your report. A rule the tests can't settle from the design: report it, don't invent one.

## Running beside you
- The Director's merge gates (M14-E3's now), one build at a time beside you.

## Commit
The cherry-picked commit is yours: amend it after each test, its subject kept as it is (`WIP M13-B1: ...`: a later phase writes the rest of the tests and the docs). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The other tests** (stasis, underground and held units, overlapping patches, expiry, the reveal, saves: the next phase), **the docs**, **the client**, **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: each test's name and what it shows (with the numbers it checks); any fault found and fixed; any rule left unsure; the helpers you wrote that the next phase can use.
