# Task M8-GL2: finish M8-GL: the overshoot tests as asserts, the goldens the edge fix moves, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); grep a run's output, never read it whole; never open a golden's `.json`. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in M8-GL's work in progress (one commit, `fc18d81a`), seed your build cache from its worktree (idle, built at that commit), and build, in the background:
`git cherry-pick fc18d81a && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa509369fd04f37c0/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Where M8-GL stopped
- **The fix**: `crates/sim/src/movement/glider.rs`, `Glider::aim` ends its straight course (`Pass::On`) once the Glider is off the map (`!map.contains_point(pos)`), so an attack run no longer carries it straight past the edge on an order (`systems/units.md > UnitCollision > Air Collision`, the Map edge bullet). Its measurements with a Talon (turning radius about 302 su), the edge's targets and orbits 64 su inside:
  - an attack run straight at the edge: 622 su out before the fix, 277 after;
  - a run along the edge: 250;
  - idle circling: 32;
  - a Move to a point on the edge: 96.
- **The tests**, in `crates/sim/tests/talon.rs` (in the `sim_gdo_colonists` binary):
  - `on_attack_move_it_makes_strafing_runs_on_the_rocketmen_it_sees`: ignored with its reason; keep it so (design question Q0257, open);
  - `its_attack_on_a_rocketman_abeam_loops_round_and_hits`: passes;
  - `probe_overshoot`: a probe with a `B` trace, no asserts yet;
  - `probe_dragonfly`: a probe.

## Goal, in this order (amend after each)
1. **`probe_overshoot` into tests** with asserts, its trace removed, one test per case:
   - the straight run at the edge goes out no farther than the Talon's turning radius (302 su; it went 622 before the fix: the test fails without the fix, check by reverting the one line locally and say so);
   - idle circling and the Move to the edge stay within their measured 32 and 96 su (with a small margin).
   Name them for what they show; cite the design's location in a short comment, never quote it.
2. **`probe_dragonfly`**: drop it, or make it a short test of what it showed (a Dragonfly on Attack-move fires its missile and hits) if that takes little.
3. **The goldens** (`cargo test --workspace --test sim_golden`): for each golden that moves, decide whether the edge fix explains it: a Glider (Talon, Sparrow, Dragonfly) making a run near an edge. The Carrier's golden `colonists_carrier` likely moves (its Rocketmen stand near the bottom edge).
   - A move the fix explains: re-bless it alone (`SC_BLESS=1 cargo test --workspace --test sim_golden <its test>`). If its asserted ticks change, update the constants and say which.
   - A move it doesn't explain: stop and report it, with the golden's name and the first tick it differs if the harness shows it.

## Checks, once each at the end
`cargo test --workspace --test sim_gdo_colonists -- talon::`; `cargo test --workspace --test sim_golden`; `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-CA4a6** (the Carrier's soak arm: `crates/sim/tests/pairings/`, `crates/sim/src/testing/`). Keep out of those.

## Commit
Amend M8-GL's commit as you go, its subject at the end `M8-GL: Gliders end a run's straight course at the map's edge; the strafing and overshoot tests`, its body naming any golden re-blessed and why, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (Q0257 and Q0258 are with the Designer: don't change the leash or start turns before the edge), the client, the AI, the soak.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only M8-GL's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the tests (names, what each asserts, that the run test fails without the fix); the Dragonfly probe's fate; the goldens moved and re-blessed, each with why (and any asserted ticks changed); the checks (each, green or not).
