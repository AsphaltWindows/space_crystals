# Task M15-EN5: an idle unit making way steps out of the way: the goal rule's last form, the lib tests, the doc (the fifth of six phases of M15-EN)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at its code) and build, in the background:
`git cherry-pick 89f75595b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a5fea9e4811e8f483/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- Entering: `systems/controls/commands.md > Enter`; `systems/mechanics/garrisoning.md` (Door, Entering); boarding: `systems/mechanics/carrying.md > Loading`.
- The stuck rule: `systems/controls/command_behaviors.md > MovingToLocation > Failure` (24 frames without getting closer, three re-route attempts after waits, then the walk fails).
- Infantry's movement: `systems/units.md > StrideMovement` (Rules: the turn by the fastest sequence, curve or turn in place); `systems/units.md > UnitCollision` (Collision Response, Ground Collision: making way, the push-apart).
- `systems/controls/behaviors.md > Core principle: predictable, not optimal`.
- The make-way sidestep: `systems/units.md > UnitCollision > Ground Collision`, Friendly yielding (one short sidestep out of the way; its distance and the yielder's side left open), Which side; Collision Response (a blocked move keeps the part along what blocks it); `systems/controls/command_behaviors.md > MovingToLocation > Occupied target location`.

## What is done (commit `89f75595b`, WIP; it builds)
- **The test** `four_peacekeepers_side_by_side_ordered_in_together_all_go_in` (`crates/sim/tests/bunker/garrison.rs` about 123 to 158, program `sim_gdo_colonists`): the golden's idle Field Engineer (id 4) on the Bunker door's stand spot, four Peacekeepers (5 to 8, #5 shielded) ordered in at tick 2; it asserts none fails and none is left outside.
- **The spot's candidates** (`crates/sim/src/movement/yielding.rs`): `Request.steps` and `Request.goal` (about 52: the mover's box at its goal, from `goal_of`, about 125, in `ask` and `ask_ahead` for a `MoveGoal::Point`; `make_way` and the pass-on carry `None`); `spot` (about 468): its side's two steps, then `slid` (about 525: the first step's axis parts, the larger first, each kept where it lands on free tiles), then the other side's two, skipping repeats, then a bisection along the first step; the `aside` closure (about 471) skips a spot that overlaps the goal box. A spot is clear on free tiles and clear of every unit but those that would yield to it. `apply` (about 409) takes `layers, nav`; `collide.rs` (about 87) `on_free_tiles`.
- **The test is red**, all four `EnterFailed`, traced: the Engineer stands at (756, 704), 4 su from the movers' goal (751.98, 704), whose box reaches 24 su each way; its steps (capped at 24 su, none along an axis) all land inside the box (the best, (752, 680.34), 0.34 su in), so **the goal rule as written pins a unit that starts on the goal**: all 40 requests give no step.

## Goal, in this order (amend the commit after each; stop at the end of goal 3)
1. **The goal rule's last form** (the Director's): a spot is skipped when it overlaps the mover's goal box **at least as deeply as the unit does where it stands** (the overlap's depth on its shallower axis: `(me.half + half - (p - goal).abs()).min_element()`, 0 when apart), so a unit on the goal steps off it, and one off it never steps onto it. The Bunker test green, each one's tick measured, its bounds from the walk, checked by hand, its doc saying so. If one still fails, trace it (a print per tick, taken out after) and report the cause; don't add a rule of your own.
2. **Lib tests of the spot** (`crates/sim/src/movement/yielding/tests.rs`; a full-sim mover asks a dead-centre idle unit, as `an_idle_peacekeeper_making_way_turns_and_strides_aside` does, `crates/sim/tests/movement_yield/yielding.rs` about 271, and the side then follows the mover's step; `spot` alone needs a grid and a layer, as `in_world` builds them in `collide/turn/tests.rs` about 51): its side's step clear: taken as before; a wall on its side (north of an east-bound mover): the slid step, walked whole; a unit on the mover's goal steps off it; one beside the goal never steps onto it; boxed in, the bisection's farthest clear point; an idle unit behind it still takes the hand-on.
3. **The doc**: `docs/architecture/movement-and-collision.md` (its make-way part): the candidates in their order, what makes a spot clear, the goal rule.

## Checks, once each at the end
- `cargo test --workspace --test sim_gdo_colonists bunker` and `cargo test --workspace --test sim_movement movement_yield`: green;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M18-R1e** (Range from the attacker's centre: `crates/sim/src/combat/`, most of `crates/sim/src/orders/`, `shape.rs`, their tests). Keep out of those but for `orders/enter.rs`. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the movement code, entering, their tests, the doc above and the two goldens.

## Commit
The cherry-picked commit is yours: amend it; its subject `WIP M15-EN: an idle unit making way steps out of the way; infantry ordered in together all go in` (`WIP ` stays: the next phase does the goldens, the full run and the checks). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The stuck rule's numbers**, **orders sent apart** in a test or a golden, **a line ordered, a spot looked for or a unit held at the door**, **vehicles' and aircraft's movement**, **Range** (the other task's), **the client**, **the computer players**, **re-recording a golden** but the Bunker's and the Bastion's.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the goal rule (where); the Bunker test's ticks; the lib tests (each, green or not); the doc; the checks (each, green or not); any gap.
