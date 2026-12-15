# Task M15-SM3f: infantry's turn and walked moves: the moves' tests, the settled loop marks, the full run, the gathering figures, the docs (the fifth of six phases of M15-SM3)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last one's worktree (built at its code) and build, in the background:
`git cherry-pick 920ee9645 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac77fb4f1ca92a019/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement > Rules` (Turning: standing or walking, a stride walker that changes direction takes the fastest sequence: it walks the curve, turning up to its TurnRate each frame then stepping, or it stops at once, turns in place without stepping and sets off with its stride at its first step; how fastest is found is ours) and (Unordered moves are walked too) and `> UnitCollision` (Friendly yielding; Units that already overlap > Idle units push apart): a StrideMovement unit's sidestep and its push-apart nudge are walked like any walk: it turns towards where it must go at its TurnRate, strides there, and ends facing that way. A yielding HoverVehicle keeps its behaviour. The design's frame numbers are at 16 frames a second.

Also `systems/units.md > Friendly yielding` and `> StrideMovement > Rules` (Unordered moves are walked too: the unit turns towards where it must go and strides there, ending facing that way; Turning, its Details: the fastest sequence, settled).

## What is done (commit `920ee9645`, WIP; `sim_movement` 170 green, the lib's `movement::` 92 green, fmt and clippy clean)
- **The fastest turn** (`movement/stride.rs`: `walks_curve`, `walk_to`; `movement/follow.rs`), settled by the design (its doc cites it).
- **The two unordered moves walked**: `separate::step` (`movement/separate.rs`); `yielding::sidestep` (`movement/yielding.rs`) to its spot `Sidestep::to` (`mover/sidestep.rs`: set where the sidestep starts, `from + dir * dist`; in the state hash); a HoverVehicle's sidestep straight along its direction.
- **Tests**: the turn (`tests/stride.rs`; the corner, `movement::tests::a_sharp_corner_is_taken_by_the_quicker_sequence`), the moved ones in `movement_collision/passing.rs`, `movement_separate.rs`, `movement_yield/yielding.rs`, the crowd (`movement_crowds.rs`: the idle block ends 16 su from its places on average, 57 at most).

## Goal, in this order (amend the commit after each; stop at the end of goal 5: no goldens)
1. **Tests of the moves** (`tests/movement_yield/` and `tests/movement_separate.rs`, with their helpers): a unit walked through a group of its own idle infantry: each one that makes way turns and takes the stride's steps aside (a Peacekeeper's 6.4, 6.4, 1.6, 1.6 su), never stepping sideways with its facing kept, and ends facing its move's way; a Recruit stopped overlapping another idle unit turns and walks off in strides until clear, ending facing its last move's way; a yielding HoverVehicle's move unchanged.
2. **The settled loop marks**: the `Placeholder (Q0276)` comments that describe a standing walker's U-turn walked as a loop (`crates/sim/tests/queued_group_destinations.rs` about 228, `crates/sim/tests/reach_inset/attack_behind_friends/no_room.rs` about 193 and 238; `grep -rn 'Q0276' crates docs`): the design settled it (from standing, an about-turn is turned in place; the quicker sequence otherwise: `systems/units.md > StrideMovement > Rules`, Turning): each mark goes, and each test's expectation and doc follow what the rules give, checked by hand.
3. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`: it cuts a whole run's later failures), then `grep -c FAILED` and `grep -c 'test result'` on it (the test binaries, about 35), and `grep FAILED` for the list. A test that pinned a loop from standing, a glide or an about-turn's cost moves to what the rules give, checked by hand (the turn's ticks, the steps' sum), its doc saying so. **The goldens' failures** (`sim_golden`): list them by name only, unfixed: the last phase re-records them on top of another merge. A failure the rules don't explain is a fault: report it.
4. **The gathering figures** (`factions/cults/economy.md > Economy check`; `grep -rln 'recruit_gathering\|agent_gathering' crates/sim/tests | head`): a lone Recruit at a 1-tile gap, the crowds (3 a patch, 5 on a 2-tile face, the 6 Recruits along a long side), the Syndicate Agents': report each before and after, against its target; the checks' placeholder band (16%) stays, never retune the Recruit; a test whose figure moves keeps its band.
5. **Docs**: the StrideMovement bullet in `docs/architecture/movement-and-collision.md` (the turn by the fastest sequence; the sidestep and the push-apart walked; the sidestep's spot fixed where it starts), `stride.rs`' module doc, `docs/playtest/placeholders.md` regenerated (`UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs`).

## Checks, once each at the end
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs`.

## Running beside you
**M15-AP1f** (limited-arc turrets: `combat/`, `orders/`, and four test files: `hand_of_heaven/hull.rs`, `vehicle_assembly/mortar.rs`, `air/strafing.rs`, `campus_research/improved_communications.rs`; it merges first, with its goldens). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the stride walker's turn and walked moves: their tests, the tests they move (not the goldens), the gathering figures and the docs above.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-SM3: infantry turn by the fastest sequence; they walk the make-way sidestep and the push-apart nudge` (the last phase does the goldens and the checks). Its message ends with:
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
At most 10 lines: the moves' tests (each, green or not); the loop marks (each test, what it pins now); the full run (the two counts; each non-golden failure: moved, how, or not explained; the goldens failing, by name); the gathering figures (each before and after, against its target); the docs; the checks (each, green or not); any gap.
