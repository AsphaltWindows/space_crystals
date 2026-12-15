# Task M15-EN4: an idle unit making way steps out of the way: the spot's last two rules, the Bunker test green, the lib tests, the doc (the fourth of five phases of M15-EN)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at its code) and build, in the background:
`git cherry-pick 901b0e228 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a104559694b37de3f/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- Entering: `systems/controls/commands.md > Enter`; `systems/mechanics/garrisoning.md` (Door, Entering); boarding: `systems/mechanics/carrying.md > Loading`.
- The stuck rule: `systems/controls/command_behaviors.md > MovingToLocation > Failure` (24 frames without getting closer, three re-route attempts after waits, then the walk fails).
- Infantry's movement: `systems/units.md > StrideMovement` (Rules: the turn by the fastest sequence, curve or turn in place); `systems/units.md > UnitCollision` (Collision Response, Ground Collision: making way, the push-apart).
- `systems/controls/behaviors.md > Core principle: predictable, not optimal`.
- The make-way sidestep: `systems/units.md > UnitCollision > Ground Collision`, Friendly yielding (one short sidestep out of the way; its distance and the yielder's side left open), Which side; Collision Response (a blocked move keeps the part along what blocks it); `systems/controls/command_behaviors.md > MovingToLocation > Occupied target location`.

## What is done (commit `901b0e228`, WIP; it builds clean)
- **The test** `four_peacekeepers_side_by_side_ordered_in_together_all_go_in` (`crates/sim/tests/bunker/garrison.rs` about 123 to 158, program `sim_gdo_colonists`): the golden's idle Field Engineer (id 4) on the Bunker door's stand spot, four Peacekeepers (5 to 8, #5 shielded) ordered in at tick 2; it asserts none fails and none is left outside.
- **The spot's candidates** (`crates/sim/src/movement/yielding.rs`): `Request.steps: [Step; 4]` (about 48), filled at every site: `ask` (about 189: its side's step as before, its side straight across, then the same two on the other side, `lane + side * offset`), `ask_ahead` (about 224), `make_way` (about 260; `off_box` also gives the far edge's distance; `clear_spot` as before), the pass-on (about 375, `[on; 4]`). `apply` (about 409) takes `layers, nav` (called at `movement.rs` about 558; the grid from `unit_of` and `paths::unit_grid`, the layer from `layer_of`). `spot` (about 447) takes the first clear step, skipping repeats; none clear: it bisects along `steps[0]` (`step_halvings`, `nav::los` and the fit); under 0.01 su, no step. A spot is clear when on free tiles and clear of every unit but those that would yield to it (`yields_to`). `collide.rs` (about 87) `on_free_tiles`: the tile test out of `World::fits`, which calls it.
- **The test is still red**, traced: #8's request at tick 65 moves the Engineer north to (752, 680.3), well out of the way. At tick 85 #6, at (728, 677) heading for the stand spot (752, 704), asks again: both of its side's steps point into the Bunker's wall, so the order takes **the other side's 45° step**, (-0.049, 0.999) × 24, **which puts the Engineer back on the stand spot**; #7 goes round it to the south, and its walk ends by the occupied-target rule at (737.6, 750.5), `EnterFailed` at 106. #8 is in at 84, #6 at 121, #5 at 157.

## Goal, in this order (amend the commit after each; stop at the end of goal 3)
1. **The spot's last two rules**, the Director's (the design leaves the yielder's side and distance open):
   - **Its side's step slid along what blocks it**, a candidate after its side's two and before the other side's: the step with the part into the wall or terrain dropped, the part along it kept, as a blocked move keeps it (Collision Response). The order: its side's step, its side straight across, its side's step slid along, the other side's step, the other side straight across, then the farthest clear point along the first direction.
   - **Never onto the mover's goal**: a spot where the unit would overlap the mover's shape standing at the mover's goal isn't out of the way: skip it (the mover's goal reaches the request where it is made).
   - Then the Bunker test green: each one's tick measured, its bounds from the walk, checked by hand, its doc saying so. If one still fails, trace it (a print per tick, taken out after) and report the cause; don't add a rule of your own.
2. **Lib tests of the spot** (`crates/sim/src/movement/yielding/tests.rs`, with `ScenarioBuilder::start()`): an idle infantry unit beside a wall, asked to make way into it, steps to a clear spot and walks all of it; with both of its side's steps into the wall, the slid step; a spot on the mover's goal is skipped; walls on both sides (a Guard, 36 su, in a one-tile `~` corridor: a Peacekeeper's capped 24 su step still fits in 64 su), as far as it can along its first direction; an idle unit behind it still takes the hand-on.
3. **The doc**: `docs/architecture/movement-and-collision.md` (its make-way part): the candidates in their order, what makes a spot clear, the mover's goal.

## Checks, once each at the end
- `cargo test --workspace --test sim_gdo_colonists bunker` and `cargo test --workspace --test sim_movement movement_yield`: green;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M18-R1d** (Range from the attacker's centre: `crates/sim/src/combat/`, most of `crates/sim/src/orders/`, `shape.rs`, their tests). Keep out of those but for `orders/enter.rs`. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the movement code, entering, their tests, the doc above and the two goldens.

## Commit
The cherry-picked commit is yours: amend it; its subject `WIP M15-EN: an idle unit making way steps out of the way; infantry ordered in together all go in` (`WIP ` stays: the next phase does the goldens and the full checks). Its message ends with:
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
At most 10 lines: the two rules (where); the Bunker test's ticks; the lib tests (each, green or not); the doc; the checks (each, green or not); any gap.
