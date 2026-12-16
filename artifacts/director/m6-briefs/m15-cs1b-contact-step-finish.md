# Task M15-CS1b: the contact step straight across the heading: its docs, tests, the corridor and the full run (finishing M15-CS1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick 41c5dde2e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3990ec5dc945dfc8/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > UnitCollision > Ground Collision`, its bullet on moving units steering round blockers: the contact step of infantry, hover vehicles, DrillUnits and TrackedVehicles is at 90 degrees to the unit's heading, straight sideways, its length the unit's own width (its Silhouette's size across its heading); which side: at a standing blocker the side of it the unit is already on, right first only dead centre; two moving units head-on both step right; a moving blocker passed the way the unit leans; sliding along the blocker's face unchanged; WheeledVehicles turn and graze (unchanged). A stride walker's contact step goes by its stride's steps (`systems/units.md > StrideMovement > Rules`, as built).
**One case is open with the Designer**: a unit that meets a face at a slant, on the side of the blocker's middle away from its lean, finds the step across its heading on its own side pushing into the face, shut from the start; as built it steps to the other side. Keep that, and mark the code that does it `Placeholder (Q0287)` (the one question number allowed in code, while it is open), its doc citing the design's location.

## What is done (commit `41c5dde2e`, WIP; it builds)
- `crates/sim/src/movement/collide/contact.rs`, `sidestep`'s Sideways branch (about 245): the step runs along `turned_90(d.normalize_or_zero(), side)`, the move `d` taken as the heading (a TrackedVehicle moves along its facing mid-turn and can reverse); its length the Silhouette's size across that line (a box: `half.x*|dir.x| + half.y*|dir.y|`; a turned one: its width heading along its facing); a box heading exactly along an axis keeps the axis step (`end: None`, the head-on numbers unchanged), every other step `end: Some(point)`.
- `around` (about 150): a Sideways unit at a standing blocker takes its side from the sign of `(pos - middle).dot(turned_90(d, Right))`; Graze and Diagonal unchanged; a moving blocker as before.
- Comments: `part_of`, `step_aside`'s fallback, `StepAside`'s docs (`mover/aside.rs`) and the hash's (`mover/hash.rs`).
- Green: `a_blocked_unit_steps_straight_sideways_by_its_own_width_and_walks_on`, `a_diagonal_base_steps_as_before`. Rewritten, not yet run: `a_step_that_meets_a_unit_ends_there_and_the_other_side_is_taken` (`contact/tests.rs`: its second step starts 10 su south of the unit's line, its heading 2° north: 37.24 su to (212.70, 272.79), the step after leaning east).

## Goal, in this order (amend the commit after each; stop at the end of goal 4)
1. **The docs**: `contact.rs`'s module docs (about 5 to 19 and 34 to 38), `around`'s doc (it still says boxes step along the face, and the near side by the face) and `sidestep`'s give the rule as built, citing the design; the slantwise case marked as above.
2. **The tests** (`contact/tests.rs`): run the rewritten one; then a unit whose way ahead is shut, a standing unit beside it whose face lies nearly along its heading: its contact step straight across its heading, its width long, never back: a box (planned: start (100, 300), goal (500, 340), a unit beside at (110, 336), one ahead at (141, 300): a step north-north-east, 39.42 su, ending at (103.92, 260.78), where it steps 36 su west on master) and a turned Silhouette (a `walk_as(Option<half>)` helper starting it facing `math::vector_angle(goal - start)`, its body `.turned(Oriented::facing(..))`); the head-on case as before (half (30, 12): its `end` (202, 324), contact at x 202); the slantwise case (its side shut, it steps the other way), each number checked by hand.
3. **The corridor** (`crates/sim/tests/movement_collision/no_room.rs`, about 186 to 262): run it. The last Peacekeeper no longer steps east; find what it does instead, and whether it fires once there is room (the first unit removed in tick 301, the two ahead walking up). If it fires, the test asserts that as it does for the two ahead, its doc and its comment saying what happens and why; if it doesn't, report what it does and why, and leave that test's assertions as they fail, for the Director.
4. **The full run**: `cargo test --workspace --no-fail-fast` to the end, its failures in `target/full_run.txt`. Each test the change moves, the goldens aside: its expectation moved with its cause (a contact step at a face not across the heading) shown, its doc saying so; a failure the change doesn't explain is a fault: report it, don't bend it. **The goldens: list which move**, each with its first differing tick and whether a Sideways contact step not across the face comes before it; **don't re-record them** (the next phase does).

## Checks, once each at the end
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (the placeholder joins the list: commit the list).

## Running beside you
**M15-TL2b** (the turret's lock through a back-off: `orders/engage.rs`, `orders/turret.rs`, their tests). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the contact step, its tests and docs.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-CS1: the contact step straight across the heading`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The graze** (`ContactStep::Graze`), **the Diagonal step**, **the lean and the side commit's timing**, **the yielding** (`movement/yielding.rs`), **the push-apart**, **the stride's steps**, **round infantry**, **re-recording a golden**, **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers but the placeholder mark above, no change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the docs; the tests (each, green or not); the corridor (what the last Peacekeeper does now); the tests the change moved (each, why); the goldens that move (each, its first differing tick, a step not across the face before it or not); the checks (each, green or not); any gap.
