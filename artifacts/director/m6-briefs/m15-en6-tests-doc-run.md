# Task M15-EN6: an idle unit making way steps out of the way: the lib tests, the doc, the full run (the sixth of seven phases of M15-EN)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at its code) and build, in the background:
`git cherry-pick 85e0adc9e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af93db82ff9face1f/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- Entering: `systems/controls/commands.md > Enter`; `systems/mechanics/garrisoning.md` (Door, Entering); boarding: `systems/mechanics/carrying.md > Loading`.
- The stuck rule: `systems/controls/command_behaviors.md > MovingToLocation > Failure` (24 frames without getting closer, three re-route attempts after waits, then the walk fails).
- Infantry's movement: `systems/units.md > StrideMovement` (Rules: the turn by the fastest sequence, curve or turn in place); `systems/units.md > UnitCollision` (Collision Response, Ground Collision: making way, the push-apart).
- `systems/controls/behaviors.md > Core principle: predictable, not optimal`.
- The make-way sidestep: `systems/units.md > UnitCollision > Ground Collision`, Friendly yielding (one short sidestep out of the way; its distance and the yielder's side left open), Which side; Collision Response (a blocked move keeps the part along what blocks it); `systems/controls/command_behaviors.md > MovingToLocation > Occupied target location`.

## What is done (commit `85e0adc9e`, WIP; the Bunker test green)
- **The spot** (`crates/sim/src/movement/yielding.rs`): `Request.steps` and `Request.goal` (the mover's box at its goal, from `goal_of`, in `ask` and `ask_ahead`); `spot` (about 468): its side's two steps, the step slid along what blocks it (`slid`), the other side's two, then a bisection along the first step; a spot is clear on free tiles and clear of every unit but those that would yield to it; **out of the way** when its depth in the goal box is 0 or less, or less than the depth where the unit stands (`depth` and `aside` closures, about 470 to 480: `(me.half + half - (pos - goal).abs()).min_element()`).
- **The Bunker test** (`crates/sim/tests/bunker/garrison.rs` about 123 to 175, `sim_gdo_colonists`): #8 in at 84, #7 at 104, #6 at 122, #5 at 157; the Engineer steps north to (752, 680) by tick 72, then on north as each asks; each one's bound from its walk (`walk ..= 2 + walk + 2 + 24 * ahead`), its doc saying so.
- **The lib tests, planned by the last phase, expectations worked out by hand, not yet run**:
  - Direct `spot` tests (`crates/sim/src/movement/yielding/tests.rs`, 125 lines): a `Body` helper (24 × 24, owner P1, `yields` when idle), a `request` helper giving a dead-centre unit north-first 24 su steps (the diagonal, then straight across, then the south pair), a layer built as `in_world` builds one (`collide/turn/tests.rs` about 51: `Layer::default`, `reset(32, 32)`, `insert`). (a) mover at (300, 300), yielder at (324, 300), goal far: `Some(steps[0])`; (d) goal at (360, 300): `Some(steps[1])` (straight across); (e) busy units at (324, 264) and (324, 336): `Some((steps[0].0, 16.5))`.
  - Full-sim tests (a `walk_past` helper: Peacekeeper 1 at (300, y) ordered east, Peacekeeper 2 idle at (400, y); read the unit's `mover.sidestep`: `dir`, `to`, `depth`): (b) a wall, row 0 `M`, y = 80: a sidestep east of 16.97, walked to `to`; (c) the goal at (400, 300): the walker arrives and Peacekeeper 2 ends clear of the goal box; (f) idle units at (430, 262) and (430, 338): the one on Peacekeeper 2's side takes a sidestep of depth 1 the same way. The side is likely north (the mover's default `avoid_side` is Right): unchecked.

## Goal, in this order (amend the commit after each; stop at the end of goal 3)
1. **The lib tests above**, each green; an expectation that doesn't hold: check it by hand against the rules above; fix the test if the hand figure was wrong, report it if the code is.
2. **The doc**: `docs/architecture/movement-and-collision.md` (its make-way part): the candidates in their order, what makes a spot clear, what out of the way means (the goal box's depth).
3. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED` and `grep -c 'test result'`, and `grep FAILED` for the list. A failure outside the goldens: moved by the fix (checked by hand, its doc saying so) or a fault, reported. The goldens that move: by name (the next phase re-records them).

## Checks, once each at the end
- `cargo test --workspace --test sim_gdo_colonists bunker` and `cargo test --workspace --test sim_movement movement_yield`: green;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M18-R1f** or its finisher (Range from the attacker's centre: `crates/sim/src/combat/`, most of `crates/sim/src/orders/`, `shape.rs`, their tests). Keep out of those but for `orders/enter.rs`. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the movement code, entering, their tests, the doc above and the two goldens.

## Commit
The cherry-picked commit is yours: amend it; its subject `WIP M15-EN: an idle unit making way steps out of the way; infantry ordered in together all go in` (`WIP ` stays: the next phase re-records the goldens). Its message ends with:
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
At most 10 lines: the lib tests (each, green or not; any hand figure corrected); the doc; the full run (the two counts; the goldens that move by name; any other failure and what you found); the checks (each, green or not); any gap.
