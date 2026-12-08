# Task E4: the Lancer, the Heavy Portal's first unit (design changes 0531, 0550)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. **This is an entity phase**: you assemble a unit from what exists. Its mechanics are built: damage by distance (M2), the held beam's look (C1), the Heavy Portal (E3), a turret whose hull aims too (the Hand of Heaven's).

## The design
- **The unit:** `factions/colonists/units/lancer.md` (36 lines, all of it): its placeholder stats (cite the heading above them: the design-citation test checks headings), turret, attack, cost and panel.
- **The change entries** `artifacts/designer/changes/0531-lancer-hover-vehicle.md` and `0550-lancer-stops-at-range.md`: their Verification is your acceptance.
- **Damage by distance:** `systems/mechanics/damage_by_distance.md`.

## As built
- **How to add a unit:** `docs/architecture/adding-a-unit-or-structure.md` (read it whole). Append `Lancer` at the end of `kind_registry!` (`crates/sim/src/defs.rs`).
- **A HoverVehicle:** the Drone (`crates/sim/src/defs/colonists/units/drone.rs`: `UnitBase::HoverVehicle` and its three DragMovement numbers).
- **A turret with a narrow arc:** `TurretAttrs { turn_angle, turn_rate }` (the Raptor's, `crates/sim/src/defs/gdo/units/raptor.rs`: `turn_angle` is the whole arc in radians, PI / 3 for its 60°; `turn_rate` in radians per tick). A HoverVehicle turns in place (`defs/units/bases.rs`), so `combat::turret::aims_by_hull` holds for the Lancer: it stops with its target in range and turns its hull toward it until the target is in its arc, as the Hand of Heaven does (`crates/sim/src/combat/turret.rs`'s module docs; `Unit::aim_hull`, `movement::turn_in_place`).
- **Damage by distance:** `AttackAttrs::falloff: Some(Falloff { min_damage })`, the attack's `damage` its MaxDamage (`crates/sim/src/defs/units/attack.rs`); no def uses it yet: its tests (`crates/sim/src/combat/phases/tests/damage_by_distance.rs`) show it on a `TestDef`.
- **The held beam:** the client kind's `shot: Some(ShotStyle::HeldBeam)` (`crates/game/src/combat_effects.rs`, `combat_effects/beams.rs`); no kind uses it yet: C1's tests show it on a test kind.
- **The Heavy Portal** (E3): `crates/sim/src/defs/colonists/structures/heavy_portal.rs` (its production list, empty) and its panel (`crates/game/src/command_ui/interface/templates/colonists/heavy_portal.rs`), whose Q is a `Planned` Lancer (`templates/planned.rs`).
- **Models to copy:** the Skysling (E1b: `defs/colonists/units/skysling.rs`, its client kind, its panel, `crates/sim/tests/skysling.rs`, the golden `colonists_skysling`).
- **Generated files:** the panel snapshot (`crates/game/src/command_ui/interface/tests/panels.snapshot.txt`, `SC_BLESS=1`) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`).

## Goal
1. **The def,** `crates/sim/src/defs/colonists/units/lancer.rs`, from the design's placeholder stats: a HoverVehicle (its TurnRate and three DragMovement numbers), its Silhouette, HP, Shields, armour, sight, BeaconCapacityCost 2; its turret (30° in all, 12° a frame); its attack (FullyConnected, Ground only, single target, MaxDamage 9 with a falloff to MinDamage 3 at its Range of 4, MinRange 0, Aim 1, Firing 1, Cooldown 1, Reload 5); no Attack Ground. The Fusion Core's energy weapon upgrades aren't designed yet: no upgrade tag.
2. **Its recipe:** the Heavy Portal's Q trains it, 125 Space Crystals, 240 frames, no prerequisite beyond the Heavy Portal.
3. **The panels:** the Heavy Portal's Q a live Train in place of its `Planned` entry (the other planned entries stay); the Lancer's panel the basic combat unit's, without D (as the Skysling's, or the nearest kind without Attack Ground).
4. **Its client kind:** a placeholder hover-vehicle look (the Drone's, larger), a two-letter label no other kind uses, `shot: Some(ShotStyle::HeldBeam)`.
5. **The hull's aim:** check that a Lancer whose target is outside its arc turns its hull at a HoverVehicle's TurnRate and fires once the target is in arc, and that a Lancer sliding with momentum turns while it slides (the design: it keeps sliding the way it was going while it turns to aim). If the code doesn't (a turn only at rest, or another base's spin rate), fix it only if the fix is local to the turn, a few lines with no other unit's behaviour changed; otherwise report it with an `#[ignore]`d test that shows it.
6. **The computer players** (`crates/ai`): only what no longer compiles.

## Tests
- **The sim** (`crates/sim/tests/lancer.rs`, in the program that holds `skysling.rs`): 0531's Verification (trained at Q for 125 and 240 frames, 2 Beacon Capacity; 9, 6 and 3 damage at a gap of 0, 2 and 4 grid units against PointArmor 0, one less against 1; Attack on an aircraft and Attack Ground refused; a target out of its arc: the hull turns, then it fires; sliding past a target it fires while the target stays in arc; top speed about 10 su a frame on open ground, half on Rugged); 0550's (an Attack from 8 grid units: it stops at 4, edge to edge, for 3 a hit; moved next to the target then Attack: it fires from there, no backing off, for up to 9).
- **The client:** the Heavy Portal's Q live (and greyed without the crystals); the Lancer's panel (no D); its held beam drawn while it attacks (as C1's test of the style).
- **One golden,** `colonists_lancer`, with the other Colonists goldens: a Heavy Portal trains a Lancer, which duels a Cults Seeker, closing in. No other golden may move: one that does is a finding, report it, don't re-bless it.
- **No QA shots:** the Director takes them.
- **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part), the regenerated controls doc, the panel snapshot, the guides' lists of what is greyed (`docs/playtest/m3.md`).

## Checks
- **While you work:** the program with your sim tests, and `cargo test --workspace --test game`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time.

## Running beside you
- **M8b-2** finishes the client's detection: `crates/game/src/object_render*`, `fog/sight.rs`, `crates/game/tests/commands/detection.rs`, `docs/architecture/client-architecture-visuals.md`. Keep out of those. If you add a client test module, register it in `tests/commands/main.rs` with a one-line change.

## Commits
- **One commit:** `E4: the Lancer (0531, 0550)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once a Lancer trains at the Heavy Portal, and amend as you go. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its numbers. Don't build the Fusion Core's research, the Heavy Portal's other units or a closing-in behaviour (0550: none).
- **Goldens:** re-bless none but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 8 lines: the def and its kind's place; the recipe and panels; the client kind; the hull's aim (as built, or what you fixed or found); the tests and the golden; the checks and anything left.
