# Task M15-AP2c2: the approach to a firing position: two goldens' scripts traced, the last goldens, the client's replay, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in this task's commit, seed your build cache from the last phase's worktree (built at its code) and build, in the background:
`git cherry-pick a5c7b956e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a576ca02d45795684/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm` (step 2: within the arc, any part of the target's shape counts; step 4: the approach to a firing position, which needn't face the target squarely, turning in place part of the same reckoning; Pursuit braking for units with a turret), `> AttackingLocation`, `> AttackingObject > Target inside MinRange`. The design's frame numbers are at 16 frames a second.

## What is done (commit `a5c7b956e`, WIP)
- **The approach planner** (`crates/sim/src/orders/approach.rs`, its module docs describe it): a unit whose weapon's arc is less than a full turn plans the fastest way to a firing position (a tile search with headings, turning in place priced in); a way that arrives with the target in Range and arc is driven through its end; a tile counts where its stop keeps the target; a stop is priced at when the unit first fires; a hull whose spin the tiles cut creeps toward its mark (`Mover::creep_to`). Every measured cell fires no later than the old way.
- **The tests moved**, each with its cause in its doc; the scenes (`tests/approach.rs`); the two own-blast asserts in tests of their own, ignored with a placeholder mark while a design question is open (`tests/vehicle_assembly/mortar.rs`); `docs/playtest/placeholders.md` regenerated.
- **The full run** (the last phase): only the 7 goldens and the client's recorded replay (`replay::golden_games_play_back_in_the_client`) fail.
- **5 goldens re-recorded** (`colonists_psion`, `cults_bastion`, `syndicate_lasers`, `syndicate_vehicles`, `syndicate_air`), each diverging at or after its first approach (first approach and divergence: 1 and 32, 920 and 928, 1048 and 1056, 1326 and 1344, 1090 and 1152).
- **2 goldens not re-recorded: their scripts' asserts fail** (the throwaway prints that found each first approach are removed):
  - **`golden_hand_of_heaven`** (`crates/sim/tests/golden/hand_of_heaven.rs` about 194): first approach in tick 620; at tick 852 it panics "player 2 sees nothing of it": the Hand of Heaven is in player 2's sight before `LANDINGS[0]`.
  - **`golden_colonists_carrier`** (`crates/sim/tests/golden/colonists.rs` about 1482): first approach in tick 76; the re-entry boarding now runs (tick, id) (2251, 6), (2265, 16), (2277, 7), (2332, 15) against the asserted (2258, 16), (2393, 6), (2396, 15), (2399, 7); the charge-order assert after it builds on that order.

## Goals, in this order (amend the commit after each)
1. **The Hand of Heaven's script, traced**: from its first approach (tick 620) to tick 852, what the Hand of Heaven does (its way to a firing position: a turn in place, a creep, a drive; each tile and heading it makes for) and why player 2 sees it (its own move into player 2's sight, or player 2's units coming nearer), and when it first fires and its first missile lands against the script's `LANDINGS`. Sort it: **the planner's way is the fastest the rules allow** (it fires no later than `LANDINGS` has it, or sooner, from a spot player 2 happens to see): the script's assert moves to what the run does, its reason, measured, in the script's doc; or **a fault** (it fires later than it could, or breaks a rule on its way): traced and fixed, with a test failing without the fix, in `orders/approach.rs` or where the fault is.
2. **The Carrier's script, traced**: read what the boarding assert stands for (its doc, and the rule it cites); check that rule holds in the new run (each glider re-enters once, in the order the rule gives); find why the order moved (what the first approach in tick 76, or a later one, changed for the gliders). If the rule holds, the asserted order and the charge order after it move to the run's, their reason, measured, in the script's doc; if it doesn't, a fault: traced and fixed, with a test.
3. **Re-record** the two goldens (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`), then the client's recorded replay: find how it takes its recording (grep the test for its file and any `SC_BLESS`), re-record it, and see it green. If goal 1 or 2 changed code: the 5 re-recorded goldens again first (`cargo test --workspace --test sim_golden`; any that diverges now: its first diverging tick after the fix's first effect, re-recorded).
4. **The checks** below, the full run first.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep FAILED`: no failure;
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
- **The rules' code** (`orders/`, `movement/`, `combat/`, `shape.rs`) beyond a fault goals 1 and 2 find (fixed where it is, with its test); any other failure the rules don't explain goes in your report; **the client's code**, **the computer players**.
- **The scripts**: an assert moves only with its cause, measured, in the script's doc; nothing else in a script changes.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs (the two placeholder marks already there stay): cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the Hand of Heaven's script (what it does from tick 620, when it fires against `LANDINGS`, why player 2 sees it: the assert moved, with its reason, or a fault fixed, with its test); the Carrier's script (the rule behind the boarding order, whether it holds, why the order moved: moved or fixed); the goldens and the client's replay re-recorded; the checks (each, green or not); any gap.
