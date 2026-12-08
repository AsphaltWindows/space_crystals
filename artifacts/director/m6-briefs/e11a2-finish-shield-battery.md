# Task E11a-2: finish E11a, the Shield Battery: compile, the tests, the golden, the client tests, the docs, the checks (design changes 0538, 0539)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then E11a's brief, for what was to be built and tested: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/e11a-shield-battery.md` (its Design, Goal, Tests, Checks and Don't apply to you, but its "Your starting point"). Don't read `ARCHITECTURE.md` or other briefs.

**Budget your context: your predecessor used all of it in 54 calls.** Read functions, not files (`grep -n` then `sed -n 'a,bp'`); pipe every cargo command's output through `grep -E '^error|^warning|panicked|FAILED|test result' | head -30` or `tail -30`; never print a whole test file or a whole diff. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next: a foreground command that times out keeps running, and a retry queues another behind it.

## Your starting point
Your worktree starts at origin/master. Bring in the work: `git merge --ff-only worktree-agent-a9b286b79c9272347`: two commits, `E10: the Warden (0545)` (being gated by the Director) and `E11a: the Shield Battery (0538, 0539) WIP` (`51047f7a`), whose author ran out of context. Its notes:
- **Built:** `crates/sim/src/defs/colonists/units/shield_battery.rs` (the def, the design's numbers, its unit test), in `kind_registry!`, the Heavy Portal's recipes and the robustness match; the client kind `crates/game/src/kinds/colonists/shield_battery.rs` (`SB`); `templates/parts.rs` gives R and F as `CastOn(Overcharge)` and `CastOn(Stasis)`; D a new `PanelCommand::Field { on }`, its row in `commands/table.rs`, `Conditions::field_on` and `Conditions::key` (turning the key about by the recipients' state), `templates/offers.rs`, `hud/info_panel/hint.rs`; the Heavy Portal's W live, `Planned::ShieldBattery` gone; `feedback.rs`'s two texts ("Target is in stasis", "Target is being transported"); `replay.rs`' count of 59; `replays-and-golden-hashes.md` and `sim-scenarios-and-tests-factions.md`.
- **Last built** (no errors) before these were written, so **never compiled**: the golden `shield_battery` at the end of `crates/sim/tests/golden/colonists.rs` and `golden_colonists_shield_battery` in `golden/main.rs` (its `expect`: the Peacekeeper (7) held at tick 3200); `crates/sim/tests/shield_battery.rs` (registered in `sim_gdo_colonists.rs`; the field's ×3 test, which damages Shields with an enemy Rifle, is the shakiest); the Heavy Portal test in `crates/game/tests/commands/portals.rs` (W greyed with one building, live with both).
- **Energy in tests:** no debug command sets it; integration tests wait it out (the Battery regenerates 0.75 a second: 100 energy from its 50 in about 1070 ticks, cheap to run).

## Goal
1. **Compile and pass** the sim tests: `cargo test -p sc_sim --test sim_gdo_colonists -- shield_battery` (and the def's unit test). A test that shows a real bug in a mechanic: stop and report it rather than changing the mechanic.
2. **The client tests** (not written yet): the Shield Battery's panel (R and F awaiting a unit target, a click on a unit giving the cast; D sending `Ability::Field { on: true }` when off and `false` when on; Q Move, W Reverse, E Hold Position, S Patrol, X Stop; no attack commands), beside `command_ui/interface/tests/transporter.rs` (your model); the two refusal texts (where `feedback.rs`' other texts are tested). Then `cargo test -p space_crystals --test game` and the lib tests you touched.
3. **The golden:** bless it alone (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden -- golden_colonists_shield_battery`), its scenario showing an Overcharge on an own unit under fire, the field on, and a Stasis Shield on an enemy, its `expect`s true. **No other golden may move**: one that does is a bug: stop and report it.
4. **The docs:** bless the panel snapshot (`SC_BLESS=1`, its test alone); regenerate the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`); `grep -rln 'Shield Battery' docs/playtest` (where the guide lists it planned).
5. **The checks**, once each, at the end:
   - `cargo test --workspace --no-fail-fast` to the end;
   - `cargo fmt --all` then `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - `cargo test --workspace --test sim_game design_citations` (cite, don't quote; no question numbers in comments) and `cargo test -p space_crystals --test game playtest_docs`.
   **Not run by you:** the seed sweep and the perf A/Bs.
6. **The commit:** amend E11a's commit (not E10's) and drop ` WIP` from its subject; its message keeps ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
   Amend after each part that passes, so a handoff loses nothing.

## Running beside you
- Nobody writes code beside you now. **E11b** (the stasis shell, the field's ring) comes after you, from your branch: leave the looks to it.

## Don't
- **Not yours:** the looks (E11b); the mechanics (change none; a gap goes in your report); E10's commit.
- **The design:** don't change its numbers.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.
- **No QA shots:** the Director takes them.

## Report
At most 8 lines: what failed to compile or pass and the fixes; the client tests; the golden (its scenario, end tick); the snapshot and the docs; the checks; anything left.
