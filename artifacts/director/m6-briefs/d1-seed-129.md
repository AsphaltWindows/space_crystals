# Task D1: why seed 129 of the sweep leaves a Subterranean Transport on a blocked tile

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments and budget apply. **This is a debugging task** in the sim. **Your budget is 50 tool calls, a hard limit.**

## Your starting point
Your worktree starts at origin/master (7d1a3923). The failure is on the Skysling's branch, a local branch of this repository: bring it in with `git merge --ff-only worktree-agent-aebded26883b9c6f1` (it is one commit, `509249f4`, on 7d1a3923).

## The failure
`cargo test -p sc_sim --test sim_game robustness::seed_sweep -- --ignored` fails on seed 129 with invariant I2 (`crates/sim/tests/robustness.rs`, about line 289: a unit's box must be clear on the grid, unless it stands in the exit doorway of the building that released it):

`seed 129: I2 in tick 491: Object { id: ObjectId(28), kind: SubterraneanTransport, owner: Some(PlayerId(2)), pos: Vec2(1191.751, 795.3793), ... mover: Some(Mover { goal: None, status: Idle, locomotion: Stationary, ... exit: None ... }) ... tunnel: None ...`

On master the sweep passes. The fuzz picks kinds by index into `ObjectKind::ALL` (`robustness.rs`, lines 196, 615, 619), so a new kind (the Skysling) reshuffles every seed: seed 129 is a new game, which may reach a latent bug that has nothing to do with the Skysling. Find out.

## Goal
1. **What and when:** which tiles the transport's box overlaps; what blocks them (a structure: which kind, whose, placed at which tick, by which command: a Debug spawn, a build, a warp-in, an unburrow, a deployment); and how the transport came to be there (did it move onto them, or were they blocked under it?). Instrument a copy of the sweep's run of seed 129 (no need to read the whole fuzz).
2. **Why:** the rule the game broke, in its own terms (`docs/architecture/` and the code's docs; the design only where a rule of the game is at stake).
3. **Fix the root cause** in the sim, with a regression test that sets up the situation directly (a scenario, not the fuzz seed). If the overlap is one the game can't reach (for example, a debug spawn the fuzz alone issues), or the fix would change a rule of the game, **stop and report** instead of changing the invariant or the fuzz: the Director decides.

## Checks
- **While you work:** the failing seed, and the tests of the code you touch.
- **At the end, once each:** `cargo test --workspace -- --ignored seed_sweep` (all 256 seeds); `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.
- One cargo command at a time.

## Commits
- **One commit** on top of the Skysling's, named after the fix (e.g. `Fix: ...`). Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Don't
- Don't change the Skysling's files unless the root cause is in them; don't weaken an invariant; don't re-bless any golden (a golden that moves is a finding: report it).
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 8 lines: what blocks the tiles and how the transport got there (ticks, commands); the rule broken; the fix and its test, or why you stopped; whether the Skysling is involved; the checks; anything left.
