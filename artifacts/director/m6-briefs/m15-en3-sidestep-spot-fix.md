# Task M15-EN3: an idle unit making way steps out of the way: the sidestep's spot, its tests, the two goldens (the third of four phases of M15-EN)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at its code) and build, in the background:
`git cherry-pick d79366702 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a36d26c747119eddb/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- Entering: `systems/controls/commands.md > Enter`; `systems/mechanics/garrisoning.md` (Door, Entering); boarding: `systems/mechanics/carrying.md > Loading`.
- The stuck rule: `systems/controls/command_behaviors.md > MovingToLocation > Failure` (24 frames without getting closer, three re-route attempts after waits, then the walk fails).
- Infantry's movement: `systems/units.md > StrideMovement` (Rules: the turn by the fastest sequence, curve or turn in place); `systems/units.md > UnitCollision` (Collision Response, Ground Collision: making way, the push-apart).
- `systems/controls/behaviors.md > Core principle: predictable, not optimal`.
- The make-way sidestep: `systems/units.md > UnitCollision > Ground Collision`, Friendly yielding (one short sidestep out of the way; its distance left open), Which side; `systems/controls/command_behaviors.md > MovingToLocation > Occupied target location`.

## What is done (commit `d79366702`, WIP: the test and the two scripts; no code change yet)
- **The test fails as the golden does**: `four_peacekeepers_side_by_side_ordered_in_together_all_go_in` (`crates/sim/tests/bunker/garrison.rs` about 123 to 158, program `sim_gdo_colonists`): the golden's idle Field Engineer at `DOOR - (12, 0)` (id 4, spawned first; the Peacekeepers 5 to 8), #5 shielded at tick 2, all ordered at tick 2; the loop runs until each is in or standing and asserts none failed and none is left outside. Today #8 goes in at 84, #5 at 180, **#6 and #7 end `EnterFailed`**.
- **The trace**: about tick 68 #8 asks the Engineer to step (0.579, -0.815) by 24 su, to (769.9, 684.4), **inside the Bunker** (x ≥ 768); it scrapes north only to y 685; the later requests (7.7 to 14.7 su) each have an eastward part and move it a few su at a time; #6 goes round to the north and wedges against the wall at (756, 637), #7 stops at (732, 686).
- **Here both 45° steps point into the wall**, either side: the other side alone isn't enough.
- **The map** (`crates/sim/src/movement/yielding.rs`): `Request` (about 37: give it the other side's steps); its sites: `ask` (127: the other side `across = lane + side * offset`), `ask_ahead` (187) and `make_way`/`off_box` (222, 250: the other side `-dir` at `reach + |offset|`), the pass-on in `sidestep` (about 343: no other side); **the spot is chosen in `apply`** (383): pass it `nav` and `&scratch.layers` from `movement.rs` (about 558); the yielder's grid is `paths::unit_grid(nav, unit, half * 2.0)` (with `unit_of`, as at `movement.rs` about 245), its layer `layer_of(unit.domain())`. The spot test mirrors `World::fits` (`collide.rs` about 183: `nav::box_clear` or `shape_at().clear_on`, then `layer.near`, `space::overlaps`, `space::blocks`) but **skips the units that would yield to it** (`yields_to`), so the hand-on to the next idle unit still works. `clear_spot` (a Tunnel's exit, `sim/network/ejects.rs` about 170) stays as it is. The yield tests: `crates/sim/tests/movement_yield/`; lib tests can use `crate::testing::ScenarioBuilder`.

## Goal, in this order (amend the commit after each; stop at the end of goal 5)
1. **The fix**: the sidestep's spot is the first clear one of: **its own side's step as today, then its own side's straight-across step; the same two on the other side; then the farthest clear point along the first direction** (a sidestep under 0.01 su is none). A spot is clear when the unit fits there: structures, impassable terrain, and units but those that would yield to it. The Bunker test green (each one's tick measured, its bounds from the walk, checked by hand, its doc saying so).
2. **Lib tests of the spot**: an idle infantry unit beside a wall, asked to make way into it, steps to a clear spot and walks all of it; with both of its side's steps into the wall, the straight-across one; walls on both sides, as far as it can along its first direction; an idle unit behind it still takes the hand-on.
3. **The doc**: `docs/architecture/movement-and-collision.md` (its make-way part): the candidates in their order, what makes a spot clear.
4. **The two goldens**: re-record the Bunker's and the Bastion's (`SC_BLESS=1 cargo test --workspace --test sim_golden bunker`, then `cults_bastion`); their own asserts must pass.
5. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`: it cuts a whole run's later failures), then `grep -c FAILED` and `grep -c 'test result'` on it, and `grep FAILED` for the list. A failure outside the goldens: moved by the fix (checked by hand, its doc saying so) or a fault, reported. The goldens that move: by name, not re-recorded (the next phase does).

## Checks, once each at the end
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M18-R1d** (Range from the attacker's centre: `crates/sim/src/combat/`, most of `crates/sim/src/orders/`, `shape.rs`, their tests). Keep out of those but for `orders/enter.rs`. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the movement code, entering, their tests, the doc above and the two goldens.

## Commit
The cherry-picked commit is yours: amend it; its subject `WIP M15-EN: an idle unit making way steps out of the way; infantry ordered in together all go in` (`WIP ` stays until the goldens and checks are done, the next phase). Its message ends with:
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
At most 10 lines: the fix (where, what); the Bunker test's ticks; the lib tests (each, green or not); the doc; the two goldens (their asserts); the full run (the two counts; the goldens that move by name; any other failure and what you found); fmt and clippy; any gap.
