# Task M15-PB5: pursuit braking: read the movement through its accessors; the Raptor's two tests (finishing M15-PB)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in pursuit braking's commit, seed your build cache from its worktree (its merge gate built it at that code) and build, in the background:
`git cherry-pick 96afa0daf && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a48955ed7a3ebb2d6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm`, step 4's Pursuit braking: a turreted unit chasing a target in Range drives on at full thrust unless braking a frame keeps the target within Range less a margin of one frame of its top speed.

## What is done (commit `96afa0daf`)
Pursuit braking in `crates/sim/src/orders/engage.rs` (`close_in`, `pursues`, `steers_at`, `keeps_braking`; the halted case's `straight_way` and `World::straight_chase` in `crates/sim/src/orders/world.rs` or `orders/world/planning.rs`), its tests in `crates/sim/src/orders/tests/pursuit.rs` (15 green), seven goldens and `colonists_carrier` re-recorded, the docs. Its merge gate failed three tests, below; everything else passed (fmt, clippy, the seed sweep, 4610 tests).

## Goal, in this order (amend the commit after each)
1. **`augmentation::raw_reads::no_code_reads_a_unit_s_stats_past_the_accessors`** (`crates/sim/tests/augmentation/raw_reads.rs`; run it: `cargo test --workspace --test sim_cults augmentation::raw_reads`) fails: `crates/sim/src/orders/engage.rs: 2 × .movement` and `crates/sim/src/orders/world.rs: 1 × .movement`, reads of a unit's movement past its accessors (`Object::movement`, `Object::max_speed`: they apply what changes a unit's movement, upgrades, slows and the like). Read each through the accessor, so a slowed or upgraded chaser judges braking by its real top speed. Allow a read (the test's list, with its reason) only where it reads no stat (say, which movement model a def has), and say why in your report. Then `pursuit.rs` whole and the goldens (`cargo test --workspace --test sim_golden`): if any moves, find why (a slowed or buffed chaser in it) and report it before re-recording it.
2. **`crates/sim/tests/factory/raptor.rs`**, two tests that pinned the stop pursuit braking replaces (`cargo test --workspace --test sim_gdo_colonists factory::raptor`): the Peacekeeper runs from tick 2, so the Raptor, its target in Range and arc and running off, drives at once instead of standing:
   - `it_hits_a_running_peacekeeper_from_range_6_every_32_frames`: the launches are still 7, 39, 71, 103; the hits come at 49, 80, 112, 144 instead of 50, 82, 114, 146 (the missiles leave from a little closer). Check why each comes when it does (the gap at each launch, the missile's flight), then move the expectations (the hits, the death, the gaps) to what the rule gives and rewrite the doc comment to say so: it drives after the Peacekeeper from the start, launching every 32 frames on the move.
   - `its_turret_holds_its_target_while_the_hull_drives_and_turns_under_it`: its first launch (tick 7) is at 2 su a tick, not standing (`first.speed`, "from where it stands"). Move that expectation and the doc comment likewise; every other assert in it must hold as it is (the turret on the Peacekeeper every tick, its offset from the hull as the hull turns): if one fails, find why and report it.
3. **The subject** stays `M15-PB: pursuit braking: a turreted vehicle follows a fleeing target without stopping`.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo test --workspace --test sim_golden` twice (a golden must pass unchanged on a second run);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if a placeholder mark moved: `UPDATE_DOCS=1` and commit the list).

## Running beside you
**MQ12d**, **MQ13d**, **MQ14d**: the playtest guides (`docs/playtest/m12.md`, `m13.md`, `m14.md`). Keep out of `docs/playtest/` but for the placeholders' list.

## Commit
The cherry-picked commit is yours: amend it. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The rule itself**, **infantry, gliders**, **the defs**, **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: each raw read and what it reads now (or why allowed); the goldens (moved or not, why); the two Raptor tests (what you found at each hit, what you changed); the checks (each, green or not); any gap.
