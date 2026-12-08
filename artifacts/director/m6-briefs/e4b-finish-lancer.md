# Task E4-2: finish the Lancer (design changes 0531, 0550): the build, its tests, its hull's aim while sliding, the golden, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Keep tool output short (head, grep, cut, `-q`), and read files by the lines you need.

## Your starting point
Your worktree starts at origin/master (3f004e67). Bring in the work: `git merge --ff-only worktree-agent-a9de598de681527ae` (one WIP commit, `b1f35181`): E4, the Lancer, the Heavy Portal's first unit. **It has not been compiled since its last edits.** Its brief, for what it was to build and test: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/e4-lancer.md` (read its Design, As built, Goal and Tests). The design: `factions/colonists/units/lancer.md` (36 lines); 0531's and 0550's Verification (`artifacts/designer/changes/0531-lancer-hover-vehicle.md`, `0550-lancer-stops-at-range.md`).

## What the WIP commit has (its author's report)
- The def `crates/sim/src/defs/colonists/units/lancer.rs` (`LANCER`, `RECIPE`, a unit test), last in `kind_registry!`; the Heavy Portal's `recipes` hold `lancer::RECIPE`.
- The client kind `crates/game/src/kinds/colonists/lancer.rs` (LC, `ShotStyle::HeldBeam`, the BasicCombatUnit template); `Planned::Lancer` removed (`planned.rs`), the Heavy Portal's Q a Train.
- Tests written, never run: `crates/sim/tests/lancer.rs` (in `sim_gdo_colonists.rs`); the Heavy Portal's panel test in `crates/game/tests/commands/portals.rs`; a held-beam test in `crates/game/src/combat_effects/beams.rs`; a panel assertion in `command_ui/interface/tests/colonists.rs`.
- Docs: `docs/playtest/m3.md`, `docs/architecture/sim-scenarios-and-tests-factions.md`.

## Goal
1. **The build:** `cargo build --workspace --all-targets`; fix what doesn't compile (`crates/ai` included).
2. **The Lancer's panel has no D** (Attack Ground): the design's ObjectInterfaceState. The author wasn't sure whether the kind's template shows D (its kind sets no `without_attacks`; `offers` may hide D by `targets_ground`); check it in a test.
3. **The hull's aim while sliding.** The design (`lancer.md > TurretAttributes`): the hull must roughly face its target, and with its fast-turning hull and its momentum it keeps sliding the way it was going while it turns to aim. As built, `crates/sim/src/movement.rs` (about line 368) turns a hull toward `Mover::turn_to` only at rest (`mover.goal == MoveGoal::None && !coasting`), so a sliding Lancer waits for its momentum to die. Make a unit whose momentum doesn't follow its facing (a HoverVehicle; check which bases share the path) turn its hull toward `turn_to` while it coasts, at its TurnRate, its silhouette kept free as `turn_in_place` does; no other base's behaviour changes, and no golden moves. Test it (`a_sliding_lancer_turns_while_it_slides_and_fires` in `tests/lancer.rs` is meant to).
4. **Where an attacking Lancer comes to rest** (0550: from 8 grid units it stops at 4, edge to edge, for MinDamage 3 a hit). A hover vehicle that stops once its target is in range slides on: measure where it comes to rest and what it hits for. If it rests inside its Range, don't change the engage logic: write the test to the design, mark it `#[ignore = "..."]` with a one-line reason, and report the gap and the damage (the Director takes it to the Designer). Fix `moved_next_to_its_target_it_fires_from_there_for_9` (its author calls it sloppy) to 0550's second item.
5. **The rest of the tests** pass: `cargo test --workspace --test sim_gdo_colonists -- lancer:: heavy_portal::`, `cargo test -p space_crystals --lib`, `cargo test -p space_crystals --test game`.
6. **The golden** `colonists_lancer`, with the other Colonists goldens (`crates/sim/tests/golden/colonists.rs`: model it on `observer()` and `heavy_portal()`; its test in `golden/main.rs`; the golden count in `golden/main.rs`'s docs, `docs/architecture/replays-and-golden-hashes.md` and `crates/game/tests/replay.rs`, 52 to 53): a Heavy Portal trains a Lancer, which duels a Cults Seeker, closing in. No other golden may move: one that does is a finding, report it, don't re-bless it.
7. **The generated files:** the panel snapshot (`SC_BLESS=1 cargo test -q -p space_crystals --lib -- every_kinds_panel_matches_the_snapshot`; only the Heavy Portal's Q and the Lancer's panel may change) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`).
8. **The docs:** where the hull's aim is documented (`crates/sim/src/combat/turret.rs`'s module docs, `docs/architecture/`), if item 3 changed it.
9. **The commit:** amend into one commit named `E4: the Lancer (0531, 0550)`, with a body of a few lines, ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Checks
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep, the perf A/Bs, QA shots (the Director takes them).
- One cargo command at a time.

## Running beside you
- **M8b-2** finishes the client's detection: `crates/game/src/object_render*`, `fog/sight.rs`, `crates/game/tests/commands/detection.rs`, `docs/architecture/client-architecture-visuals.md`. Keep out of those.

## Don't
- **The design:** don't change its numbers. Don't build the Fusion Core's research or a closing-in behaviour.
- **Goldens:** re-bless none but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 8 lines: the build; D; the hull's aim while sliding (what you changed, which bases); where an attacking Lancer rests and what it hits for; the tests and the golden; the generated files; the checks and anything left.
