# Task M15-CS1: the contact step straight across the heading, never along a face and back

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle worktree (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1b95750476e8f2a0/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > UnitCollision > Ground Collision`, its bullet on moving units steering round blockers: the contact step of infantry, hover vehicles, DrillUnits and TrackedVehicles is at 90 degrees to the unit's heading, straight sideways, its length the unit's own width (its Silhouette's size across its heading); which side: at a standing blocker the side of it the unit is already on, right first only dead centre; two moving units head-on both step right; a moving blocker passed the way the unit leans; sliding along the blocker's face unchanged; WheeledVehicles turn and graze (unchanged). A stride walker's contact step goes by its stride's steps (`systems/units.md > StrideMovement > Rules`, as built).

## What is wrong (found by the Director)
`crates/sim/src/movement/collide/contact.rs` `sidestep`, its `ContactStep::Sideways` branch (about 235): a turning Silhouette steps along the face it met (`along = turned_90(at_face, side)`), by its extent along that face; a box along the face's axis. Where the face lies across the heading, that is the design's step. Where the face lies nearly along the heading (a unit beside it, the way ahead shut), the step runs along the heading, forward or back, and as long as the unit: back is away from its goal. The corridor test shows it: the last of four Peacekeepers steps east, from x 559 to 582, out of its reach for acquiring the building, and drops its chase (`crates/sim/tests/reach_inset/attack_behind_friends/no_room.rs`, `four_peacekeepers_attack_down_a_corridor_and_the_ones_behind_give_up`, about 186 to 262: its doc and its comment describe today's code, not a rule).

## The map
- `contact.rs`: the module docs (1 to 56: the rules as built); `around` (about 125: the side's choice; `at_face` 145, `towards` 146, the near side 150); `keeps_its_side` (196); `sidestep` (209) and its Sideways branch (235 to 267); `part_of` (72); `clear_to` (273); `step_aside` (287: the rest of a step in the ticks after, `Mover::step_aside`, `StepAside { along_y, to, end }`).
- `crates/sim/src/movement/collide.rs` `turned_90` (98).
- Tests that take contact steps: `grep -rln 'step_aside\|contact step' crates/sim/tests crates/sim/src/movement` (`movement_collision/crowds.rs`, `stride.rs`, `group_destinations.rs`, `attack_move_own_movement.rs`, `follow/tests.rs`, and more).

## Goal, in this order (amend your commit after each; stop at the end of goal 4)
1. **The step**: a `ContactStep::Sideways` unit's contact step runs straight across its heading (its facing turned 90 degrees), its length its Silhouette's size across the heading (a turning one's width; a box's extent across the heading), the rest of it (`StepAside`) along that same line. The side: in the heading's terms, by the same rules (at a standing blocker away from the blocker's middle, the side of it the unit is on; right first dead centre; a moving blocker as today), so that where the face lies across the heading the side and the step are today's (the head-on cases keep their numbers). The module docs and `sidestep`'s doc give the rule as built now, citing the design.
2. **Its tests**: a unit whose way ahead is shut, a standing unit beside it whose face lies nearly along its heading: its contact step goes straight across its heading, its width long, never back; the head-on case as before; for a box and for a turning Silhouette.
3. **The corridor**: run the corridor test. The last Peacekeeper no longer steps east; find what it does instead, and whether it fires once there is room (the first unit removed in tick 301, the two ahead walking up). If it fires, the test asserts that as it does for the two ahead, its doc and its comment saying what happens and why; if it doesn't, report what it does and why, and leave that test's assertions as they fail, for the Director.
4. **The rest**: the full run (below). Each test the change moves: its expectation moved with its cause (a contact step at a face not across the heading) shown, its doc saying it; a failure the change doesn't explain is a fault: report it, don't bend it. The goldens: for each that moves, a check you drop before committing, printing the tick of each Sideways contact step whose direction differs from today's by more than a degree; the golden's first such tick falls at or before the tick its harness names, and after the checkpoint before it; then re-record it (`SC_BLESS=1`). A golden that moves without such a step before it: report it, never re-record it. A game's end that moves: set its `VERSUS_END` as its doc says. The client's replays (`cargo test --workspace --test game replay`) as the goldens.

## Checks, once each at the end
- the full run: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`;
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --test game playtest_docs`.

## Running beside you
**M15-TL2** (the back-off from an Attack's target inside MinRange and the turret's lock during it: `orders/engage.rs`, `orders/turret.rs`, their tests and the goldens they move). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the contact step, its tests and the goldens it moves.

## Commit
One commit, `M15-CS1: the contact step straight across the heading`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The graze** (`ContactStep::Graze`), **the Diagonal step**, **the lean and the side commit's timing**, **the yielding** (`movement/yielding.rs`), **the push-apart**, **the stride's steps**, **round infantry**, **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the step as built (direction, length, side); its tests (each, green or not); the corridor (what the last Peacekeeper does now); the tests the change moved (each, why); the goldens that moved (each, its first differing tick and the step before it); the checks (each, green or not); any gap.
