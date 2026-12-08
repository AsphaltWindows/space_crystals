# Task E10: the Warden, the Colonists' hover vehicle with antimatter missiles and torpedoes (design change 0545; the first user of Multiple Weapons, 0544)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **This is an entity phase**: you assemble a unit from what exists; no new mechanic. Keep tool output short (head, grep, cut, `-q`). **Budget your context:** read the functions and defs you copy from, not whole files (predecessors used all their context in 50 to 100 calls by reading whole files). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next: a foreground command that times out keeps running, and a retry queues another behind it.

## Your starting point
Your worktree starts at origin/master. Bring in E9 (the Demolisher, its golden `colonists_demolisher`, the Heavy Portal's R live), which the Director is gating now: `git merge --ff-only worktree-agent-a0c105942a1f82b98`. Your golden comes after its golden in every list and count. If the gate finds something, the Director tells you.

## The design
- **The unit:** `factions/colonists/units/warden.md` (37 lines, all of it): a HoverVehicle from the Heavy Portal (E), needing an Exophysics Engine; two weapons and no mode switch: antimatter missiles at air (a homing multi-hit salvo) and antimatter torpedoes at ground (slow, non-homing, an area blast, Attack Ground); a 360° turret; its placeholder stats (cite the heading above them: the design-citation test checks headings).
- **The mechanics:** `systems/mechanics/multiple_weapons.md` (built in M3a/M3b), `systems/mechanics/multi_hit_attacks.md`.
- **The change entries** `artifacts/designer/changes/0545-warden.md` (its Verification is your acceptance) and `0544-mechanics-files-multiple-weapons.md` (Multiple Weapons: its Verification on the Warden itself).

## As built (your models)
- **Multiple Weapons:** a two-weapon test def (`crates/sim/src/combat/weapons/tests/two.rs`, M3b): how a def lists two weapons, each with its own domain and reload; yours is its first real user.
- **A HoverVehicle:** the Drone (`crates/sim/src/defs/colonists/units/drone.rs`, its DragMovement) and the Lancer (`lancer.rs`).
- **A homing salvo against air:** the Slinger (Missile) (`defs/colonists/units/slinger_missile.rs`).
- **A slow non-homing projectile (DoublyDisjointed):** `grep -rl DoublyDisjointed crates/sim/src/defs` (the Assault Bike, the Hornet, the Specter); an area blast: a def with an AoE radius (`grep -rn aoe crates/sim/src/defs | head`).
- **A unit needing a tech building:** the Demolisher's `requires: [StructuralAnalyzer]` (E9); the Exophysics Engine exists (`defs/colonists/structures/exophysics_engine.rs`).
- **Attack Ground in a panel:** when the client offers it (`crates/game/src/command_ui/interface/templates/offers.rs`) and a unit that has it (`grep -rln AttackGround crates/game/src/command_ui/interface/templates`).
- **The client's Heavy Portal panel:** `crates/game/src/command_ui/interface/templates/colonists/heavy_portal.rs`: `(2, Planned::Warden)` becomes the live E (greyed with its requirement until an Exophysics Engine stands, as the Demolisher's R).

## Goal
1. **The Warden,** `crates/sim/src/defs/colonists/units/warden.rs`, `Warden` appended to `kind_registry!` (`crates/sim/src/defs.rs`): the design's placeholder stats (64x48 su, 180 HP + 120 Shields, armour 1/1, sight 8, BeaconCapacityCost 3; hover TurnRate 8°/frame, ForwardAcceleration 2.0, Omni 0.8, Drag 0.4, MaxSpeed 7; turret 360°, 8°/frame); its missiles at air (4 × 8 damage, HitInterval 2, Range 6, ProjectileSpeed 18, Aim 2 / Firing 8 / Cooldown 2 / Reload 20, homing); its torpedo at ground (100 damage over an AoE radius of 48 su, Range 6, MinRange 1 grid unit, ProjectileSpeed 6, Aim 4 / Firing 2 / Cooldown 4 / Reload 30, non-homing); trained at the Heavy Portal (E) for 175 Space Crystals over 400 frames, needing an Exophysics Engine.
2. **The client:** its kind (a short label of your choice, e.g. `WD`; a hover vehicle's look; each weapon's shot style as the models draw theirs), its panel (the basic combat panel with D: Attack Ground, no Reverse), the Heavy Portal's E live; `Planned::Warden` gone.
3. **The computer players** (`crates/ai`): only what no longer compiles.
4. **Not built:** the Exophysics Engine's antimatter upgrades (its research isn't in the game). Say so in the def's docs.

## Tests
- **The sim** (`crates/sim/tests/warden.rs`, registered where `demolisher.rs` is): trained at the Heavy Portal with an Exophysics Engine, refused without; its stats; 0545's Verification: top speed almost at once, stopping almost at once, turning slowly (hull and turret about 8°/frame); 4 homing missiles per salvo at an aircraft; at ground units a slow torpedo that a moving unit can sidestep, blasting a 48 su radius; Attack Ground firing a torpedo at a point; no torpedo at a target inside 1 grid unit; with an aircraft and a ground unit near, one at a time, the turret re-aiming on a switch and each weapon keeping its own reload.
- **The client:** the Heavy Portal's E greyed without an Exophysics Engine and live with one; the Warden's panel with D Attack Ground; a right-click on an aircraft and on a ground unit giving an Attack (0544's client part, owed since M3b).
- **One golden,** `colonists_warden`, after `colonists_demolisher`: a Warden shooting down an aircraft with its missiles and blasting ground units with a torpedo. Added to the goldens' list and count (`golden/main.rs`, `crates/game/tests/replay.rs`, `docs/architecture/replays-and-golden-hashes.md`). The golden program is `sim_golden` (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden -- golden_colonists_warden`). No other golden may move.
- **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part), the regenerated controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`), the panel snapshot (`SC_BLESS=1`), the player's guide where it lists what is planned (`grep -rln Warden docs/playtest`).
- **No QA shots:** the Director takes them.

## Checks
- **While you work:** `cargo test -p sc_sim --test sim_gdo_colonists -- warden` and `cargo test -p space_crystals --test game`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (lists that name every kind: building armours, the robustness match, the `data::` tests, the editor's palette);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` (cite, don't quote; no question numbers in comments) and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs.

## Running beside you
- **M10a-2**, then **M10b** (the Prayer-mobile's aimed Suppress): `suppress.rs`, `sim/casts.rs`, `sim/cast_on.rs`, `orders/cast_toward.rs`, `defs/cults/`, and in the client `command_ui/resolution.rs`, `command_ui/indicators/cast.rs`, `combat_effects/casts.rs`, `templates/parts.rs`. Keep out of those.

## Commits
- **One commit:** `E10: the Warden (0545)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the Warden trains at the Heavy Portal, and amend after each part that passes. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its numbers.
- **Goldens:** re-bless none but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.

## Report
At most 8 lines: the Warden (def, two weapons, recipe and requirement); the client kind and panels; the tests (0545's Verification); the golden; the docs; the checks and anything left.
