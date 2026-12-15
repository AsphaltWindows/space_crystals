# Task M15-SM3e: infantry's walked sidestep: its spot fixed where it starts; the crowd test settled (the fifth of six phases of M15-SM3)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last one's worktree (built at nearly its code) and build, in the background:
`git cherry-pick 38b908657 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a104645fbdbff35a8/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement > Rules` (Turning: standing or walking, a stride walker that changes direction takes the fastest sequence: it walks the curve, turning up to its TurnRate each frame then stepping, or it stops at once, turns in place without stepping and sets off with its stride at its first step; how fastest is found is ours) and (Unordered moves are walked too) and `> UnitCollision` (Friendly yielding; Units that already overlap > Idle units push apart): a StrideMovement unit's sidestep and its push-apart nudge are walked like any walk: it turns towards where it must go at its TurnRate, strides there, and ends facing that way. A yielding HoverVehicle keeps its behaviour. The design's frame numbers are at 16 frames a second.

Also `systems/units.md > Friendly yielding` and `> StrideMovement > Rules` (Unordered moves are walked too: the unit turns towards where it must go and strides there, ending facing that way; Turning, its Details: the fastest sequence, settled).

## What is done (commit `38b908657`, WIP)
- **The fastest turn** (`movement/stride.rs`: `walks_curve` about 116, `walk_to` about 162; `movement/follow.rs` about 186 to 250) and **the two unordered moves walked** (`separate::step`, `movement/separate.rs` about 39; `yielding::sidestep`, `movement/yielding.rs` about 307, its spot `pos + dir * left` recomputed each tick; `apply` about 374; `Sidestep::new`, `mover/sidestep.rs` about 30).
- `sim_movement` green but for `eighteen_walk_through_eighteen_idle` (`tests/movement_crowds.rs` about 135 to 170): the farthest idle unit ends 120 su from its place against a bound of 96 (the mean 34 within 40). The earlier phase traced it: all 120 su are unit 24's own 21 sidesteps (182 su walked); 87 su of them are requests chained from unit 30's sidesteps (a walked sidestep's steps follow the facing as it turns, so it sweeps sideways into its neighbours), 25 su unit 17's requests, 8 su unit 11's; the push-apart moves it 0; the spot drifts 1 to 7 su sideways a sidestep (each tick's step off the direction moves it).
- The sharp corner: `movement::tests::a_sharp_corner_is_taken_by_the_quicker_sequence` (the lib), green.

## Goal, in this order (amend the commit after each)
1. **The sidestep's spot fixed where it starts**: where it must go is its start plus its direction times its distance, set when the sidestep starts (held in `Sidestep`), never moved by a step taken off the direction; what is left of it (for the chained requests' distance, and for its end) measured to that spot; a sidestep cut short by its time still ends where it got to. A non-stride unit's sidestep moves as it does now (straight along its direction). Then run the crowd test and write down the farthest and the mean for each owner.
2. **The crowd's bound**: if the farthest still passes 96, move the bound to what the run gives with a margin (and the mean's, if it passes 40), the test's doc saying, in the present tense, how the block parts (the idle units walk their sidesteps, sweeping sideways as they turn, so their neighbours are asked on), with the figures; the doc's account of how the block was pushed ahead in the past goes (no history in a comment). If it is under, the doc likewise, with its figures.
3. **`TestSim::face`'s doc** (`crates/sim/src/testing.rs` about 255): what a walker does (from standing, an about-turn turned in place; walking, the quicker sequence). `yielding::sidestep`'s `#[allow(clippy::too_many_arguments)]`: `#[expect(clippy::too_many_arguments, reason = "...")]` as `movement.rs` has them.
4. **The settled question**: `walks_curve`'s `Placeholder (Q0278)` mark goes (the design settled it: a turn in place steps in the tick its turn completes; the quicker sequence at every point of the stride, with no angle threshold); its doc cites `systems/units.md > StrideMovement > Rules` (Turning). No question numbers or change-entry numbers in code or docs.

## Checks, once each at the end
- `cargo test --workspace --test sim_movement` and `cargo test --workspace --lib movement::` (first among the checks);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M15-AP1e** (limited-arc turrets: `combat/`, `orders/`, a disable test) or the Director's merge of it. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the stride walker's sidestep, the crowd test and the two docs above.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-SM3: infantry turn by the fastest sequence; they walk the make-way sidestep and the push-apart nudge` (the last phase writes the moves' tests, runs everything, and does the goldens and the docs). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Vehicles' yielding** (a HoverVehicle's sidestep stays), **the strides' rhythm** (`stride.rs`' steps and pattern), **the start jitter** (after the rate's switch), **infantry's shapes** (round, a later phase's), **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the fixed spot (how `Sidestep` holds it; what changed in `sidestep`); the crowd (each owner's farthest and mean, after; the bound moved or not, to what); the two docs; the mark; the checks (each, green or not); any gap.
