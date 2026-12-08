# Task MQ7c: the AI games break I5: a Cults Recruit moved outside the movement step

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short; read functions, not files (`grep -n` then `sed -n 'a,bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|panicked|FAILED|test result|Violation|broken' -A3 | head -40`).

## The failure
`cargo test -p sc_ai --release --test ai games::ai_games -- --ignored --nocapture` (every map, faction pairing and AI profile; about 13 minutes in release) panics in `crates/ai/tests/games/harness.rs:195`: `tick 8148: Violation { invariant: "I5", message: "#260 (Recruit) was moved outside the movement step: [593.0765, 1134.4554] to [416, 1120]" }`. A Cults Recruit jumps 177 su to a grid-aligned point between the end of one tick and the movement step of the next (the check: `crates/sim/src/testing/invariants.rs`, `before.pos != o.prev_pos && !teleported.contains(&o.id)`). It fails the same way at M7's start (`ceec942a`), so it predates M7; the computer players build no M7 kind.

## Goal
1. **Find the game:** the harness doesn't say which game failed. Add a test-only way to run one game alone (an env var filter, as `SOAK_ONLY` does for the soak in `crates/sim/tests/pairings/soak.rs`) and have a violation's panic name its game (map, factions, profiles, seed). Keep both: they're useful.
2. **Find what moved the Recruit** in that tick, before the movement step: a unit put out of a building, a garrison or a Bastion (`factions/cults/` their docs), a Cults spell, a production exit, or else. Then decide: **the invariant is wrong** (a legal placement it doesn't know: add it to what `teleported` covers, where that set is built, and to `docs/movement.md > 8`'s I5 wording) or **the sim is** (a move the design or the movement doc doesn't allow: fix it if it's small and plainly so; else stop and report what you found, with the design section, and the Director files the question).
3. **A regression test** of the case beside its mechanic's tests, with invariants checked every tick as the test harness does.
4. **Run:** the AI games once more to the end (all green: no violation, no panic; their outcomes aren't your concern: the computer players' strength is out of scope); the soak (`cargo test -p sc_sim --release --test sim_game pairings::soak -- --ignored --nocapture`, its summary lines); the seed sweep (`cargo test -q -p sc_sim --test sim_game -- --ignored seed_sweep`); `cargo test --workspace --test sim_golden` (a golden that moves: say which and why; re-bless only one that moves through your fix alone, and say so); `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Commit
One commit, `MQ7c: <the fix, in a few words>`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The AI's play:** change none (only the harness's filter and its panic message).
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Disk:** build only what you run; no extra profiles or target dirs.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.

## Report
At most 8 lines: the failing game; what moved the Recruit (the code path, the mechanic, the design section); the fix (invariant or sim) or the design gap; the regression test; the AI games, the soak, the seed sweep, the goldens; the checks; anything left.
