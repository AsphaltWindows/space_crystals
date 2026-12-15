# Task M15-SM1b: infantry walk in strides: the pattern as a list, the doorway walks, the tests (finishing M15-SM1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phase read the movement code and wrote the model: you have its map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick 0c6922eaa && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aaea73ae75049a6db/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement` (StrideCycle, StridePattern, MaxSpeed, TurnRate, Rules, the Placeholder: the default stride and 1440°/s). The design's frame numbers are at 16 frames a second.

## What is done (commit `0c6922eaa`, WIP; it builds clean; 186 lib tests of `movement::stride::`, `defs::`, `augmentation::` green)
- **The model**: `MovementAttrs::Stride { max_speed, turn_rate, stride_cycle, stride_pattern: [f32; STRIDE_PARTS] }`, `DEFAULT_STRIDE_CYCLE`, `DEFAULT_STRIDE_PATTERN` (`crates/sim/src/defs/units/movement_attrs.rs`); `MovementModel::Stride` (`defs/units/bases.rs`) on the Light and Heavy infantry bases; the Mech keeps TurnRate.
- **The phase**: `Mover::stride` (a share of the cycle), saved while not 0, hashed under tag 19 (`mover/hash.rs`), back to 0 in `movement::stand` and `Mover::stop`.
- **The step**: `crates/sim/src/movement/stride.rs` (`Stride::of`, `Stride::step`, `covered`), wired into `movement/follow.rs` `follow` (about line 187: the phase moves on every tick); the turn walks the curve (`walks_curve`); near its goal a step never passes the goal along the facing, and with no step left the unit turns in place. The moving unit's contact step goes by the stride's step (`collide/contact.rs`).
- **Speed changes**: `augmentation/stats.rs` (`faster`, `slower`, `quicker_stride`): the cycle shortened or lengthened in proportion, the steps kept (Urgency, Metabolism, slows).
- **The defs**: 16 sites on Stride (15 infantry defs and the Shielded Peacekeeper), `UnitDef::NONE` (`defs/defaults.rs`); the tests that matched on `MovementAttrs::TurnRate` updated.

## Goal, in this order (amend the commit after each)
1. **Tidy**: `cargo fmt --all`; the infantry defs' comments that still give the old turning ("TurnRate 180°/frame", say `rocketman.rs:37`: `grep -rn '180°' crates/sim/src/defs/`) and any doc that still says infantry move at a constant speed: say what they do now.
2. **The pattern a list** (`systems/units.md > StrideMovement > StridePattern`: any number of equal parts; each type will get its own): a bounded list of up to 8 shares with its count, in place of `[f32; STRIDE_PARTS]`; the default's 4 parts unchanged; the def checks (`grep -rn 'fn check' crates/sim/src/ruleset/check/ | head`) refuse a pattern with no parts, a share not above 0, or shares not adding up to 1 (within 1e-4).
3. **The doorway walks in strides**: `movement/doorway.rs` `leave` (about 50) and `emerge` (about 193) step at a constant `max_speed`: a StrideMovement unit steps its stride there as in `follow` (its phase moving on every tick, the last step trimmed to end where it comes clear).
4. **Two moves left as they are**: the yielding sidestep (`movement.rs` about 377, `yielding::sidestep`) and the idle push-apart (about 369, `separate::step`) keep their constant speed and the unit's facing. The design leaves open whether a stride walker strides or turns for them: question Q0275 is open, the Director proceeding on "as today". Mark both functions' doc comments `Placeholder (Q0275)` (allowed while the question is open), saying they are the stride walker's two moves outside its stride; cite the design's locations.
5. **New tests**: `crates/sim/tests/stride.rs`, registered in `tests/sim_movement.rs`, with the helpers of `tests/unit_moves.rs`:
   - the rhythm: a Peacekeeper's steps 6.4, 6.4, 1.6, 1.6 su a tick, 32 su every 8 ticks, its first step in its first tick of moving;
   - a trimmed stop: a goal 33 su off, arrival in tick 10, ending on the goal;
   - the curve: a U-turn walked as a small loop, never turning in place while it has somewhere to go;
   - a blocked step: the blocked part dropped, the phase running on (a corridor map, an enemy Peacekeeper in it, `without_auto_targeting`);
   - stopping to attack at once, mid-stride;
   - a save and load mid-stride: the same steps after;
   - the contact step of a stride walker taken by its stride's steps;
   - a Barracks' unit walking out of its doorway in strides.
   - Urgency, beside `with_urgency_a_buffed_guard_moves_a_fifth_faster_for_the_buff` (`tests/null_chamber/buff.rs`, sim_syndicate): 0.15 of the cycle a tick, 40 su a cycle.
   - The Mech on TurnRate: a lib test in `src/movement/tests.rs` (`TestDef` is crate-private), and `UnitBase::Mech` still on TurnRate.
   - The pattern: a six-part pattern on a test def walks its six parts; the def checks refuse the three bad patterns.
6. **The tests strides move**: `cargo test --workspace --no-fail-fast` to the end, its failures written to `target/sm1b_failures.txt`. A test that pinned the constant speed (an arrival tick, a distance at a tick, a step's length; say `unit_moves::a_straight_move_takes_ceil_distance_over_speed_ticks`): move its expectation to what the stride gives, checked by hand (the steps' sum), and its doc comment to say so. A failure strides don't explain is a fault: report it, don't bend it.
7. **The goldens**: run them (`cargo test --workspace --test sim_golden`) and **list which move**, with the first differing tick of each and whether an infantry unit is moving there; **don't re-record them** (the next phase proves and re-records them).

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end, the goldens aside (first among the checks);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (the new placeholder marks join the list; commit the list).

## Running beside you
**M16-B1b** (the client's sprite drawing: `crates/game/`). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the sim (`crates/sim/`), its tests and `docs/architecture/`. Keep out of `crates/game/src/` but for the placeholders' list.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-SM1: infantry walk in strides`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Vehicles' and aircraft's movement**, **the Mech's** (TurnRate kept), **the start jitter** (after the rate's switch), **the rate**, **re-recording a golden**, **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the pattern list and its checks; the doorway walks; the two marked moves; the new tests (each, green or not); the tests strides moved (each, why); the goldens that move (each, its first differing tick, an infantry unit moving there or not); the checks (each, green or not); any gap.
