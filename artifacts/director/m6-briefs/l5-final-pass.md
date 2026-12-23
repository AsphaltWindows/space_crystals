# Task L5: the line's final pass

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The 32 fps line is a chain of commits on master's `80ef6f056`, not yet merged: the movement rules for 32 frames a second, the light vehicles' silhouettes, the slices that settled each test program to those rules, and the fix and test passes that finished it. This pass is the last before the merge. It records every golden and recorded hash once, settles any test that the combination of the last passes moved, and runs the checks. It is **tests and goldens only**: no code under `crates/*/src` changes but its test modules (`tests.rs` files and `tests/` directories).

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line on it, seed your build cache from the line's last pass, then list what fails in the whole workspace, in the background:
`git cherry-pick 80ef6f056..f4571eb4081e800a10b955f187a997998ad373db && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aae8952e8a28e6138/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --no-fail-fast 2>&1 | grep -E '^ +Running|^test .* FAILED|^test result' > target/l5_base.txt`
(If a cherry-pick stops on a conflict, stop and report it; don't resolve it.)

## The line (`git log --oneline 80ef6f056..HEAD`; each commit's message and `docs/movement.md` say what it does)
- `M17-TR3`, `ST0` to `ST5`: a waiter's take-over of a blocker's progress; the infantry tiers, strides and turns between strides; re-planning on deviation (the tolerance, the rejoin point 2 grid units along the route, the full re-path); vehicles' turn waypoints (`movement::turns`) and braking.
- `WIP VS1b`: the light vehicles' silhouettes as polygons; paths planned by a unit's width; a turning silhouette's back-off from a contact (`World::back_off_turn`), then the rest of its tick's move; the cut turn's heading as progress for the stuck clock while terrain or a structure cuts it.
- `L1a`, `L2a`, `L1b`, `L2b`, `L3`: each test program settled to the line's rules.
- `LF-I` `d3f58d456`: I3 allows a stride's carried share; a deviation re-path keeps an AttackMove's PathReference (`Mover::strayed`); an object goal's ties go to the point nearest the unit (`nav::reachable_point_from`).
- `LF-V` `fa0a898cd`: a vehicle's way back to its rejoin point, planned by its own planner (`paths::checks::WayBack`, `nav::find_path_bounded`) and bounded at twice the straight distance plus 1 grid unit (`way_back_stretch`, `way_back_slack_gu`), else a full re-path; `from_route` also measures from the legs still ahead; a turn's end waypoint handed over once; a pressed unit keeps its way back's waypoints; a tracked unit's speed for a goal inside its turning circle (`Tracked::reaching`); the parking exclusion at the door reverted.
- Master, under the line, has objects seen by their edge (`core/vision.md > Visible > Objects seen by their edge`).

## The last passes (on the line; each commit's message says what it does)
- `L4`: tests only: the infantry's and the client's tests settled to the line (`recruit_gathering::crowds` among them; `movement_yield`'s sidestep test un-ignored).
- `L4b`: tests and docs only: the Agents' jam test re-scoped to the design's best effort (`agent_gathering/jam.rs`: the locked layouts in `LOCKS`, with no income or wait check; `ordering_one_agent_away_frees_the_locked_hatch`), and `docs/playtest/m4.md`'s hatch items.
- `LF-A`: `Tracked::spin` returns the unit that cut a spin whether backing off freed the spin or not, so that an own idle unit in the way is asked to make way; the Hand of Heaven's hull tests, the turret's two locks, the transport's boarding and surfacing tests and the Bastion's ride re-derived; the two Raptor chase tests ignored (your test 4).
- `LF-M`: a wheeled turn at a corner heads past the waypoints after it inside its turning circle (`movement::turns::begin`); a box over a tile wide heading for an object off its component makes for the tile whose centre is nearest the object's (`nav::los`, `nearest_centre`); a pressed unit that passes a waypoint its Silhouette covers begins its next leg where it stands (`movement::follow`); the vehicles' crowd, gap, creeping, stasis, approach and production tests settled; `last_resort` and the oriented soaks ignored.

LF-A and LF-M each settled their tests without the other's change, and L4 and L4b without either: a test any of them settled may move again at the line's tip, and is yours by the method below.

## Your tests
1. **The goldens**, every one, recorded once:
   - **The golden games** (`crates/sim/tests/golden/`, `docs/architecture/replays-and-golden-hashes.md`):
     1. Record them with `SC_BLESS=1 flock …/build.lock cargo test --workspace --test sim_golden --no-fail-fast`.
     2. Run the target again without `SC_BLESS`: it must be green.
     3. A golden's own scene check that fails is re-derived from its cause, never pasted from the run.
     4. Where that doc states a tick or a time that moved, it follows.
   - **Every other recorded hash** your base list shows failing is recorded again the way its own test says: the lib's `combat::projectiles::golden::golden_area_attacks_with_test_throwers`, `sim_combat`'s `starting_exploration::an_old_replay_without_the_option_replays_to_its_recorded_hash`, and the client's `replay::golden_games_play_back_in_the_client` (`crates/game/tests/replay.rs`), which plays the golden games back.
2. **Every other test your base list shows failing**, each settled by the method below, or listed if it is a fault. None is known: at each pass's last run only the goldens and the recorded hashes failed, so another failure is most likely a test the passes' changes moved when they met (above).
3. **The player's way out in each locking layout** (`factions/syndicate/units/agent.md > Gathering rules`, Hatch jams): `agent_gathering/jam.rs`' `ordering_one_agent_away_frees_the_locked_hatch` tests the six Agents' layout of `LOCKS`. Run it over all three layouts of `LOCKS`, each its own case: find each one's lock-up tick (no load delivered for 30 s with crystals left), order one Agent of the jammed group away as the test does (a move order a few grid units off, clear of the patch and the hatch), and assert the others deliver again within a bound measured for that layout, pinned with its margin, the doc comment saying it is a measure. Keep its two checks over the whole run (no two Agents' Silhouettes overlap; no gathering Agent asked aside by the friendly yield). A layout where ordering one Agent away doesn't free the rest is listed, not fixed.
4. **The two Raptor chase tests** (`crates/sim/tests/factory/raptor.rs`, ignored): pursuit braking's stop-start is accepted (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`, Pursuit braking): a Raptor from rest chasing a Peacekeeper that flees at 144 su/s brakes to a stop well inside Range, and while it speeds up again the Peacekeeper slips out of Range during the reload, which cuts the next aim, so it launches about every 2.5 s. The margin is 1/16 s of the unit's top speed, as the code has it (`> Margin`). The ignore reasons give what the pass before you saw (the first test launches every 80 ticks from tick 39; the second in ticks 37 and 117). Re-derive each test's launches and checks from a trace of its run and the rule, with the arithmetic in its doc comment; rename the first, whose name says every 1.75 seconds, to say what it checks; un-ignore both. A launch the rule doesn't explain is a fault, listed.
5. **Stay ignored** (ignored now; each reason says what fails and why, in the present tense; rewrite it only if it doesn't):
   - `gathering_soak.rs`' `the_soak_of_24_drones_keeps_every_drone_delivering`: a Drone loses every free-up to lower-id waiters, and the waiters' order changes after the merge;
   - `cults_research/last_resort.rs`' `three_seekers_explode_on_the_wall_they_touch`: a jam of moving vehicles at the Storage;
   - `oriented/soak.rs`' `seekers_among_other_units_under_random_orders_keep_the_invariants` and `seekers_among_other_units_under_random_orders_let_four_hands_of_heaven_arrive`: in seed 1 a Seeker wedges at the mouth of a one-tile strip and moving units jam;
   - `vehicles/gaps.rs`' `the_raptor_and_the_seeker_turn_into_a_one_tile_gap_round_a_right_angle`: pressed on the gap's corner, they rejoin and take new paths;
   - every test ignored on master's `80ef6f056` that the line leaves as it is (the measurements run by hand among them).

## How each test is settled
1. Run it alone, read its assertion and its doc comment, and find which of the line's rules moved its value (`--nocapture`, the test's own prints, or temporary prints you remove).
2. **Re-derive** the expected value from its terms: the arithmetic in the doc comment, updated to the line's rules. The new value follows from it. Never paste an observed number without its derivation.
3. **A bound that is the test's own measure** (a soak's rate, how long a jam waits, a band measured at 16 frames a second): first find its source.
   - If no design doc gives it, measure it again at 32 and pin it with its margin, the doc comment saying it is a measure.
   - If a design doc gives it (cite where), a miss is not re-pinned: list it.
   - A target whose design section is closed (it says the Director measures nothing more against it) gives no bound: re-pin it as a measure, citing that section.
4. **A fault is listed, not fixed** (no code under `crates/*/src` changes but its test modules): a unit that stalls, circles, walks the wrong way or never arrives, or a value no rule of the line explains. Give the test, what happens, and what your trace shows.
5. **Ignores**: an ignored test that passes is un-ignored. One that still fails keeps its `#[ignore]`, its reason saying what fails and why (present tense, no history words).

## Your goals, in this order (one commit of your own on top of the line, `L5: the line's final pass`, amended after each)
1. **The base**: your first command's list.
2. **The goldens** (1).
3. **The rest of the base list** (2), then **the way-out test** (3) and **the Raptor's chase tests** (4).
4. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: only the faults you list fail;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
Nothing else works on the line. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own on top of the line, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Never amend the line's commits. Commit as soon as the goldens are recorded, and amend after each goal. Its message lists the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond tests and goldens**: no code under `crates/*/src` but its test modules, no defs, no docs except a test's own comments and the goldens' doc.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to", "at 16"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 18 lines:
- the base count;
- the goldens recorded, each scene check that moved and its cause, the other recorded hashes, and the client's replay;
- the other tests settled (by name, one clause each: the rule that moved it, or its bound's old and new value), un-ignored;
- the way-out test (each layout's lock-up tick and bound, or the layout listed) and the Raptor's two tests;
- the faults listed (test, what happens, your trace);
- the tests left failing or ignored, and why;
- the checks;
- your commit's hash.

## Decided later by message (these stand over anything above)
- **On the goldens left red** (2026-12-23 16:55): carrier and supplies are part of goal 2, not faults (the Raptor surviving and the Agent's third run are the line's rules at work): re-derive their scene checks from those causes and record them. Sludge, transport and prayer_mobile are listed as faults, not recorded, no code changed; each traced to its cause (the tick, the unit, the rule or code path): why prayer_mobile's two Recruits go 5 tiles past their Move, where sludge's slowed Peacekeeper's 5.77 su step comes from, why transport's Enter drives it away and where it stops. The 5-Agent facing layout's test stays as it is; report whether ordering a second Agent of the group away frees the rest (one quick run).
