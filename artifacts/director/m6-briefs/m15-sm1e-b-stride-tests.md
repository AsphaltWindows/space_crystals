# Task M15-SM1e-B: infantry walk in strides: the economy, production and structure tests strides move (finishing M15-SM1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Four earlier phases ran out of context from reading: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick ad16a50f6 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6b9768b3b9ffa327/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement` (StrideCycle, StridePattern, MaxSpeed, TurnRate, Rules, the Placeholder: the default stride and 1440°/s). The design's frame numbers are at 16 frames a second.

## What is done (commit `ad16a50f6`, WIP; it builds; formatted)
- **The model**: `MovementAttrs::Stride`, `StridePattern` and its check; `MovementModel::Stride` on the Light and Heavy infantry bases; `Mover::stride` saved and hashed; `crates/sim/src/movement/stride.rs` (`Stride::step`, `Stride::reached`: a step is the difference of the distance covered from the cycle's start, each rounded to `STRIDE_STEP_GRAIN`, 1/64 su), used by `follow` and the doorway walks; the speed changes; 16 defs; `Placeholder (Q0275)` on the two idle moves.
- **The exact steps**: a Peacekeeper's 6.40625, 6.390625, 1.609375, 1.59375 su (410, 409, 103, 102 sixty-fourths; 32 su a cycle of 8 ticks); a Guard's 8, 8, 2, 2 su (40 su a cycle). Invariant I3 allows them.
- **Green**: the 8 tests of `tests/stride.rs`, Urgency's, `oriented::soak`, `movement_collision::passing`, `reach_inset`.
- **`TestSim::face`** (`crates/sim/src/testing.rs`): turns a unit before a test starts. A unit spawns facing east; one sent west walks its turn as a small loop and ends about 7 su off its straight line.
- **The last full run**: `target/d1_failures.txt` (103: 46 goldens; your share below), `target/d1_full.txt`; the arrival-tick pattern: `stride_ticks` in `tests/behaviours_attack.rs`.

## Goal, in this order (amend the commit after each)
1. **Your failures** (in `target/d1_failures.txt`, these modules; nobody else touches their files): `agent_gathering` (`jam`, `line`, `trips`), `agent_supplies::station` (2), `recruit_gathering` (`crowds` 3, `rules`, `trips` 2: the trip tables), `production::exit` (2), `production::portals`, `popup::blocking`, `holding::entering`, `tunnel_network` (`crowds` 2, `eject`), `cults_construction::footprint`, `pilgrim_entity`, `prayer_mobile::inspire`, `research::neutral`, `research::retroactive`, and the client's `client::qa` (`crates/game/tests`: it asserts a 4 su step).
   - **Facing**: whether a standing walker ordered behind it walks the curve at once or turns in place first is open (question Q0276; as built: it walks the curve). Where a test's point isn't the turn, face its units toward their goal first (`TestSim::face`), so the test holds whichever way the answer goes; a test whose point is the turn keeps today's behaviour and says so.
   - **Each failure**: a test that pinned the constant speed (an arrival tick, a distance at a tick, a step's length, a trip's time): move its expectation to what the exact steps give, checked by hand, and its doc comment to say so. A failure strides don't explain is a fault: report it, don't bend it. A fix in `crates/sim/src/`: keep it small and name it in your report (another finisher works beside you).

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks): every failure left a golden, a replay that plays one, or the other finisher's share; list any other;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;

## Running beside you
**M15-SM1e-A** (movement, combat and behaviour tests, the doc checks and the placeholders' list: their files). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the files of your share and any small fix in `crates/sim/src/` it needs.

## Commit
The cherry-picked commit is yours: amend it; keep `WIP ` in its subject. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Vehicles' and aircraft's movement**, **the Mech's** (TurnRate kept), **the start jitter** (after the rate's switch), **the rate**, **re-recording a golden**, **the client's code** (its test `client::qa` is yours), **the computer players**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: your failures (each: why it moved, what you did, green or not); any fix in `crates/sim/src/`; any fault; the checks (each, green or not).
