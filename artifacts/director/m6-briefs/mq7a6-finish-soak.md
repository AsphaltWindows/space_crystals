# Task MQ7a-6: finish MQ7a-5: one test's scene, the soak's 192 games, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then MQ7a-5's brief, for its goal and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/mq7a5-transporter-drift.md`. Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short; read functions, not files. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|panicked|FAILED|test result|broken|games failed|games in' -A3 | head -40`).

## Your starting point
Your worktree starts at origin/master. Bring in the work: `git merge --ff-only worktree-agent-a735081c04d774f15`: two commits, MQ7a-3's (the soak fight with M7's units) and `86fd9fa2`, MQ7a-5's WIP, whose author ran out of context. Its findings and fixes:
- **The drift** (Colonists vs Colonists, `maps/playtest.json`, seed 1; `SOAK_ONLY='colonists,colonists --map maps/playtest.json'` runs that pairing alone in under a second): an idle Transporter pushed by another flying one's air separation (`movement/air.rs::separate`, step 5d), the pusher shot down later in the same tick (5e). A legal push: the invariant was wrong. **Fix 1:** `testing/invariants/gliders.rs` `pushed` also counts the pushers gone after the movement step (`pushers_gone`: died this tick, at their `SimEvent::Died` position; moved away by a Transport in the economy phase, at their position the tick before); `docs/movement.md > 8`'s I5/I7 wording to match.
- **A real bug** (7 more games, Y2 at tick 3522): an Observer in a Transport's delay pushed by the air separation, though the design freezes it. **Fix 2:** `air::separate` treats a unit in a Transport's delay as one in stasis (pushes, isn't pushed); the module docs of `movement/air.rs` and `transport.rs`.
- **Tests** (`crates/sim/tests/transporter.rs`): `a_transporter_in_a_transports_delay_is_not_pushed_by_another_aircraft` passes; `a_transporter_pushed_by_one_shot_down_in_the_tick_moves_without_a_goal` **fails: its scene is wrong**, not the fix: its one Rocketman never shoots the second Transporter down in 400 ticks. Give it a killer that works (more or closer anti-air in range: a Rocketman's range is 6 tiles; or a powered turret: a turret fires only with its owner's Generator standing), keep its assertion (the first Transporter moved without a goal in the tick the second died, and no invariant broke), and remove its debugging `eprintln!` loop.

## Goal
1. Fix that test's scene; run `cargo test -p sc_sim --test sim_gdo_colonists -- transporter` (or wherever `transporter.rs` is registered).
2. **The soak**, all 192 games: `cargo test -p sc_sim --release --test sim_game pairings::soak -- --ignored --nocapture`, filtered as above (not `head` alone: read the summary lines and each failing game's first line). A game that fails: find which (a wrong invariant: fix it; a real bug: fix it if it is small and plainly against the design or the movement doc, with a regression test; else report it with its pairing, map, seed, tick and message), and run the soak again until all 192 pass or what's left is reported.
3. **The rest:** the seed sweep (`cargo test -q -p sc_sim --test sim_game -- --ignored seed_sweep`); `cargo test --workspace --test sim_golden` (Fix 2 may move a golden, `colonists_transporter` likeliest: if one moves only through Fix 2, re-bless it alone and say which and why; any other move is a bug: report it); `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.
4. **The commit:** amend MQ7a-5's commit (not MQ7a-3's); its subject `MQ7a-5: a push by a unit gone in the tick is legal; a unit in a Transport's delay isn't pushed` (or what fits), ` WIP` dropped when all is green; its message ends with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
   Amend after each part that passes.

## Don't
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.

## Report
At most 8 lines: the test's scene; the soak (192 games: how many pass; each failure found and what you did); the seed sweep; the goldens (moved? re-blessed?); the checks; anything left.
