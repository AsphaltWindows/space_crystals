# Task E8a: the Transporter and the targeting of its Transport (design changes 0536, 0537)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. **This is an entity phase with a client mechanic in it**: the Transport itself is built in the sim (M5b); you add the unit, and the client's targeting of a targeted unit cast, which no unit has had before. A later phase (E8b) adds the shimmer, the arrival's effect and the golden. Keep tool output short (head, grep, cut, `-q`), and read files by the lines you need: the client's files are large.

## The design
- **The unit:** `factions/colonists/units/transporter.md` (43 lines, all of it): its placeholder stats (cite the heading above them), Energy, Transport (Targeting, Cost, the delay, arrival, interruption, queueing) and its ObjectInterfaceState.
- **The cast's targeting:** `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast` and `> Queueing`; `systems/controls/interface.md > AwaitingTarget` (Shift while targeting, invalid target clicks) and its rule on pressing an unavailable command.
- **The minimap:** `systems/controls/hud.md > Minimap > Using it` targets only ground; the Transporter's doc makes its targeting the exception (an own unit on the minimap). Which unit a minimap click picks is open with the Designer (`artifacts/director/questions/Q0237-the-minimap-unit-pick.md`): build its option 1, in one function that is easy to change.
- **The change entries** `artifacts/designer/changes/0536-transporter.md` and `0537-transport-shift-queueable.md`: their Verification is your acceptance, but for what the sim's tests already cover (below) and the shimmer (E8b).

## As built
- **The Transport (M5b):** `OnUnitEffect::Transport` and `OnUnitDef { effect, cost, range, targets, delay }` (`crates/sim/src/defs/spells.rs`); `crates/sim/src/transport.rs` and `sim/transport.rs` (`Sim::transport_of`); `SimEvent::CastOn` and `SimEvent::Transported`. Its tests (`crates/sim/src/sim/transport/tests.rs`) cover the mechanic on a `TestDef` caster with the Transporter's numbers: the freeze, held orders, arrival, the caster gone, queueing, the refusals. Don't repeat them; test the real unit's def and recipe.
- **The command:** `Ability::CastOn { spell, target }` (`crates/sim/src/command.rs`, given as `Command::Ability { units, ability }`); the gate's refusals (`sim/cast_on.rs`); the queued step (`OrderKind::CastOn`, `orders/cast_on.rs`): M5a's tests (`sim/cast_on/tests.rs`) show how a cast is given at once and Shift-queued.
- **Energy and spells on a unit:** `ObjectDef::energy` and `UnitDef::spells` (`crates/sim/src/defs/units.rs`); models: the Cults Disciple (`defs/cults/units/disciple.rs`) and its client panel.
- **A HoverCraft at the Robo Portal:** the Observer (`defs/colonists/units/observer.rs`, its client kind and panel); the Robo Portal's recipes (`defs/colonists/structures/robo_portal.rs`: W the Observer, requires a Relay Array) and `Planned::Transporter` at its E (`templates/colonists/robo_portal.rs`, `templates/planned.rs`).
- **The client's targeting:** `InterfaceState::AwaitingTarget { pending, queued }` (`crates/game/src/command_ui/interface.rs`); Shift while targeting (`command_ui/systems.rs`); a click's target (`command_ui/resolution.rs`: `MapTarget::at` on the map, `MapTarget::on_ground` on the minimap, ground only); the pointer's look (`command_ui/cursor.rs`); the refusals' and invalid targets' feedback (`command_ui/feedback.rs`). Attack's targeting is the nearest model of a unit command awaiting a target.
- **The minimap:** `crates/game/src/hud/minimap.rs` and `hud/minimap/raster.rs` (`marks`, `dot_texels`: a mark's size).
- **The client's tests:** `crates/game/tests/commands/` (helpers in `main.rs`; `portals.rs` trains at the Robo Portal; `detection.rs`'s `drawn_at` finds an aircraft's drawn body, which is drawn raised: click it there, in view coordinates). The HUD's top bar covers the top of the world view in those tests: keep clicks and boxes below about view y 700.
- **Generated files:** the panel snapshot (`SC_BLESS=1 cargo test -q -p space_crystals --lib -- every_kinds_panel_matches_the_snapshot`) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`).

## Goal
1. **The def,** `crates/sim/src/defs/colonists/units/transporter.rs`, last in `kind_registry!`: a HoverCraft in the air with its placeholder stats (Silhouette, SeparationRadius, HP, Shields, armour, sight, Groupable false, BeaconCapacityCost 2, the HoverCraft numbers), its energy (MaxEnergy 200, 50 at the start, 0.75 a second), its one spell `SpellDef::OnUnit(OnUnitDef { effect: Transport, cost: PerCapacity(25.0), range: None, targets: Own, delay: 16 })`; no attack, no carrying.
2. **Its recipe:** the Robo Portal's E, 125 Space Crystals, 400 frames, requires a Relay Array (greyed "Requires a Relay Array" until one stands); `Planned::Transporter` removed.
3. **Its panel:** Q Move, E Hold Position, S Patrol, X Stop, F Transport; no attack commands; right-click Move (Follow on a unit). Its energy shown as the Disciple's is.
4. **The targeting of a targeted unit cast** (for any `Ability::CastOn`, the Transport the first): F awaits a target. A left-click on a unit the cast may take issues `Ability::CastOn` for the selection (the first caster in id order that may: no smart-casting). A Shift-click queues it and the targeting stays while Shift is held. A right-click or Escape cancels. A click on anything else (the ground, an enemy, the caster itself, a unit already in a delay, a Drone deploying into a Beacon) is an invalid target click: ignored, with the invalid-target feedback, the targeting staying. Too little energy for that target: the order is refused with the refusal's feedback naming the reason. The pointer shows a valid target as Attack's does.
5. **The minimap unit pick,** only while a targeted unit cast awaits its target (every other minimap click unchanged): a left-click picks the nearest valid target among the player's units whose mark the click touches; touching none, an invalid target click.
6. **Its client kind:** a placeholder look for a hover aircraft (the Observer's, larger), drawn raised as aircraft are; a two-letter label no other kind uses.
7. **The computer players** (`crates/ai`): only what no longer compiles.

## Tests
- **The sim** (`crates/sim/tests/transporter.rs`, in the program that holds `observer.rs`): trained at the Robo Portal's E only once a Relay Array stands, for 125 and 400 frames, 2 Beacon Capacity; its energy (200, 50 at the start, 0.75 a second); 0536's items with the real Transporter (a Drone for 25: frozen 16 ticks, arriving below it; a 50-cost target refused at 40 energy; two Transporters transporting each other).
- **The client** (a test file of your own in `crates/game/tests/commands/`): the Robo Portal's E greyed without a Relay Array and live with one; F awaits a target; a click on an own Drone issues the cast (the Drone in a delay); two Shift-clicks queue two casts and keep the targeting; right-click and Escape cancel; the ground, an enemy and the Transporter itself ignored with the invalid-target feedback; too little energy refused with its feedback; the minimap pick (a click on an own unit's mark picks it; on empty ground ignored); the Transporter's panel.
- **No golden and no QA shots:** E8b's and the Director's.
- **The docs:** the client's command-UI architecture doc (`docs/architecture/`: the targeting of a targeted unit cast, the minimap pick), `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part), the controls doc and the panel snapshot regenerated, `docs/playtest/m3.md` (the guides' greyed lists).

## Checks
- **While you work:** the program with your sim tests, `cargo test -p space_crystals --lib`, `cargo test -p space_crystals --test game`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (no golden may move);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time.

## Running beside you
- **M6a-2** finishes Overcharge, another targeted unit cast: `crates/sim/src/defs/spells.rs` (it renames `OnUnitDef::delay` to `time`), `sim/cast_on.rs` (`may_cast_on`), `buffs.rs`, `transform.rs`, `overcharge.rs`, `sim/overcharge.rs`, `sim/kinds.rs`, `sim/transform.rs`, `ruleset/check.rs`, the client's `combat_effects/buffs.rs` and `draw.rs`, `docs/architecture/combat.md` and the buffs' doc. Keep out of those. Write the Transporter's def with the field as your worktree has it (`delay`): the Director renames it at the merge. If the client needs the sim's target check for a cast, add a small public function beside `may_cast_on` that calls it, without reshaping it, and say so in your report.

## Commits
- **One commit:** `E8a: the Transporter (0536, 0537)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once a Transporter trains, and amend as you go. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its numbers or the Transport's rules (the sim's mechanic is done). No shimmer, arrival effect or golden (E8b).
- **Goldens:** don't re-bless any.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 8 lines: the def and recipe; the panel; the targeting (where it lives, how a click and a Shift-click resolve, the feedback); the minimap pick; the client kind; the tests; the checks and anything left; the handoff for E8b (what the shimmer and the arrival's effect read).
