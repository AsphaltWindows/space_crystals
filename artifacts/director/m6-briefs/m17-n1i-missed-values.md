# Task M17-N1i: what the switch to 32 frames a second missed, finished: a review, the docs and the checks (the ninth part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Take the switch, the tests re-timed so far and M17-N1's work in progress (four commits; the last, N1's, is yours to amend), seed your build cache from N1h's worktree (built at its code; it holds `target/lib_first.txt`, the library's tests before N1's conversions) and build, in the background:
`git cherry-pick 23c492b63 bca4da538 cace9ef9a 408770bff && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3bb31469602d5cc5/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame` (32 frames a second) and `> Units in the design docs` (times in seconds, rates per second; a number a doc still gives in frames is at 16). A value you convert keeps the seconds its unit's or structure's design doc gives (cite it in your report); where the design gives none, the real time it had at 16.

## What happened
The switch set `TICKS_PER_SECOND` (`crates/sim/src/units.rs:11`) to 32. Every def, tunable and named timing was to be written through the helpers beside it (`secs`, `per_sec`, `per_sec2`) so that it keeps its real time, and most were, before the switch. Some were missed: a bare count of ticks or an amount a tick meant at 16, now lasting half as long or moving half as fast. The agents re-timing the tests (one test target each) re-time tests, never the code under test, so these stay until you convert them. Four tests fail at 32 for reasons other than their own ticks, each `#[ignore = "fails at 32 frames a second: ..."]` in your base:
1. `sim::aircraft::tests::a_shadebringer_and_the_specter_share_the_vaults_slots_in_arrival_order` (`crates/sim/src/sim/aircraft/tests.rs:343`): the Shadebringer never enters the Tunnel.
2. `movement::tests::a_sharp_corner_is_taken_by_the_quicker_sequence` (`crates/sim/src/movement/tests.rs`, about 279): the turn in place from x 54 no longer happens; the curve always wins.
3. `dragonfly::separation::two_dragonflies_sent_to_one_point_end_48_su_apart` (`crates/sim/tests/dragonfly/separation.rs:19`, test target `sim_gdo_colonists`): 61.4 su apart after 60 s, not 48.
4. `factory::parking::five_raptors_and_five_twisters_park_round_the_default_rally_point` (`crates/sim/tests/factory/parking.rs:34`, `sim_gdo_colonists`): the Factory reports waiting in the tick its tenth unit, a Twister, comes out (tick 5601); Twister #15 blocked 626.

## What M17-N1 to N1h left you
- **Every value the switch missed goes through `secs`** (N1, N1b); the library's pass set then is `target/lib_first.txt`'s; the Demolisher's and the drone's tests in `sim_gdo_colonists` re-timed. `S/tuning/combat.rs:34`'s firing minimum of 2 ticks is the design's own: keep it.
- **The sharp corner passes** (`S/movement/tests.rs:260`, rewritten by N1b: a near-tie at 16 that the curve wins at 32).
- **The creep** (N1d, N1e): a move that meets an obstacle sets `Mover::pressed` (`S/mover.rs`, beside `momentum`; hashed as `tag(22)` only while set); the per-unit loop takes it (`mem::take`) into `drag::Terms` (`S/movement.rs` about :409); from rest, a pressed wheeled, tracked or drag unit restarts at `movement::creep_speed` (`accel × TICKS_PER_SECOND / 16`, about :146); the tracked model has `start` and `pressed()` as the wheeled; the doorway's `leave` takes a `pressed` argument. Its test: `a_blocked_unit_creeps_at_16_su_a_second_at_any_rate_of_ticks` (`S/movement/wheeled/tests.rs`).
- **The push** (N1e): in `S/movement/air.rs` each unit takes `share_a_tick(s) = 1 − (1 − s)^(16 / TICKS_PER_SECOND)` of half what the pair lacks, capped as before; the power through `math::pow` (libm). Its test: `a_glider_pair_closes_a_third_of_what_it_lacks_in_a_sixteenth_of_a_second` (`S/movement/air/tests.rs`); `two_idle_units_of_the_glider_base_part_by_a_third_of_the_push` re-timed to it.
- **The shared invariants** (`S/testing/invariants/momentum.rs`): W1's bound from rest and `spin_creep` (I5, I7) go through `creep_speed`, as the model does: the Director accepts it. W1's doc wants rewrapping (a short line mid-paragraph).
- **Not run since the fixes**: the whole of `sim_gdo_colonists`, and the library's compare against `target/lib_first.txt`: other tests may have moved.
- **The Shadebringer passes** (`S/sim/aircraft/tests.rs:343`). **The Factory's parking passes** (N1f: its `#[ignore]` removed; its margins doubled, `TWISTER_FRAMES` 640, 20 s).
- **The Dragonflies pass** (N1g: the orders re-timed, the closest check under 60 % of the radius, its `#[ignore]` removed).
- **The rule check's message** (N1g): `S/ruleset/check.rs`'s `LONGEST_TURN` gives the limit through `TICKS_PER_SECOND` (2047 s at 32). Its test (`S/ruleset/check/tests.rs:185`) is in another agent's commit and still expects 4095 s: leave it.
- **The turn's rounding** (N1h): `math::turn_toward` (`S/math.rs`) completes a turn whose remainder is over the budget by at most `TURN_ROUNDING` (1e-5 rad, absolute: the rounding comes from angles up to π), `Turn::angle` then reporting the budget; its tests in `S/math/tests.rs`. The four MinRange back-off tests (in other agents' commits) pass on it.
- **The slowed Shadebringer** (N1h): its def's reverse numbers are converted; its test's own premise held only at 16 (where the trail's patches fell): its agent's, left.
- **Goal 2 of before is met** (N1h): `sim_gdo_colonists` 435 passed, none ignored; of the library's tests that passed in `target/lib_first.txt`, one failed after the fixes, `orders::turret::tests::a_unit_whose_attack_s_target_is_inside_min_range_from_the_start_backs_off_its_turret_locked_on_it` (`S/orders/turret/tests.rs` about :562, fitted to the rounding), re-timed to the rule; `target/lib_now.txt` holds the library's results before that re-timing.

## The map (`S/` is `crates/sim/src/`; lines at the switch, they drift a little)
- **Found, in the code** (each outside its file's tests):
  - `S/defs/gdo/units/drone_operator.rs:113` and `:221`: `battery: 320` (`S/tether.rs:22`'s doc says 20 s);
  - `S/defs/colonists/units/demolisher.rs:65`: `RampDef { time: 80, .. }` (its test at :129);
  - `S/orders/approach.rs:527`: `DRIVE_TICKS = 64`, the ticks the planner drives to let the speed settle (:467, :477), half the time at 32;
  - `S/movement.rs:211`: `STOPPING_TICKS = 256`, a stop's ticks at most (:200, :207);
  - the client: `crates/game/src/replay/record.rs:36` `AUTOSAVE_TICKS = 160`, `crates/game/src/replay/seek.rs:31` `KEEP_INTERVAL = 256`.
- **Where to look for the rest**: the def fields that hold a time or an amount a tick as a bare number (`S/defs/{units,structures,spells,research}.rs`, `S/defs/units/attack.rs`: `time`, `cooldown`, `frames`, `*_ticks`, `*_frames`, `lifetime`, `interval`, `battery`, `rearm_ticks_per_ammo`, speeds, accelerations, turn rates, amounts a tick) and every value given to them in `S/defs/**` outside the tests (a number not through `secs`, `per_sec`, `per_sec2` or `TICKS_PER_SECOND`); `const`s and literals in the sim's code, the computer players' (`crates/ai/src`) and the client's (`crates/game/src`) compared with ticks (`tick % n`, an age or a wait against a number, a count of ticks as a horizon, a timeout or a cap); per-tick factors (a decay, a chance a tick). `git show 23c492b63` shows what the switch itself changed.
- **Not to change**: the tests' own weapons and defs in ticks (`S/combat/testing.rs`, `S/combat/turret/testing.rs`, tables in test modules), the shared test helpers (`S/testing.rs`, `S/testing/`: a missed value in one goes in your report), the goldens.

## What the Director decided (technical)
- A value that means real time or a real rate (every def's time, speed, acceleration and rate; a duration, horizon or timeout in the sim's logic; anything the player sees) is written through `secs`, `per_sec`, `per_sec2` with its value at 16 in seconds: n ticks at 16 is `secs(n / 16)`, a speed v a tick at 16 `per_sec(16 v)`, an acceleration a a tick² `per_sec2(256 a)`; a factor k a tick at 16 (a decay, a chance) becomes the factor with the same effect a second, written through `TICKS_PER_SECOND`. Nothing changes in seconds: a value already wrong at 16, or one the design gives otherwise, goes in your report, unchanged.
- **The un-sticking creep keeps its speed** (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`: a pressed unit restarts from 0 every frame and moves at single-frame-acceleration speed; `core/scale.md > Units in the design docs`: a doc's frames are at 16): a blocked tick restarts the unit at the speed 1/16 s of acceleration gives (one frame at 16), written through `TICKS_PER_SECOND`, for every mover with that restart (wheeled, and any other that restarts from 0 when blocked).
- **The air push keeps its rate a second**: a pair closes the fraction `1 - (1 - s)^(16 / TICKS_PER_SECOND)` of its gap a tick, s each unit's strength (the same at 16; the HoverCraft's s = 1 unchanged); its capped part (`separation_push_su` × s) as it is.
- **The turn's rounding**: `math::turn_toward` completes a turn whose remainder is over the tick's budget by no more than a float's rounding (N1g's `+ 1e-5`, or a few ulps relative to the budget: your choice, its doc saying why). It touches every unit's turning only at a rounding's size; the goldens' phase re-records them.
- Purely technical counts stay: `CHECKPOINT_INTERVAL` (`S/replay.rs:20`; the goldens are re-recorded later), `JUDGE_PATHS_PER_TICK` (`S/orders/reach.rs:39`, a budget a tick), caps far above any real need (`FLIGHT_CAP_TICKS`), a test's run length. `AUTOSAVE_TICKS` and `KEEP_INTERVAL` keep their seconds. `STOPPING_TICKS` keeps its seconds unless it is only a cap no stop reaches (say which).
- A converted value's doc comment gives seconds, not frames at 16 (`S/tether.rs:22`).

## Goals, in this order (amend your commit after each)
1. **Review** (values a re-timing agent took from a run): `crates/sim/tests/factory/raptor.rs:145` (the hit ticks [91, 154, 219, 283, 347, 411]) and `:202` (the first launch at 0.75 su a tick): derive each from the rule and fix any the rule doesn't give; that test's name (`..._every_32_frames`: the hits are 64 apart now).
2. **Docs**: `docs/architecture/` where a converted value, the creep, the push or the turn's rounding appears; and `S/patches.rs:17`'s doc (the 159 ticks after it, 319 at 32: through the value's own constant or in seconds).
3. **The checks** (below), then drop `WIP ` from the subject.

## Re-timing rules (each test you touch)
- Ticks that mean time double (written through `secs` or `TICKS_PER_SECOND` where they mean seconds); amounts a tick halve, a tick² quarter (`per_sec`, `per_sec2`); a literal meaning one tick stays 1.
- A duration doubles exactly; an arrival, a hit or a turn can land a tick either side of double. Derive each value from the rule the test checks, never copy what a run prints; never loosen a test (no tolerance wider than a tick, no assert dropped).
- An amount (HP, damage, distance, a count) that comes out halved means the run was half as long: re-time the run, never the amount.

## Checks, once each at the end
- `cargo test --workspace --test sim_gdo_colonists --no-fail-fast`: green, ignored only what goal 3 leaves to the design;
- the library again into `target/lib_last.txt` (as your first command), then `comm -23 <(grep ' ok$' target/lib_first.txt | sort) <(grep ' ok$' target/lib_last.txt | sort)`: empty (no test that passed before you fails now);
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
Sonnet agents re-time the other test targets at 32, each in its own worktree: one now has the sim library's last tests (those failing in `target/lib_first.txt`, mostly `orders` and the small modules); others follow under `crates/sim/tests/` and `crates/game/`. Edit no test outside goals 2 and 3, and none of those the library's re-timing has (a test failing in `lib_first.txt` is theirs, unless goal 2 names it). **M18-R2** (round infantry) is paused on its own branch. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M17-N1: the values the switch to 32 frames a second missed` (N1's, `WIP ` dropped once done), on top of your base's three, amended as you go (never amend those three). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Re-time a test outside goals 2 and 3**, or re-record a golden: other phases'. **The design's numbers**: each value keeps its seconds. **The computer players' behaviour**, beyond keeping its seconds.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs, and no phase names: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the review (each value, from the rule or fixed); the docs; the checks, each green or not; any gap.
