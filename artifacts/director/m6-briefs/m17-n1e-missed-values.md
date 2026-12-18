# Task M17-N1e: what the switch to 32 frames a second missed, finished: the creep and the push, three tests, a review, the docs and the checks (the fifth part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Take the switch, the tests re-timed so far and M17-N1's work in progress (four commits; the last, N1's, is yours to amend: it does not compile yet, see below), seed your build cache from N1d's worktree (it holds `target/lib_first.txt`, the library's tests before N1's conversions) and build, in the background (errors expected, the ones below):
`git cherry-pick 23c492b63 bca4da538 cace9ef9a 1de1acd84 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1550fa915a32fc27/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^error' -A7 | head -40`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame` (32 frames a second) and `> Units in the design docs` (times in seconds, rates per second; a number a doc still gives in frames is at 16). A value you convert keeps the seconds its unit's or structure's design doc gives (cite it in your report); where the design gives none, the real time it had at 16.

## What happened
The switch set `TICKS_PER_SECOND` (`crates/sim/src/units.rs:11`) to 32. Every def, tunable and named timing was to be written through the helpers beside it (`secs`, `per_sec`, `per_sec2`) so that it keeps its real time, and most were, before the switch. Some were missed: a bare count of ticks or an amount a tick meant at 16, now lasting half as long or moving half as fast. The agents re-timing the tests (one test target each) re-time tests, never the code under test, so these stay until you convert them. Four tests fail at 32 for reasons other than their own ticks, each `#[ignore = "fails at 32 frames a second: ..."]` in your base:
1. `sim::aircraft::tests::a_shadebringer_and_the_specter_share_the_vaults_slots_in_arrival_order` (`crates/sim/src/sim/aircraft/tests.rs:343`): the Shadebringer never enters the Tunnel.
2. `movement::tests::a_sharp_corner_is_taken_by_the_quicker_sequence` (`crates/sim/src/movement/tests.rs`, about 279): the turn in place from x 54 no longer happens; the curve always wins.
3. `dragonfly::separation::two_dragonflies_sent_to_one_point_end_48_su_apart` (`crates/sim/tests/dragonfly/separation.rs:19`, test target `sim_gdo_colonists`): 61.4 su apart after 60 s, not 48.
4. `factory::parking::five_raptors_and_five_twisters_park_round_the_default_rally_point` (`crates/sim/tests/factory/parking.rs:34`, `sim_gdo_colonists`): the Factory reports waiting in the tick its tenth unit, a Twister, comes out (tick 5601); Twister #15 blocked 626.

## What M17-N1 to N1d left you
- **Goals 1 and 2 done** (N1, N1b): every value the switch missed goes through `secs`; it builds, is formatted and clippy-clean; the library's pass set is `target/lib_first.txt`'s; the Demolisher's and the drone's tests in `sim_gdo_colonists` re-timed. `S/tuning/combat.rs:34`'s firing minimum of 2 ticks is the design's own: keep it.
- **The sharp corner passes** (`S/movement/tests.rs:260`, rewritten: a near-tie at 16 that the curve wins at 32).
- **The Shadebringer** (`S/sim/aircraft/tests.rs:343`, ignored), traced by N1c at 32: on its loop to the stand at (354, 484) its front corner meets the west Tunnel's corner at (512, 512) in tick 58; pressed there it creeps at one tick's acceleration, 0.25 su a tick (8 su/s; at 16, 1 su a tick, 16 su/s), pivots 0.18° a tick (half 16's rate a second), makes no progress after tick 143, and its Enter gives up about tick 350. The cause: the un-sticking creep (`Wheeled::next_speed`, `S/movement/wheeled.rs:185`; a blocked tick restarts from momentum 0 in `drive`, :215).
- **The Factory's parking** (`crates/sim/tests/factory/parking.rs:43`, ignored), traced at 32: the stall at tick 5601 comes from the ninth unit, Twister #15, Stationary and Arrived at (1240.7, 736.0), blocked 626 ticks, its last progress at tick 4975: it jammed on its way to its spot, in the doorway's way out. A FixedTurnRadius vehicle like the Shadebringer: the same creep, likely.
- **The Dragonflies** (`crates/sim/tests/dragonfly/separation.rs:19`, ignored), traced at 32: 41.5 su apart at tick 144, 57.1 at 272 while still off the circle (radii 70.7 and 65.7), 61.42 from tick 528. The cause: the push's factor a tick (`S/movement/air.rs:126`: each unit takes half of what the pair lacks, times its strength), so a Glider pair closes a third of its gap a tick, twice as much a second at 32.
- **The creep, half done by N1d** (the commit does not compile: it uses `super::creep_speed`, `Terms::pressed` and `Mover::pressed`, none written yet). Done: `S/movement/drag.rs`: `Terms` has `pressed`; `Drag` has `pressed`, set by `Drag::with` from the terms; `Drag::starting(momentum)` scales `forward` and `omni` by `creep_speed` when pressed and the momentum is zero; `drive`, `along` and `open` thrust through it; `drive` sets `mover.pressed` when the move was cut. `S/movement/wheeled.rs`: a field `start` (the gain from rest), set by the builder `Wheeled::pressed(bool)`; `next_speed` uses `start` when `along == 0`; `drive` sets `mover.pressed = pos != from + velocity || turned.cut`; the module doc's step 4 gives the speed in seconds; the Seeker numbers test has `start: 0.25`.
- **The design of it**: a blocked move sets the flag; at the start of the unit's next tick it is taken out of the mover (`mem::take`) and passed to the models through `Terms`, so it lasts exactly one tick. N1d's steps left, in order:
  1. `S/movement.rs`: `pub(super) fn creep_speed(accel: f32) -> f32 { accel * TICKS_PER_SECOND as f32 / 16.0 }`, its doc citing `systems/units.md > UnitCollision > Collision Response (Un-sticking)` and `core/scale.md > Units in the design docs`; in the per-unit loop (about :398) `terms` built as `drag::Terms { pressed: std::mem::take(&mut mover.pressed), ..terms_at(..) }`.
  2. `S/mover.rs`: `pub pressed: bool` with `#[serde(default, skip_serializing_if = "is_false")]`, as `presses_on` (:293); `pressed: false` in `Mover::new` (about :445); in `S/mover/hash.rs` the field in the destructuring, hashed (`h.tag(22)`) only while set.
  3. `S/movement/model.rs:29`: in `Model::of`, `.pressed(terms.pressed)` on `Wheeled::of` and `Tracked::of`.
  4. `S/movement/tracked.rs` as wheeled: a `start` field set in `of`, a `pressed()` builder, `next_speed` (:208); `mover.pressed` set in `drive` (:358) and in the cut spin (:309); the creep sizes `self.accel.min(self.top)` at :174 and :293 through `creep_speed`.
  5. `S/movement/doorway.rs`: `mover.pressed` set where a blocked walk zeroes the momentum (:135, and :281 unless it lands); `leave` (:58) uses `Terms::default()`, so it needs the flag passed in.
  6. Then goal 1's two tests, and the air push (`S/movement/air.rs:126`).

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
- Purely technical counts stay: `CHECKPOINT_INTERVAL` (`S/replay.rs:20`; the goldens are re-recorded later), `JUDGE_PATHS_PER_TICK` (`S/orders/reach.rs:39`, a budget a tick), caps far above any real need (`FLIGHT_CAP_TICKS`), a test's run length. `AUTOSAVE_TICKS` and `KEEP_INTERVAL` keep their seconds. `STOPPING_TICKS` keeps its seconds unless it is only a cap no stop reaches (say which).
- A converted value's doc comment gives seconds, not frames at 16 (`S/tether.rs:22`).

## Goals, in this order (amend your commit after each)
1. **The creep and the push** (the Director's decisions above), each with a test of its own in the library (a blocked wheeled unit creeps at the same speed a second at 16 and 32: write it through `TICKS_PER_SECOND`; a Glider pair closes the same share of its gap in 1/16 s).
2. **The three tests**: the Shadebringer, the Factory's parking, the Dragonflies, each run on the fixes: passing, its `#[ignore]` removed and its values re-timed under the rules below; still failing, its cause found and fixed if it is still a value at 16, or left ignored with your evidence in the report if the design must rule.
3. **Keep goal 2 of before**: `cargo test --workspace --test sim_gdo_colonists` green and the library's pass set at least `target/lib_first.txt`'s (the fixes may move tests a re-timing agent fitted to the creep or the push at 32: re-time them to the fixed rule; a test that passed in `lib_first.txt` and fails now is yours).
4. **The straight-behind walker**, for the report: run a walker whose goal is straight behind it (`walks_curve`, `S/movement/stride.rs:119`) and say what it does, and whether the example in `systems/units.md > StrideMovement > Rules` holds.
5. **Review** (values a re-timing agent took from a run): `crates/sim/tests/factory/raptor.rs:145` (the hit ticks [91, 154, 219, 283, 347, 411]) and `:202` (the first launch at 0.75 su a tick): derive each from the rule and fix any the rule doesn't give; that test's name (`..._every_32_frames`: the hits are 64 apart now).
6. **Docs**: `docs/architecture/` where a converted value, the creep or the push appears.
7. **The checks** (below), then drop `WIP ` from the subject.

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
At most 14 lines: the creep's and the push's fixes and their tests; the three tests, each cause and fix (or why left); the tests the fixes moved (counts by target); the straight-behind walker; the review; the docs; the checks, each green or not; any gap.
