# Task E9-2: finish E9, the Demolisher: the golden, the client tests, the docs, the checks (design change 0547)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then E9's brief, for what was to be built and tested: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/e9-demolisher.md` (its Design, Tests, Checks and Don't apply to you, but its "Running beside you"). Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short (head, grep, cut, `-q`). **Budget your context:** read the functions you need, not whole files.

## Your starting point
Your worktree starts at origin/master. Bring in the work: `git merge --ff-only worktree-agent-aab294c2932b44952`, one commit, `E9: the Demolisher (0547) WIP` (`c16fc6b2`), whose author ran out of context. Its notes:
- **Built and passing:** `crates/sim/src/defs/colonists/units/demolisher.rs` (`Demolisher` in `kind_registry!`; the ramp ×3 over 80 frames); the Heavy Portal's recipe (250 SC, 560 frames, `requires: [StructuralAnalyzer]`); the client kind `crates/game/src/kinds/colonists/demolisher.rs` (`DM`, tracked, `HeldBeam`, the basic combat panel without Attack Ground); the Heavy Portal panel's R live, `Planned::Demolisher` gone; `ObjectKind::Demolisher` in the robustness list; `crates/sim/tests/demolisher.rs`: 7 tests passing (`cargo test -p sc_sim --test sim_gdo_colonists -- demolisher::`).
- **Written, not run:** the golden `colonists_demolisher` (the function at the end of `crates/sim/tests/golden/colonists.rs`, its test in `golden/main.rs`, the counts bumped to 57 in `golden/main.rs`' docs, `crates/game/tests/replay.rs` and `replays-and-golden-hashes.md`). Its turret at tile (26,9), the order at tick 640, its end at tick 1450: tune it until it shows what E9's brief says (a Demolisher out-ranging a turret and destroying it).
- **The golden program** is `sim_golden`: `SC_BLESS=1 cargo test -p sc_sim --test sim_golden -- golden_colonists_demolisher`.

## An open design question (don't build either way)
**Q0244** (`artifacts/director/questions/Q0244-the-demolisher-firing-uphill.md`): from low ground, the Demolisher's range against a turret on high ground is 8 - 1 = 7, the turret's 6 + 1 = 7: an even match. Keep Range 8 (the design's number). The tests cover level ground and firing downhill; add one that pins the uphill case as built today (at 7 GU both fire; at 8 neither), named and commented as Q0244's open case, so the answer's change shows in one place.

## Goal
1. **The golden:** run it, tune its scenario, bless it alone, check its `expect`s. **No other golden may move**: one that does is a bug, stop and report it.
2. **The client tests** (`crates/game/src/command_ui/interface/tests/colonists.rs`): the Heavy Portal's R greyed without a Structural Analyzer (its requirement named) and live with one; the Demolisher's panel; `the_colonists_commands`' list if it needs the kind. Bless the panel snapshot (`SC_BLESS=1`, its test alone).
3. **The docs:** regenerate the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`); `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part); `grep -rln Demolisher docs/playtest`; and the line E7 left: `docs/architecture/movement-and-collision.md`, wherever it describes a Glider's idle circle: a type may give its own radius (`MovementAttrs::Glider::idle_circle_gu`, the Talon's 1.5 grid units), the tuning's `Air::idle_circle_gu` (1.0) otherwise.
4. **The checks**, once each, at the end:
   - `cargo test --workspace --no-fail-fast` to the end (lists that name every kind: building armours, the `data::` tests, the editor's palette);
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - `cargo test --workspace --test sim_game design_citations` (cite, don't quote) and `cargo test -p space_crystals --test game playtest_docs`.
   **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.
5. **The commit:** amend E9's one commit and drop ` WIP` from its subject; its message keeps ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
   Amend after each part that passes, so a handoff loses nothing.

## Running beside you
- **M10a's finisher** (the cast arc and the aimed Suppress: `suppress.rs`, `sim/casts.rs`, `sim/cast_on.rs`, `defs/cults/`, the orders): keep out of those.

## Don't
- **The design:** don't change its numbers (Range 8 stays: Q0244 is open).
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.
- **No QA shots:** the Director takes them.

## Report
At most 8 lines: the golden (its scenario and end tick); the Q0244 test; the client tests and the snapshot; the docs (the movement doc's line); the checks and what you fixed; anything left.
