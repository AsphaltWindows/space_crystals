# Task E11a: the Shield Battery, the Colonists' support vehicle: Overcharge, the Regeneration Field, the Stasis Shield (design changes 0538, 0539)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **This is an entity phase**: the unit's three abilities are built (on test defs) and wait for it; no new mechanic. Keep tool output short (head, grep, cut, `-q`). **Budget your context:** read the functions and defs you copy from, not whole files (predecessors used all their context in 50 to 100 calls by reading whole files). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next: a foreground command that times out keeps running, and a retry queues another behind it.

## Your starting point
Your worktree starts at origin/master. Bring in E10 (the Warden: `kind_registry!`'s last entry, the Heavy Portal's E live, its golden `colonists_warden`, a new `ClientKind::slow_shot` field that every client kind sets), which the Director is gating: `git merge --ff-only worktree-agent-a68fa38421fdc7621`. Your golden comes after the Warden's in every list and count; your client kind sets `slow_shot` as the others do. If the gate finds something, the Director tells you.

## The design
- **The unit:** `factions/colonists/units/shield_battery.md` (63 lines, all of it): a TrackedVehicle from the Heavy Portal (W), needing a Fusion Core **and** a Structural Analyzer; no attack; its energy (CastArc 360°); Overcharge (R), the Regeneration Field (D, a drain toggle), the Stasis Shield (F); its placeholder stats (cite the heading above them: the design-citation test checks headings).
- **The mechanics:** `systems/mechanics/energy_and_effects.md` (targeted unit casts, the drain toggle).
- **The change entries** `artifacts/designer/changes/0538-shield-battery.md` and `0539-stasis-no-recast-units-only.md`: their Verification is your acceptance (the client's looks are E11b's: the Overcharge mark, the field's look, the stasis shell).

## As built (your models)
- **The three abilities,** built and tested on test defs, waiting for this unit: Overcharge (`crates/sim/src/overcharge.rs`, `OnUnitEffect::Overcharge`; `overcharge::longest()` reads every type's Overcharge time: 0 until yours exists), the Regeneration Field (`crates/sim/src/regeneration_field.rs`, a drain toggle), Stasis (`crates/sim/src/stasis.rs`, `OnUnitEffect::Stasis`). How a test def gives them: `grep -rn 'OnUnitEffect::Overcharge\|OnUnitEffect::Stasis' crates/sim/src --include=*.rs | grep -i test | head`, and the regeneration field's tests' def.
- **A unit with a targeted unit cast:** the Transporter (`crates/sim/src/defs/colonists/units/transporter.rs`, its Transport; its client kind `crates/game/src/kinds/colonists/transporter.rs`). The client's panel parts for a unit's targeted casts and toggles come from its def (`crates/game/src/command_ui/interface/templates/parts.rs`).
- **A TrackedVehicle from the Heavy Portal needing tech buildings:** the Demolisher (`defs/colonists/units/demolisher.rs`, `requires: [StructuralAnalyzer]`; its client kind).
- **A drain toggle in the client:** the client has no Regeneration Field command yet. The sim's press is `Ability::Field { on }` (`crates/sim/src/command.rs`, gated in `sim/gate/orders.rs`; `crate::regeneration_field::switch`): the command says on or off, not "toggle". Your model: the Shadebringer's toggles (`PanelCommand::Toggle`, `tanks` in `templates/parts.rs`, its key turning about by the selection's state) and the Riot Shield's raise and lower.
- **The client's Heavy Portal panel:** `crates/game/src/command_ui/interface/templates/colonists/heavy_portal.rs`: `(1, Planned::ShieldBattery)` becomes the live W (greyed with its requirements until both stand).
- **The refusals' texts:** `Reject::TargetInStasis` and `Reject::TargetBeingTransported` (`crates/sim/src/sim/gate/reject.rs`, M7b) have no client text yet: the client's `Clicked::Refused` path turns a `Reject` into a `CommandRefused` naming it (`crates/game/src/command_ui/feedback.rs`).

## Goal
1. **The Shield Battery,** `crates/sim/src/defs/colonists/units/shield_battery.rs`, `ShieldBattery` appended to `kind_registry!`: the design's placeholder stats (64x48 su, 200 HP + 150 Shields, armour 2/2, sight 8, not Groupable, BeaconCapacityCost 3; MaxSpeed 4, Acceleration 0.3, Deceleration 1, TrackWidth 36, reverse 2; MaxEnergy 200, starting at 50, 0.75 per second); Overcharge (R: 50 energy, range 6 grid units, +50 MaxShields and Shields for 320 frames); the Regeneration Field (D: draining 2 per second, 10 to switch on, radius 5 grid units, Shields ×3); the Stasis Shield (F: 100 energy, range 7 grid units, 128 frames); trained at the Heavy Portal (W) for 150 Space Crystals over 480 frames, needing a Fusion Core and a Structural Analyzer.
2. **The client:** its kind (`SB`, a tracked vehicle's look), its panel (Q Move, W Reverse, E Hold Position, S Patrol, X Stop; R Overcharge and F Stasis Shield awaiting a unit target; D the field on and off), the Heavy Portal's W live, `Planned::ShieldBattery` gone; the refusal texts for `TargetInStasis` and `TargetBeingTransported` (short, as the others; e.g. "Target is in stasis", "Target is being transported").
3. **The computer players** (`crates/ai`): only what no longer compiles.

## Tests
- **The sim** (`crates/sim/tests/shield_battery.rs`, registered where `warden.rs` is): trained with both buildings, refused with one; its stats and energy; on the real unit: Overcharge on an own unit (+50 for 320 frames; energy 50), out of range an order that drives into range; the field on (Shields ×3 round it, the drain, off when energy runs out, 10 needed to switch on); Stasis on an enemy unit (128 frames; refused on a building and on a unit in stasis, nothing spent); `overcharge::longest()` is 320.
- **The client:** W greyed with one building and live with both; the panel; R and F awaiting a unit target and a click giving the cast; D toggling; the two refusal texts.
- **One golden,** `colonists_shield_battery`, after `colonists_warden`: a Shield Battery Overcharging an own unit under fire, its field on, and a Stasis Shield on an enemy. Added to the goldens' list and count (`golden/main.rs`, `crates/game/tests/replay.rs`, `docs/architecture/replays-and-golden-hashes.md`; the program is `sim_golden`). No other golden may move.
- **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part), the regenerated controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`), the panel snapshot (`SC_BLESS=1`), the player's guide where it lists what is planned (`grep -rln 'Shield Battery' docs/playtest`).
- **No QA shots:** the Director takes them.

## Checks
- **While you work:** `cargo test -p sc_sim --test sim_gdo_colonists -- shield_battery` and `cargo test -p space_crystals --test game`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (lists naming every kind: building armours, the robustness match, the `data::` tests, the editor's palette);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` (cite, don't quote; no question numbers in comments) and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs.

## Running beside you
- **M10b** (the Prayer-mobile's aimed Suppress in the client), being merged: it regenerated `docs/playtest/controls.md` and changed the Prayer-mobile's F. Where your regenerated docs or the panel snapshot differ from master's at merge, the Director rebases and regenerates: don't hand-merge them.
- **E11b** (the stasis shell and the field's ring) comes after you, from your branch: leave the looks to it.

## Commits
- **One commit:** `E11a: the Shield Battery (0538, 0539)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the Shield Battery trains at the Heavy Portal, and amend after each part that passes. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Not yours:** the looks (E11b: the Overcharge mark, the field's look, the stasis shell); the mechanics (change none; a gap you find goes in your report).
- **The design:** don't change its numbers.
- **Goldens:** re-bless none but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.

## Report
At most 8 lines: the Shield Battery (def, abilities, recipe and requirements); the client kind, panel and refusal texts; the tests (the Verification items); the golden; the docs; the checks and anything left (and any mechanic gap found on the real unit).
