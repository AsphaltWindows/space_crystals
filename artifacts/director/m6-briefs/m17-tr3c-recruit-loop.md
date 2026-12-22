# Task M17-TR3c: a Recruit that loops at a patch forever (the stuck clock's shared progress)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Your base is master with the turn in place's commit on top (not yet on master): cherry-pick it, seed your build cache from the worktree where the cause was traced, and run the test, in the background:
`git cherry-pick 0d7d092f8 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-acc0c6867d6bce4f3/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_economy three_recruits_on_a_long_sides_middle_patch -- --ignored 2>&1 | grep -E '^error|FAILED|panicked|test result' -A3 | head -20`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > MovingToLocation > Failure` (Stuck: a unit whose best remaining distance hasn't improved for its stuck time is stuck) and `> Occupied target location`: a unit kept off its spot by another gives up the spot. `core/scale.md > SimulationFrame`: 32 frames a second; every time in the design is in seconds.

## The cause (traced by the agent before you; trust it, check it with one trace)
`crates/sim/tests/recruit_gathering/crowds.rs`, `three_recruits_on_a_long_sides_middle_patch_keep_up_with_a_short_sides_end` (ignored): Recruit 5 gets no load after tick 5785.
- Recruit 3 mines at (748.6, 556.6), 7.4 su short of its spot, inside the reach; its body covers Recruit 5's spot at (756, 564) (`crates/sim/src/orders/gather/legs.rs`, `approach_point`, which ignores units).
- Recruit 5 loops round Recruit 3's north-east corner in contact steps (`crates/sim/src/movement/collide/contact.rs`, the near side of a standing blocker), a 48-tick loop locked to Recruit 3's 1.5 s trip.
- **The fault**: each loop Recruit 5 stands behind Recruit 3 as 3 walks back in, and takes over 3's progress clock (`crates/sim/src/movement/stuck.rs`, `after_move`, the `shared_progress` branch, 3 `leads`), so its own clock peaks at 43 ticks, under `stuck_ticks` (48); its `blocked_ticks` peaks at 17 and resets as it heads back, under `jammed_ticks` (24). `target_is_occupied` never ends the leg, though by the design's rule it is stuck (its best remaining distance holds at 20.0 su from tick 5820). The `after_move` doc counts on a crowd's progress being finite; a worker's legs renew it every trip.
- **Fix options**: (a) a unit doesn't take over progress its blocker made on a leg that began after its own leg began; (b) `target_is_occupied` reads the unit's own clock, not the shared one (moves more crowd behaviour). Prefer (a); take (b) only if (a) can't hold. Either may bring Recruit 5 back to the same spot after its wait, since `approach_point` ignores units: if it does, report it (the spot's choice is the design's), and don't change `approach_point`.
- **Stale docs**: `target_is_occupied`'s doc (24 ticks, 8 ticks) and `recovery_due`'s doc (32, 48 and 80, 104) give tick counts at 16 frames a second: give their times as the code has them (in seconds where the tuning holds seconds).

## Your goals, in this order (one commit of your own on top of the cherry-picked one, `M17-TR3: a unit doesn't take over a blocker's progress from a later leg`, amended after each)
1. **The fix**, minimal, in `stuck.rs`, with a unit test of its own beside the module's tests (about 313–400): a unit behind a blocker whose leg began later keeps its own clock and is found stuck in its stuck time.
2. **The test**: run it; un-ignore it if its bounds hold (they are placeholders: what strides give). If Recruit 5 then gathers but the bounds fail, report the figures (`middle` and `end`, printed by the test) and leave it ignored with them in its ignore line.
3. **The stale docs** as above.
4. **The checks**, once each at the end: `sim_movement`, `sim_economy`, `sim_syndicate`, `sim_construction` and `sim_combat` whole (`cargo test --workspace --test <target> --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`), `cargo test --workspace --lib --no-fail-fast`; a test your fix moves: re-derive it from the rule, or report it. The golden games fail on your base (re-recorded later): never re-record one. `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Other agents work in their own worktrees: the Arena's Tunnels, and five walkers' tests (on the same base as yours). Your cargo runs wait for the build lock while theirs run.

## Commit
Your one commit on top of the cherry-picked one, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Amend only your own commit, never the cherry-picked one. When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Code under test**: in the sim's code, the fix in `crates/sim/src/movement/stuck.rs` and the two docs are yours, nothing else: not the turn in place's code (`Mover::turns_in_place`, `crates/sim/src/movement/stride.rs`), not `approach_point`. **The defs**, any number in them. **The goldens.** **Tests** but the one you un-ignore, your unit test and those your fix moves.
- **The design.** A gap goes in your report. No question numbers, change-entry numbers or phase names in code or comments, and no history words ("now", "was", "before", "no longer", "at 16"): cite design locations only, never quote. Comment lines at most 120 characters.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.
- **The design's numbers**: each value keeps its seconds; never retune one to pass a test, and never widen or re-pin a band.
- **Other tests ignored at 32**: the Recruits' figures (`recruit_gathering/trips.rs` about 23, `crowds.rs` about 39) wait for the Recruit's design values and are measured again then; the Agents' and the Drones' tests are another task.

## Report
At most 12 lines: the fix (files, functions) and its unit test; the test's figures and whether it is un-ignored; the stale docs; each target's result and every test the fix moved, with what you did; your commit's hash.
