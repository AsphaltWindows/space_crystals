# Task E8b: the Transport's minimap pick, its shimmer and its golden (design changes 0536, 0556)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **An earlier agent (E8a) read the code and wrote a plan:** `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/e8a-plan.md`, its "Goal 5" (the minimap pick: yours). Follow it, and read only the lines it names: the client's files are large, so read them by line ranges, never whole. Keep tool output short (head, grep, cut, `-q`).

## Your starting point
Your worktree starts at origin/master. Bring in E8a-2 (the targeting on the map), which the Director is gating now: `git merge --ff-only worktree-agent-ad1de77add1d50511`. If the gate finds something, the Director tells you.

## The design
- **The minimap pick:** `systems/controls/hud.md > Minimap > Using it` (Picking a unit on the minimap) and `factions/colonists/units/transporter.md > Transport` (Targeting); the change entry `artifacts/designer/changes/0556-minimap-unit-pick.md` (its Verification is your acceptance).
- **The shimmer:** `factions/colonists/units/transporter.md > Transport`: a unit in its delay shimmers where it stands, seen by every player who sees it. The design gives the arrival no effect: draw none.
- **The change entry** `artifacts/designer/changes/0536-transporter.md`: its Verification's shimmer item.

## As built
- **The targeting (E8a-2, your starting point):** a targeted unit cast awaiting its target resolves a click on the map through `resolution.rs::target_resolution` (`Resolved::CastOn`) and judges it through `Sim::validate`: an invalid target click or a refusal; read E8a-2's part of the client's command-UI doc in `docs/architecture/` (`grep -rln 'CastOn' docs/architecture`). Its tests: `crates/game/tests/commands/transporter_ui.rs`.
- **E8a-2's handoff for you:** a minimap click today becomes `MapTarget::on_ground` (no object), so it resolves to `None`, an invalid target. Build a `MapTarget` whose `target` is the picked unit (for example a `CursorTarget::FriendlyObject(id)`) in `systems.rs::click_targets`' minimap branch; from there `target_resolution`, `give_targeted` (its `Clicked` result) and the gate treat it as a map click, with no new code on those paths. The pointer's validity check, `resolution::cast_on_target(sim, player, selection, interface, &MapTarget)`, serves the minimap too.
- **The delay** (the sim): `Sim::transport_of(id)` (`crates/sim/src/sim/transport.rs`) tells whether a unit is in a Transport's delay; `SimEvent::Transported` marks its arrival.
- **A look drawn over a unit** for every player who sees it: the refraction of an invisible unit (`crates/game/src/object_render/refraction.rs`) and the buff marks (`crates/game/src/combat_effects/buffs.rs`) are the models; `docs/architecture/client-architecture-visuals.md` lists the looks.
- **Goldens:** `crates/sim/tests/golden/colonists.rs` (`colonists_observer`, `colonists_lancer` are the latest; how one is made and blessed: `docs/architecture/replays-and-golden-hashes.md`).

## Goal
1. **The minimap pick** (the plan's Goal 5, Q0237's option 1 as 0556 settles it): while a targeted unit cast awaits its target, a left-click on the minimap picks the nearest valid target among the player's units whose mark the click touches (the mark's drawn size plus 1 texel); touching none, an invalid target click. One function (`pick_unit`), its slack a named constant. Every other minimap click unchanged.
2. **The shimmer:** a unit in a Transport's delay shimmers where it stands (a placeholder look: a pulsing outline or alpha, your choice; documented as a placeholder), for every player who sees it; gone at its arrival or when the transport ends.
3. **The golden** `colonists_transporter`: a Transporter trained at a Robo Portal (with a Relay Array) transports a Drone and a Lancer, one of them Shift-queued; added to the goldens' list and count (`golden/main.rs`, `crates/game/tests/replay.rs`, the replays doc) as `colonists_lancer` was.
4. **The docs:** the command-UI doc (the minimap pick), `client-architecture-visuals.md` (the shimmer).

## Tests
- **The client** (`crates/game/tests/commands/`, beside E8a-2's file; `main.rs`'s helpers; clicks on the minimap by its frame): 0556's three items: a lone own unit's mark picks it (the unit transported); in a clump, the unit nearest the click; empty minimap ground or an enemy's mark: the invalid-target feedback, the targeting staying. A minimap click without a cast awaiting is unchanged (one test).
- **The shimmer:** a unit in its delay has the shimmer; it's gone after the arrival; another player who sees the unit sees it too (as `detection.rs` checks what each player sees).
- **The golden:** blessed once, then passing.

## Checks
- **While you work:** `cargo test -p space_crystals --test game commands` and `cargo test -p space_crystals --lib`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (only your new golden may be new; none may move);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **M7a-2** (Stasis, frozen in time) in the sim: `sim/cast_on.rs`, `orders/cast_on.rs`, `stasis.rs`, `shields.rs`, `energy.rs`, `buffs`, `regeneration_field.rs`, the attack clocks, `sim/transform.rs`. Keep out of the sim: you need no sim change (the delay's `Sim::transport_of` is there).

## Commits
- **One commit:** `E8b: the Transport's minimap pick, shimmer and golden (0536, 0556)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the minimap pick works. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its rules or numbers; no arrival effect.
- **Goldens:** don't re-bless any but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines: the minimap pick (where, the slack); the shimmer (where, its look); the golden; the tests; the docs; the checks and anything left.
