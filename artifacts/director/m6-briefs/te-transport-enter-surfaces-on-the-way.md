# Task TE: a burrowed Transport's Enter where it can't surface (design change 0511)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

Design change 0511 (`artifacts/designer/changes/0511-burrowed-enter-surfaces-on-the-way.md`, answering Q0217) replaces a placeholder of ST2b's: what a burrowed Subterranean Transport does with an Enter onto an own Tunnel where it can't surface.

## Why
- **The design:** `factions/syndicate/units/subterranean_transport.md > Entering the Tunnel Network loaded`, its bullet "Where it can't surface", with the sections "Surface (ability)", "Underground movement" and "Burrowing and surfacing work like vehicle deploy".
- **As built (ST2b):**
  - `crates/sim/src/underground.rs`, its module docs: an Enter onto a Tunnel, given to a unit that is underground when the order runs, puts a Surface of its own ahead of it, one order with it (`Sim::surface_ahead`).
  - Where that Surface is refused, the Enter is dropped with it, with the usual feedback, and the unit stays underground. This is the placeholder 0511 replaces ("Placeholder (not in the design: what an Enter does whose Surface is refused)").
  - **Underground paths** cross all drillable terrain, under buildings. Find how a burrowed unit's Move plans its route.
  - **The tests:** the underground's and the Transport's test modules (`grep -rln -i 'surface_ahead\|burrow' crates/sim/src crates/sim/tests | head`).

## Goal
1. **The rule:** an Enter onto an own Tunnel, given to a burrowed Transport that can't surface where it is (under a building, or below ground tracked vehicles can't cross):
   - it drives underground along its route toward the Tunnel's Side A;
   - it surfaces at the first spot on the way where the Surface rules allow;
   - then it drives in through Side A, as now.
   - **No spot on the route allows it:** the Enter is dropped with the unavailable-command feedback, and the unit stays underground where it is.
   - **Where it can surface,** it surfaces where it is, as now.
2. **What "on the way" means in code is yours:**
   - choose the route's sampling (for example, its tiles in order) and when the check runs (when the order runs, or as it drives);
   - say what it does if the spot it chose stops being valid before it gets there, for example a unit moving onto it. Re-check further along the route or drop, whichever is simpler, and say which.
   - **Performance:** one check per order, not per tick per unit.
3. **The hash:** if you add state, take the next tag above the highest in its namespace (`artifacts/director/hash-tags.md`, the rule since 2026-11-29), and name it in your report.
4. **Tests,** by 0511's Verification:
   - a Transport burrowed under an enemy building is ordered to Enter an own Tunnel: it moves off underground toward the Tunnel, surfaces at the first open ground, and drives in;
   - no spot on its route allows it to surface: the Enter is dropped with the feedback, and the Transport stays where it is;
   - the existing Enter-while-burrowed tests still pass.
- **Code marks:** remove the placeholder above, and any `Placeholder (Q0217)` mark (`grep -rn Q0217 crates`). Bring `underground.rs`'s module docs up to date.

## Checks
- `cargo test -p sc_sim --lib`;
- the test programs with the underground and Transport tests (`grep -lE 'underground|transport|burrow' crates/sim/tests/sim_*.rs`), and `cargo test -p sc_sim --test sim_game`;
- `cargo test --workspace --test sim_golden`: if a golden with a burrowed Transport moves, say why; re-bless only if the change explains it;
- `cargo test -p sc_ai`: if a row moves, say which and why;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `TE: a burrowed Transport's Enter surfaces at the first spot on the way (0511)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **SU**, an unarmed Specter's orders: `sim/gate/orders.rs`, `sim/aircraft.rs`, the Tunnel's Eject, and maybe the client's Attack condition. Keep out of them; if your change needs one of them, say so in your report.
- **The Director's checks** on a QA pass: `qa/walkthrough/m6/` and an ignored Specter test.

## Don't
- **As built:** the Surface rules themselves, the 48 frames, and the drive in through Side A.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the rule as built: the route, its sampling, and when the check runs;
- what happens if the chosen spot stops being valid;
- the tests;
- the hash tag, and the goldens and `sc_ai` rows that moved, and why;
- anything left.
