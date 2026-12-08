# Task E8a-2: the targeting of a targeted unit cast, on the map (design changes 0536, 0537)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **An earlier agent (E8a) read the code and wrote a plan:** `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/e8a-plan.md`, its "Goal 4" (yours) and "Client tests". Follow it, and read only the lines it names: the client's files are large, so read them by line ranges, never whole. Keep tool output short (head, grep, cut, `-q`).

## Your starting point
Your worktree starts at origin/master. Bring in E8a-1 (the Transporter) and a small Lancer test change, which the Director is gating now: `git merge --ff-only worktree-agent-aa3a68b8ee1362a23`. If the gate finds something, the Director tells you.

## The design
- `factions/colonists/units/transporter.md > Transport` (its Targeting and Queueing lines).
- `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast` and `> Queueing`.
- `systems/controls/interface.md > AwaitingTarget` (Shift while targeting; invalid target clicks) and its rule on a refused order's feedback.
- **The change entries** `artifacts/designer/changes/0536-transporter.md` and `0537-transport-shift-queueable.md`: their Verification's targeting items are your acceptance.
- **Not this phase:** the minimap's unit pick, the shimmer, the arrival's effect, the golden (E8b).

## As built
- **E8a-1** (being gated by the Director; your starting point): the Transporter; its F button, `PanelCommand::CastOn(OnUnitEffect)` (`commands/table.rs`: `.target().queues()`, `Gives::Nothing`, labels from `on_unit_label` and `on_unit_name`), which starts the targeting (`AwaitTarget(CastOn(Transport))`); `resolution.rs::target_resolution` resolves `CastOn(_)` to `None`, so every click is an invalid target click: resolve it there. F is greyed only for energy (`cast_on_refusal` in `interface/conditions/probes.rs`); the target's checks are the gate's. Its client test: `crates/game/src/command_ui/interface/tests/transporter.rs`.
- **The sim's gate for casts:** `crates/sim/src/sim/cast_on.rs` (`check_cast_on`, `may_cast_on`): it refuses the caster itself, an enemy, a unit in a delay, a Drone deploying, a unit in stasis, too little energy, and picks the first caster in id order that may. A queued step is judged without energy and dropped at its turn when it can't pay (`crates/sim/src/orders/cast_on.rs`).

## Goal (the plan's Goal 4)
1. **`Resolved::CastOn(OnUnitEffect, ObjectId)`** from `target_resolution` for a click on an object (the sim judges it); a click on the ground is an invalid target click. Its arms in `right_click` and `PointerDisplay::of` (as `PointerDisplay::Attack`).
2. **A click** issues `Command::Ability { units: recipients, ability: Ability::CastOn { spell, target } }`; **a Shift-click** queues `Command::Order { kind: OrderKind::CastOn { spell, target }, queue: true }`, the targeting staying while Shift is held and ending at its release (as other queued targeting does).
3. **Valid or not, through `Sim::validate`:** `InvalidCastTarget` is an invalid target click (ignored, the invalid-target feedback, the targeting staying); `NotEnoughEnergy` is a refusal (`CommandRefused` naming the reason; the targeting staying). `give_targeted` returns an enum (given, invalid, refused) instead of a bool; `outbox` gets a `try_` variant of `use_ability` returning the `Reject`.
4. **The pointer:** over a valid target, as Attack's; over anything else, inactive (`cursor.rs::update_pointer_look`, `pointer.rs::awaiting_display`).
5. **Right-click and Escape** cancel, as today: check they still do.
6. **The docs:** the client's command-UI architecture doc (`grep -rln 'AwaitingTarget' docs/architecture`): how a targeted unit cast resolves a click, a Shift-click and an invalid one.

## Tests (a new file in `crates/game/tests/commands/`, with `main.rs`'s helpers; `detection.rs::drawn_at` clicks an aircraft where it is drawn; keep clicks below view y 700)
- F, then a click on an own Drone: the cast is issued and the Drone is in its delay.
- Two Shift-clicks on two own units: two casts queued, the targeting kept while Shift is held, ended at its release.
- Right-click cancels; Escape cancels.
- A click on the ground, on an enemy, on the Transporter itself: ignored with the invalid-target feedback, the targeting staying.
- Too little energy: after a cast on a Drone leaves 25, a click on a Lancer (50) is refused with the refusal's feedback, the targeting staying.
- The pointer over a valid target and over an invalid one.

## Checks
- **While you work:** `cargo test -p space_crystals --test game commands` (or your file's name) and `cargo test -p space_crystals --lib`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (no golden may move);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **M6b** (the Regeneration Field, being merged) adds `Ability::Field { on }` and `SpellDef::Field` in the sim; a sim phase on Stasis (M7a) may start in `crates/sim`. Keep out of the sim, but for the least arm an exhaustive match needs.

## Commits
- **One commit:** `E8a-2: the targeting of a targeted unit cast (0536, 0537)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once a click casts. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its rules or numbers, or the sim's gate (no new sim function: the plan needs none).
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines: where the targeting branches; a click, a Shift-click, an invalid click and a refusal; the pointer; the tests; the docs; the checks and anything left; what E8b's minimap pick should know.
