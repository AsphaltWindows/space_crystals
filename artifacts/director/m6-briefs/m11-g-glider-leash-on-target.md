# Task M11-G: a glider's Attack-move leash is measured on its target

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-afc12bff0e3ce1715/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
On Attack-move (and Patrol, which is built on it) a unit leaves its route to fight only within AttackMoveLeashDistance (6 GU) of its PathReference. The sim measures the leash on the attacker for every unit, gliders included. A glider can't stop: its strafing loop begins once it has flown past the target and is about as wide as the leash, so the leash cuts almost every second pass, and a target first met abeam gets no pass at all. `crates/sim/tests/talon.rs`' `on_attack_move_it_makes_strafing_runs_on_the_rocketmen_it_sees` (line 369) is ignored for this, with its reason written on it.

The design now measures the leash **on the target** for a glider: an enemy is taken, and kept, while the target is within the leash of PathReference and seen; the glider makes repeated strafing runs however far its loops swing, and disengages only when the target is destroyed, leaves vision, or moves beyond the leash, then resumes its path. Its own distance from the path never ends the fight. Patrol too. Non-glider units are unchanged, and so is an idle glider (IdleLeashDistance).

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackMovingToLocation` (read its `GliderMovement exception` and step 3), `> Patrolling`; `systems/controls/command_behaviors.md > AttackingObject` (its GliderMovement exception: the strafing run). The change entry: `/home/iv/dev/space_crystals/artifacts/designer/changes/0607-glider-attack-move-leash.md` (its Implementation impact and Verification).

## The map (line numbers on master, approximate)
- `orders/reach.rs`: `within_leash(p, reference)` (line 214) and the target's check with its slack (line 227); the take check at line 241 tests `within_leash(unit.pos, ...)` and `near_route`; another `within_leash` at line 267 (the path to a firing position).
- `orders/travel.rs`: `on_leash` at line 277; `pursue` (line 333), which drops the target at line 362 when the unit is off the leash.
- `orders/aim.rs` line 104-114: `Leash::Route(reference)`, the spot test.
- `orders/engage.rs`: a glider's `close_in` is `strafe` (line 249 and around); line 16-18 explain it.
- `orders/world.rs` line 209: whether a unit moves by GliderMovement.
- Gliders in the game: the Colonists' Talon and the GDO's Dragonfly (`talon.rs` has a Dragonfly test at the end). `hits_among_rocketmen` and `AMONG` (`talon.rs` line 337 on) set the scene of the ignored test.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The rule**, for units moving by GliderMovement only:
   - taking: an enemy within SightRange (seen) whose own position is within the leash of PathReference; no firing-position path check (a glider flies);
   - keeping: while the target is seen and within the leash, wherever the glider is;
   - disengaging: the target destroyed, out of vision, or beyond the leash: the glider resumes its route (it finishes the pass or loop it is in as its movement does; don't add a special break-off).
   Keep the change local to the leash checks, and every other unit's path through the code as it is.
2. **Tests** (in `talon.rs`, or a new module beside it if the file passes 500 lines):
   - un-ignore `on_attack_move_it_makes_strafing_runs_on_the_rocketmen_it_sees`: it passes (3 hits or more). If the scene allows it, show it keeps hitting them until they die or it does; else say why in the report;
   - a target that is within the leash keeps being attacked while the glider's loop takes it farther than 6 GU from the path (read the glider's distance from the route at some tick of the fight, and its target still the same);
   - a target moved beyond 6 GU of the path mid-fight (a debug move or a move order): the glider breaks off, resumes its route and reaches the Attack-move's point;
   - Patrol: one test that a patrolling glider strafes an enemy near its route more than once;
   - a non-glider unit's Attack-move leash is unchanged (an existing test may show it: name it, don't duplicate it).
3. **The whole suite.** Goldens with a glider on Attack-move or Patrol may move: for each one that moves, say which glider's fight changed and why; re-bless only those (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`; `crates/sim/tests/golden/main.rs` line 12). Any other golden moving is a bug in your change.
4. **Docs:** `docs/architecture/behaviours.md`, where the Attack-move leash is described (grep `leash`). Cite design locations; never quote them.

## Checks, once each at the end
- the talon tests (`cargo test -p sc_sim --test sim_gdo_colonists talon::`; `talon.rs` is a module of `sim_gdo_colonists`), and `cargo test -p sc_sim --test sim_golden`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep, `robustness::seed_sweep`, is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M11-V** (per-unit upgrade values): `crates/sim/src/defs/gdo/`, `crates/sim/tests/mechanics_research/`, `docs/architecture/combat.md`. Keep out of their files. Yours are `crates/sim/src/orders/`, `crates/sim/tests/talon.rs` (and a new test module beside it), the goldens that move, and `docs/architecture/behaviours.md`.

## Commit
One commit, `M11-G: a glider's Attack-move and Patrol leash is measured on its target`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Non-glider units' behaviour, and idle gliders.**
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the rule as built (the functions changed);
- the tests (names), each with what it shows;
- the goldens that moved, each with why;
- anything found;
- the checks (each, green or not).
