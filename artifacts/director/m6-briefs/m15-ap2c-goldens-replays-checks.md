# Task M15-AP2c: the approach to a firing position: the goldens, the recorded replays, the checks (the last phase of M15-AP2)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in this task's commit, seed your build cache from the last phase's worktree (built at its code) and build, in the background:
`git cherry-pick a5ef4d7a3 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a44eace7b423eaabe/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm` (step 2: within the arc, any part of the target's shape counts; step 4: the approach to a firing position, which needn't face the target squarely, turning in place part of the same reckoning; Pursuit braking for units with a turret), `> AttackingLocation`, `> AttackingObject > Target inside MinRange`. The design's frame numbers are at 16 frames a second.

## What is done (commit `a5ef4d7a3`, WIP)
- **The approach planner** (`crates/sim/src/orders/approach.rs`, its module docs describe it): a unit whose weapon's arc is less than a full turn plans the fastest way to a firing position (a tile search with headings, turning in place priced in); a way that arrives with the target in Range and arc is driven through its end; a tile counts where its stop keeps the target; a stop is priced at when the unit first fires; a hull whose spin the tiles cut creeps toward its mark (`Mover::creep_to`). Every measured cell fires no later than the old way.
- **The tests moved**, each with its cause in its doc; the scenes (`tests/approach.rs`); fmt, clippy, `design_citations` green.
- **The last full run** (the last phase's: your `target/full_out2.txt`): only the goldens (`sim_golden`: `golden_colonists_carrier`, `golden_colonists_psion`, `golden_cults_bastion`, `golden_hand_of_heaven`, `golden_syndicate_air`, `golden_syndicate_lasers`, `golden_syndicate_vehicles`), the client's recorded replay (`game`: `replay::golden_games_play_back_in_the_client`) and the two own-blast asserts of goal 1 (`sim_construction`: `attacking_the_ground_out_of_its_arc_it_repositions_and_keeps_shelling_the_spot`, `tests/vehicle_assembly/mortar.rs` about 581, the Bike at 98.7 HP; `attacking_the_ground_at_its_min_range_beside_it_it_loops_round_and_fires_from_beyond_it`, about 608, at 86.7 HP) fail.

## Goals, in this order (amend the commit after each)
1. **The two own-blast asserts off the failing list** (`tests/vehicle_assembly/mortar.rs`: `attacking_the_ground_out_of_its_arc_it_repositions_and_keeps_shelling_the_spot` and `attacking_the_ground_at_its_min_range_beside_it_it_loops_round_and_fires_from_beyond_it`): the Bike's own blast hurts it in these scenes, and whether that may happen is an open design question. Move each one's own-blast assert into a test of its own (the same scene through the same helper, asserting only that the Bike is unhurt), marked `#[ignore = "Placeholder (Q0292): the Bike's MinRange and its own blast"]`; the scenes' other asserts stay in the first test, green. This mark is the only place a question number may appear, and only while the question is open.
2. **The list**: `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moved).
3. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`: it cuts a whole run's later failures), then `grep -c FAILED` and `grep -c 'test result'` on it, and `grep FAILED` for the list. Only the goldens and the client's recorded replay (`replay::golden_games_play_back_in_the_client`, `crates/game/tests/replay.rs` about 488) should fail. Any other failure: find why; one the rules explain, moved, checked by hand, its doc saying so; else report it.
4. **The goldens' causes**: `cargo test --workspace --test sim_golden 2>&1 | grep -E 'FAILED|diverges at tick' > target/goldens.txt` gives each golden's first diverging checkpoint. The planner touches only units whose weapon's arc is less than a full turn, so the cause to check is when: a golden must diverge in the checkpoint interval holding its first approach or after it (such a unit planning a way to a firing position: an Attack or Attack Ground order, or a target it acquires, out of its Range or arc; or a hull whose spin the tiles cut, creeping). Find each golden's first such tick with one throwaway print (where `orders/approach.rs`'s search runs, and where `Mover::creep_to` is set; taken out after) and one run of all the goldens; list them beside the diverging ticks. A golden diverging before its first approach isn't re-recorded: trace it and report it.
5. **Re-record** the goldens that pass that check (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`, or all at once with no name; a golden whose script asserts a fight's outcome: its asserts hold, read from its run, or report it; a game whose end moves: its end tick set as its own doc comment says, nothing else in a script), then the client's recorded replay: find how it takes its recording (grep the test for its file and any `SC_BLESS`), re-record it, and see it green.
6. **The checks** below, the full run first.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` as in goal 3: no failure;
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs`.

## Running beside you
**M18-R2b** (round infantry: movement and gathering, on master's code; no goldens). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the goldens, the recordings, the generated list and the checks.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-AP2: a unit whose weapon's arc is less than a full turn plans the fastest way to a firing position`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The rules' code** (`orders/`, `movement/`, `combat/`, `shape.rs`): a failure the rules don't explain goes in your report; **the client's code**, **the computer players**.
- **The goldens' causes**: a golden diverging before its first approach isn't re-recorded: it goes in your report, with its diverging tick and its first approach tick.
- **The design.** A gap or contradiction goes in your report. No question numbers (but goal 1's mark), change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the two own-blast tests; the full run (the two counts; any failure beside the goldens and the replay, what you found); the goldens (how many re-recorded; any diverging before its first approach, by name, both ticks; the scripts' asserts); the client's replay; the checks (each, green or not); any gap.
