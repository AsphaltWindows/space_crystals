# Task E3-2: finish the Heavy Portal (design change 0549): two tests, the client's tests, the generated files, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Keep tool output short (head, grep, cut, `-q`).

## Your starting point
Your worktree starts at origin/master (c0f82601). Bring in the work: `git merge --ff-only worktree-agent-a64ec1debea7af76f` (one WIP commit, `5e928edf`): E3, the Heavy Portal and the Bio Portal's upgrade to it. Its brief, for what it was to build and test: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/e3-heavy-portal.md` (read its Goal and Tests). The design: `factions/colonists/structures/heavy_portal.md`, `factions/colonists/structures/README.md > Portals > Portal Upgrade Line`; 0549's Verification (`artifacts/designer/changes/0549-portal-upgrade.md`) but its last line (the Star Portal).

## What the WIP commit has (its author's report)
- The def `crates/sim/src/defs/colonists/structures/heavy_portal.rs` (last in `kind_registry!`); the Bio Portal's `upgrade` (150 SC, 480 frames) with a def test.
- The panel, generic and driven by the def: `PanelCommand::Upgrade(kind)` and `PanelCommand::CancelUpgrade` (`Gives::Upgrade`, `SlotPress::Upgrade`, `outbox.upgrade`, a refusal probe, `PanelCommand::upgrade()`); `production_grid` puts V (slot 11) when the def has an upgrade; `Conditions.upgrading` swaps X from Cancel Production to Cancel Upgrade (`Conditions::key`); `offers` handles `CancelUpgrade`.
- The client kind `crates/game/src/kinds/colonists/heavy_portal.rs` (HV) and its panel `templates/colonists/heavy_portal.rs`; `Planned` Lancer, ShieldBattery, Warden, Demolisher and StarPortal (LC, SB, WR, DM, SP) at Q, W, E, R and V.
- The progress line: `upgrade_line` in `crates/game/src/hud/info_panel.rs`.
- The sim tests `crates/sim/tests/heavy_portal.rs` (in `tests/sim_gdo_colonists.rs`), 5, passing; the golden `colonists_heavy_portal`, blessed (program `sim_golden`).

## Goal
1. **Two failing sim lib tests**, both from the Bio Portal now having a real upgrade:
   - `production::tests::the_types_that_produce_or_release_units_take_a_rally_point` (`crates/sim/src/production/tests.rs`, about line 247): the Heavy Portal belongs in its expected list;
   - `sim::stage_upgrades::tests::the_gate_refuses_with_its_reasons` (`crates/sim/src/sim/stage_upgrades/tests.rs`, about line 238): its `Reject::NoUpgrade` case needs a type with no upgrade (the Robo Portal), not the Bio Portal.
2. **The client's tests** (the `game` program, beside the portals' in `crates/game/tests/commands/portals.rs`; its helpers in `tests/commands/main.rs`; the HUD's top bar covers the top of the world view there, so keep clicks and boxes below about view y 700): the Bio Portal's V live with an empty queue and greyed with a unit queued, and V sending the upgrade for every selected portal; during an upgrade, its production greyed, X Cancel Upgrade (the crystals back), C still setting the rally point; the Heavy Portal's panel (Q, W, E, R and V greyed `Planned` entries, X, C); the InfoPanel's progress line (`upgrade_line`), as the deploy line's tests do.
3. **The existing tests** that assume the Bio Portal's grid or the number of `Planned` entries (`command_ui/interface/tests/gathering.rs`, `tests.rs` and the like): bring them up to date; and `kinds::tests::every_label_is_its_own` must pass (no label used twice).
4. **The generated files:** the panel snapshot (`SC_BLESS=1 cargo test -q -p space_crystals --lib -- every_kinds_panel_matches_the_snapshot`) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`). Read the snapshot's diff: only the Bio Portal's V and the Heavy Portal's panel may change.
5. **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part: the new tests and golden), `docs/playtest/m3.md` (the guides' lists of what is greyed), and where the M9 upgrade mechanic is documented in `docs/architecture/` (the panel's V and X now exist).
6. **The commit:** amend into one commit named `E3: the Heavy Portal (0549)`, with a body of a few lines, ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- production:: stage_upgrades`, `cargo test -p space_crystals --lib`, `cargo test -p space_crystals --test game`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (no golden but `colonists_heavy_portal` may move: one that does is a finding, report it, don't re-bless);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep, the perf A/Bs, QA shots (the Director takes them).
- One cargo command at a time.

## Running beside you
- **M5b-2** (the Transport, a cast that freezes and teleports a unit) works in `crates/sim/src/transport.rs`, `sim/transport*`, `sim/cast_on.rs`, `orders/`, `sim/holding/`, `combat/step.rs`, `movement.rs`, `ruleset/check.rs`, `testing/invariants*`. Keep out of those.

## Don't
- **The design:** don't change its numbers. Don't build the Lancer, the Star Portal or any unit the Heavy Portal will train.
- **Goldens:** re-bless none but `colonists_heavy_portal`.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines: the two tests; the client's tests; the existing tests updated; the generated files (what the snapshot's diff shows); the docs; the checks and anything left.
