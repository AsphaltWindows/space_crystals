# Task M4: the damage ramp (the mechanic the Demolisher uses)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply; above all, **start `cargo build --workspace --all-targets` in the background with your first call**. **Your phase is a mechanic**, in the sim. **Your budget is 65 tool calls, a hard limit.**

## The design
- `systems/mechanics/damage_ramp.md` (18 lines, all of it): the rules, the resets and what is not a reset.
- **Its first user, for its numbers only:** `factions/colonists/units/demolisher.md` (its AttackAttributes: Damage 6, an 8-frame cycle, RampCap ×3 over RampTime 80 frames; a turret of 60° in all). The Demolisher itself is a later phase's.
- **Leaving range or vision:** `systems/controls/command_behaviors.md > AttackingObject`.
- **Modes:** `systems/mechanics/modes.md`. **Attack speed:** `systems/combat.md > AttackSpeed`. **Armour after the multiplier:** `systems/combat.md > Damage Calculation`.
- **A new Attack order on the target already held:** an open question (Q0236). Proceed on its assumption: it keeps the ramp (the attack doesn't leave its target); an Attack on any other target resets it.

## As built
- **Damage per hit:** `Shooter::damage` in `crates/sim/src/combat/phases.rs` (a surge's, the Damage, or the damage by distance, `AttackAttrs::falloff`, from the phase before yours); the hit in `combat/phases/effects.rs` (`hit`).
- **The attack's state:** `AttackState` in `crates/sim/src/combat.rs`: `target` (what the base's behaviour engages), `engage`, `engage_ground`, `forget` (the removal path), its optional fields left out of files while unset; its save and hash in the same file (the capability's `hash`, `fresh`, `on_change_kind`).
- **The turret:** `crates/sim/src/combat/turret.rs`: a turreted unit's sequence runs at its LockedTarget (`TurretState::locked`), not at `AttackState::target`; `in_arc`; `step`.
- **A mode change:** `on_change_kind` (`combat.rs`) keeps the attack as it was when the weapon stays the same; a toggle that changes no kind (`patches::switch`). **A carrier:** entering a network or a tunnel resets the attack state (`sim/network.rs`, `sim/tunnels.rs`).

## Goal
1. **The def:** `AttackAttrs::ramp: Option<RampDef>` with RampTime (ticks) and RampCap. `None` for every built-in attack.
2. **The state:** the attacker's ramp, its target and the tick of its first hit on it, in `AttackState`; saved and hashed only while set, so that no golden moves.
3. **Each hit** on the ramp's target deals the damage times `1 + (cap − 1) · min(1, held / RampTime)`, `held` counted in ticks from its first hit on that target; the first hit on a target starts the ramp at ×1. It multiplies the damage `Shooter::damage` gives (after a falloff and, once research exists, attack upgrades), before armour. Attack speed changes how many hits land, not the ramp's time.
4. **The resets**, to nothing, the next hit starting again at ×1, in one function every path calls: the attack switches target (the turret's LockedTarget for a turreted unit, else `AttackState::target`), so that A, then B, then A again starts from ×1; the target is destroyed, or leaves range or its owner's vision; the target leaves the turret's arc (even if the hull then turns to bring it back); and an order that ends the attack: Stop, Move, an Attack on another target, a mode change (any: a kind change keeping its weapon, a toggle), entering a carrier.
5. **Not a reset:** an AttackMove or Patrol that keeps attacking the same target; the turret keeping it in arc while the vehicle moves; an Attack order on the same target (Q0236's assumption).
6. **Cost:** an attacker with no ramp set pays one check, at most, per tick: find where range, vision and arc are already decided for the attack (`command_behaviors.md > AttackingObject` step 2's check), rather than adding a scan.
7. **`Ruleset::check`** refuses a ramp where it can't apply: on a projectile, area or surge attack (as M2's falloff), a RampCap below 1, a RampTime of 0, and a ramp with a falloff on the same attack (no design unit has both, and their order isn't designed). The ramp is structure in the ruleset (`ruleset/structure.rs`), its time and cap live (see M2's `a_falloff_is_structure_and_its_min_damage_lives` in `ruleset/tests.rs`).
8. **The docs:** `docs/architecture/combat.md` (after M2's "Damage by distance" entry) and your modules' docs.

## Tests (with `TestDef`: a FullyConnected attacker with a ramp, and one with a turret of a narrow arc)
- The Demolisher's numbers: Damage 6, an 8-tick cycle, ×3 over 80 ticks: the hits climb from 6 to 18 and stay at 18; the first hit deals 6.
- Armour applies to the result (armour 3: the first hit 3, the capped one 15). A faster attack lands more hits on the same curve.
- Each reset: A, B, A; the target destroyed and a new one; the target out of range for a tick and back; out of vision and back; out of the turret's arc within range and back (the first hit after it at ×1, then climbing again); Stop; Move; an Attack on another target; a mode change keeping the weapon; entering a carrier.
- Each non-reset: AttackMove keeping the target; the turret keeping it in arc while the unit drives; an Attack on the same target.
- Save and load mid-ramp: the same state and hash.

## Behaviour, goldens, perf
- **Goldens:** none may move (no built-in attack has a ramp). A golden that moves is a bug: stop and report it.
- **Perf:** a tick with no ramp under way costs what it does now. The Director runs the A/B.

## Checks
- **While you work:** your modules' lib tests (`cargo test -p sc_sim --lib -- combat::`) and the combat program (find it in `crates/sim/Cargo.toml`).
- **At the end, once each** (start them by about 48 of your calls; `cargo build` passing is not a check):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time.

## Running beside you
- **The entity phases** add Colonists kinds: `crates/sim/src/defs/colonists/`, `kind_registry!`, the client kinds and panels. Keep out of those.
- **The targeted unit casts** (M5a) may still be merging: `defs/spells.rs`, `command.rs`, `orders.rs` and `orders/*`, `sim/gate*`, `sim/casts.rs`. Keep out of those; an order ending the attack reaches the attack through `AttackState` (`engage`), so you shouldn't need them.

## Commits
- **One commit:** `M4: the damage ramp (0546, 0551)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the climb from 6 to 18 is green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its rules or numbers. Don't build the Demolisher, its beam's look, or any unit.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines: the def and the state; the multiplier and where it applies; the resets and where each is caught; the check; the tests; the checks and anything left; the handoff for the Demolisher's phase.
