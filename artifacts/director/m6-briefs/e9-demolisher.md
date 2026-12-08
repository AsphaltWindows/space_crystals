# Task E9: the Demolisher, the Colonists' semi-siege beam vehicle (design change 0547; the first user of Damage Ramp, 0546 and 0551)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **This is an entity phase**: you assemble a unit from what exists; no new mechanic. Keep tool output short (head, grep, cut, `-q`). **Budget your context:** read the functions and defs you copy from, not whole files (a predecessor used all its context in 49 calls by reading whole files).

## Your starting point
Your worktree starts at origin/master. Bring in E7 (the Star Portal and the Talon; its golden `colonists_star_portal`; the Heavy Portal's V live), which the Director is gating now: `git merge --ff-only worktree-agent-a57b92f9197c23fa2`. Your golden comes after its golden in every list and count. If the gate finds something, the Director tells you.

## The design
- **The unit:** `factions/colonists/units/demolisher.md` (35 lines, all of it): a TrackedVehicle from the Heavy Portal (R), needing only a Structural Analyzer; a narrow-arc turret; a ground-only energy beam drawn as a constant line; damage that ramps with the time held on one target; its placeholder stats (cite the heading above them: the design-citation test checks headings).
- **The ramp:** `systems/mechanics/damage_ramp.md` (built in M4; its Verification is yours).
- **The change entries** `artifacts/designer/changes/0547-demolisher.md` (its Verification is your acceptance), `0546-damage-ramp.md` and `0551-ramp-resets-out-of-arc.md` (the ramp's).
- **The structures:** `factions/colonists/structures/heavy_portal.md > Produces`, `structural_analyzer.md > Unlocks`.

## As built (your models)
- **A Heavy Portal vehicle with a held beam:** the Lancer (E4): `crates/sim/src/defs/colonists/units/lancer.rs`; its client kind `crates/game/src/kinds/colonists/lancer.rs` (`ShotStyle::HeldBeam`, the BasicCombatUnit panel).
- **A unit needing a tech building:** a recipe's `requires` (e.g. the Plasma Turret's `requires: [FusionCore]` in the Beacon's Warp In list, E5); the Structural Analyzer exists (`defs/colonists/structures/structural_analyzer.rs`, E1a).
- **The ramp:** `crates/sim/src/combat/ramp.rs` (`RampDef` on an attack, `multiplier`); its tests beside it (`grep -rln RampDef crates/sim/src`), which use a test def: yours is its first real user.
- **A TrackedVehicle's movement attributes:** the Syndicate Laser Battery (`defs/syndicate/units/laser_battery.rs`).
- **High ground:** `crate::elevation` (one grid unit added to, or taken from, an attack's range by relative elevation); a test map with high ground: `HIGH_GROUND` in `crates/sim/src/combat/phases/tests/damage_by_distance.rs`.
- **The turrets to outrange:** `PlasmaTurret` (Colonists, Range 6), `MissileTurret` (GDO), `LaserTurret` (Syndicate).
- **The client's Heavy Portal panel:** `crates/game/src/command_ui/interface/templates/colonists/heavy_portal.rs`: `(3, Planned::Demolisher)` becomes the live R button (greyed with its requirement until a Structural Analyzer stands, as the Plasma Turret's needs a Fusion Core).

## Goal
1. **The Demolisher,** `crates/sim/src/defs/colonists/units/demolisher.rs`, `Demolisher` appended to `kind_registry!` (`crates/sim/src/defs.rs`): the design's placeholder stats (80x56 su, 400 HP + 200 Shields, armour 3/3, sight 8, BeaconCapacityCost 4; MaxSpeed 3.5, Acceleration 0.3, Deceleration 1, TrackWidth 44, reverse 1.75; turret 60° in all, 4°/frame); a ground-only attack: Damage 6, Range 8 grid units, Aim 2, Firing 1, Cooldown 1, Reload 4; its ramp: RampCap ×3 over RampTime 80 frames; trained at the Heavy Portal (R) for 250 Space Crystals over 560 frames, needing a Structural Analyzer.
2. **The client:** its kind (a short label of your choice, e.g. `DM`; a tracked vehicle's look; `ShotStyle::HeldBeam`), its panel (BasicCombatUnit, as the Lancer's), the Heavy Portal's R live; `Planned::Demolisher` gone.
3. **The computer players** (`crates/ai`): only what no longer compiles.
4. **Not built:** the Fusion Core's energy-weapon upgrade (its research isn't in the game). Say so in the def's docs.

## Tests
- **The sim** (`crates/sim/tests/demolisher.rs`, registered where `talon.rs` and `lancer.rs` are): trained at the Heavy Portal with a Structural Analyzer, refused without; its stats; 0547's Verification: from 8 grid units it attacks a Plasma Turret, a Missile Turret and a Laser Turret, none of which reaches it, also with the turret on high ground; its hit damage climbs from 6 to 18 over 80 frames on one target and falls back to 6 on a switch (the ramp's Verification); it ignores aircraft.
- **The client:** the Heavy Portal's R greyed without a Structural Analyzer and live with one; the Demolisher's panel.
- **One golden,** `colonists_demolisher`, after the latest Colonists golden: a Demolisher out-ranging a turret and destroying it. Added to the goldens' list and count (`golden/main.rs`, `crates/game/tests/replay.rs`, `docs/architecture/replays-and-golden-hashes.md`). No other golden may move.
- **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part), the regenerated controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`), the panel snapshot (`SC_BLESS=1`), the player's guide where it lists what is planned (`grep -rln 'Demolisher' docs/playtest`).
- **One doc line left by E7:** `docs/architecture/movement-and-collision.md`, wherever it describes a Glider's idle circle: a type may give its own radius (`MovementAttrs::Glider::idle_circle_gu`, the Talon's 1.5 grid units), the tuning's `Air::idle_circle_gu` (1.0) otherwise.
- **No QA shots:** the Director takes them.

## Checks
- **While you work:** `cargo test -p sc_sim --test <the program with demolisher.rs>` and `cargo test -p space_crystals --test game`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (lists that name every kind, e.g. the building armours or the robustness match, may need the new kind);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` (it refuses quoted design text after a citation in comments: cite, don't quote) and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **M7c** (the Laser Battery relay with Prisms in stasis): `crates/sim/src/relay.rs`, `relay/`, `crates/sim/tests/relay/`, the relay's lines in `docs/architecture/combat.md` and `crate::stasis`' docs. Keep out of those.

## Commits
- **One commit:** `E9: the Demolisher (0547)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the Demolisher trains at the Heavy Portal, and amend after each part that compiles. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its numbers.
- **Goldens:** re-bless none but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the Demolisher (def, recipe, requirement, ramp); the client kind and panels; the tests (0547's Verification, the high ground); the golden; the docs; the checks and anything left.
