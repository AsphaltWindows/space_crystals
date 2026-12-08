# Task MQ7a-5: a Transporter moves without a goal (I5/I7) in the soak: find why and fix it

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short; read functions, not files (`grep -n` then `sed -n 'a,bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output piped through `grep -E '^error|panicked|FAILED|test result|broken' -A3 | head -40`.

## Your starting point
Your worktree starts at origin/master (M7 whole, with its soak invariants). Bring in the work: `git merge --ff-only worktree-agent-a775a55c482022581`, one commit, `MQ7a-3: M7's kinds in the soak fight; a Missile Turret against a Demolisher` (`19069603`): the soak fight (`crates/sim/tests/pairings/soak/fight.rs`) now fields M7's Colonists units with their abilities (a Transporter Transporting an own unit every 20 s; a Shield Battery's Overcharge, field and Stasis; Slingers converting).

## The failure
`cargo test -p sc_sim --release --test sim_game pairings::soak -- --ignored --nocapture` (every pairing, map and seed; minutes in release): 4 of 192 games fail, all Colonists against Colonists on `maps/playtest.json`, seeds 1 to 4, at tick 3198: `I5/I7 broken: #69 (Transporter) moved from [2094.1604, 1323.0358] to [2094.2993, 1322.975] without a goal`. A Transporter drifts 0.14 su with no goal, order or momentum. (MQ7a-3 ran the soak before M7's new soak invariants were merged; run it again on your merge: more may show.)

## Goal
1. **Reproduce** one failing game alone (find how `pairings/soak.rs` picks a pairing, map and seed; a filter or a small test of your own calling `soak(pairing, seed)`), and find what moves the Transporter in that tick: its own Transport (the cast's arrival, `crate::transport`: the design has the transported unit arrive at the Transporter's position, `factions/colonists/units/transporter.md > Transport`), a push by a unit arriving on it, the separation or yielding step treating it as movable, or else.
2. **Fix it in the sim** where the rule is broken, as the movement doc (`docs/movement.md`, the invariants of its section 8) and the design say: e.g. an arriving unit placed by the placement rules rather than overlapping the Transporter, or the push made a legal move. If the design doesn't say where the arriving unit goes when the Transporter's spot is taken, stop and report it (the Director files the question); if the invariant is wrong instead (a legal move it doesn't know), fix the invariant and say why.
3. **A regression test** of the case, beside the Transporter's tests (`crates/sim/tests/transporter.rs` or where `grep -rln Transporter crates/sim/tests` points).
4. **Run** the soak sweep again (all 192 games green), the seed sweep (`cargo test -q -p sc_sim --test sim_game -- --ignored seed_sweep`), `cargo test --workspace --test sim_golden` (a golden that moves: say which and why; re-bless only one that moves through your fix alone, and say so), `cargo test --workspace --no-fail-fast` to the end, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`.

## Commits
- **One commit of your own** on top of MQ7a-3's: `MQ7a-5: <the fix, in a few words>`, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- When the Director's context message comes, commit what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **The soak fight's scene:** change it only if the failure is the scene's own mistake (say so).
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.

## Report
At most 8 lines: what moved the Transporter (the code path); the fix (or the design gap); the regression test; the soak (192 games), the seed sweep, the goldens; the checks; anything else the soak found.
