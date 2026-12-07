# Task M3b: Multiple Weapons, a unit's second weapon (design change 0544, the mechanic)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply; above all, **start `cargo build --workspace --all-targets` in the background with your first call**. **Your phase is a mechanic** in the sim, the second half of Multiple Weapons: M3a put every reader behind accessors; you give a unit its second weapon. **Your budget is 80 tool calls, a hard limit.**

## The design
- `systems/mechanics/multiple_weapons.md` (16 lines, all of it): the rules you build.
- `artifacts/designer/changes/0544-mechanics-files-multiple-weapons.md`: its Verification is your acceptance, on a test unit (the Warden itself is a later phase's).
- **Its first user, for its numbers only:** `factions/colonists/units/warden.md` (its turret and its two weapons' placeholder stats).
- **The attack sequence:** `systems/combat.md` (its phases, which are interruptible; ValidTarget; DoublyDisjointed; AoEDamage; MinRange).

## As built (M3a, merged)
- **The view:** `crates/sim/src/combat/weapons.rs` (`Weapons`, `WeaponSlots`; `second` always `None`; the two-weapon branches of `for_target`, `ground`, `farthest`, `threat` written but untried). Its builders in `combat.rs`: `weapons` (research and buffs applied), `weapons_in_hand`, `weapons_of`, `cycling_weapon`. Read `docs/architecture/combat.md` > "The weapons in hand".
- **M3a's handoff, the places a second weapon reaches:**
  - **The cycle:** `AttackState` (`combat.rs`) runs one sequence, with `cycling()`: phase 5e (`combat/step.rs`), the turret (`orders/turret.rs`: the LockedTarget kept and picked with `cycling()`), `combat/occupants.rs`.
  - **Kept reloads** (M1, `crates/sim/src/kept_reloads.rs`): a weapon is a form and a slot (`Weapon { form, slot }`), built for this; `stash` and `resume` read the reload of `cycling_weapon`, which must become the stashed or resumed weapon's.
  - **The scan:** `orders/world/scan.rs::pick` measures its box and its acquisition reach by `farthest()`; only the valid-target and in-range checks are per candidate.
  - **`threat()`:** Air with Ground makes `Universal`, and `domain_allows(Universal, Underground)` is true: an Air and Ground unit would threaten an Underground unit's scan and resolve an Attack on one (`orders/resolution.rs::Abilities`, the scan's ranking).
  - **The guard** `crates/sim/tests/augmentation/raw_reads.rs` doesn't count `weapons_of(`.
- **The gate** (`sim/gate/orders.rs`) already asks `can_hit` and `targets_ground`.
- **A projectile in flight** carries its damage, radius and domain (`combat/projectiles.rs`).
- **The client** reads a unit's attack directly in `crates/game/src/command_ui/interface/templates/offers.rs` (~152) and `templates.rs` (~272), `command_ui/resolution.rs` (~196), `combat_effects/beams.rs` and `bomb_marks.rs`.

## Goal
1. **The def:** `UnitDef::second_attack: Option<AttackAttrs>`, `None` for every unit today (a field, not a list: the design caps a unit at two weapons). `weapons_of`, `weapons_in_hand` and `weapons` fill `Weapons::second` (and `WeaponSlots` gets its second slot, research and buffs applied to each weapon on its own).
2. **The weapon in hand:** `AttackState::weapon: u8`, the slot whose sequence runs (0 the first); saved and hashed only while not 0, so that no golden moves. `Weapons::cycling` gives that slot's weapon.
3. **The target picks the weapon:** the sequence's target (a turreted unit's LockedTarget, else `AttackState::target`; a location: the ground weapon) gives the weapon (`for_target`, `ground`). When it isn't the one in hand, **one function switches** it: the old weapon is stashed (its reload runs on, `kept_reloads::stash` with its own slot), the new one resumed (`resume`: what is left of its own reload, if any), and the new weapon's sequence starts with its own Aim and any turret turn. A switch happens only where the sequence may be interrupted (no phase, Aiming, Reloading); **Firing and Cooldown are never cut short**: they end first.
4. **The turret:** the LockedTarget kept and picked (`orders/turret.rs`, `World::turret_pick`) by each candidate's own weapon (its Range, MinRange, domain), not by `cycling()`.
5. **Choosing targets by itself:** the scan takes candidates any weapon can hit, each acquired at its own weapon's reach (the larger of the sight term and that weapon's effective Range); the box stays the farthest weapon's. A one-weapon unit's scan costs what it does now.
6. **The threat** is the set of domains its weapons can hit, not one `TargetDomain`: a small `Copy` value (a bitset, or `can_hit` per domain) for its readers (`combat::threat`, the scan's ranking, `Abilities`). Air with Ground doesn't take Underground.
7. **`Ruleset::check`** refuses: a second weapon without a first; two weapons whose TargetDomains overlap (Universal overlaps any); two that can target the ground; a damage ramp on a unit with two weapons (none is designed); a second weapon on a structure.
8. **The client:** each direct read asks the right question: the panel offers Attack Ground when any weapon can target the ground; right-click resolution uses the set of domains; a shot is drawn from the weapon that fired it (`AttackState::weapon`). No new look (the Warden's phase draws its torpedoes). `crates/ai`: only what no longer compiles.
9. **The guard** `raw_reads` counts `weapons_of(` too.
10. **The docs:** `docs/architecture/combat.md` ("The weapons in hand", and the attack sequence's entry), `object-model-state.md`, your modules' docs.

## Tests (with `TestDef`: a two-weapon hover vehicle on the Warden's numbers, its 360° turret at 8°/frame)
- **0544's Verification:** an Attack on an aircraft fires the salvo (4 missiles, 2 frames apart); then an Attack on a ground unit: the turret turns, aims (4 frames) and fires a torpedo while the missiles' reload still runs; back to the aircraft: the missiles fire only once their own reload is done, which ran on meanwhile.
- **Never cut short:** a switch asked for during Firing or Cooldown waits for its end; during Aiming (the old Aim dropped) or Reloading (the old reload kept, running on) it happens at once.
- **The torpedo:** DoublyDisjointed, lands where the target stood at the end of its Aiming (a target that moves away is missed), area damage there; MinRange: no torpedo at a ground target within 1 grid unit, while an aircraft that close is fired at.
- **Attack Ground** fires torpedoes at the location; refused for a unit with no weapon that can.
- **Choosing by itself, each at its own reach:** with the missiles' Range made 8 and the torpedoes' 4 (a test variant), an idle unit acquires an aircraft at 7 grid units but not a ground unit at 7, and a ground unit at 3.
- **The threat:** an Air and Ground unit is no threat to an Underground unit's scan; it can't be ordered to attack an unsurfaced Underground unit.
- **Each weapon its own research:** a bonus to one weapon's Damage leaves the other's alone (`combat::weapons`).
- **Save and load** mid-reload of the stashed weapon, with the second in hand: the same state and hash; a one-weapon unit's file and hash unchanged.
- **The check's** refusals, each one.
- The client's: Attack Ground offered for the test unit; the resolution of a right-click on an aircraft and on a ground unit.

## Behaviour, goldens, perf
- **Goldens:** none may move (no unit has a second weapon). A golden that moves is a bug: stop and report it.
- **Perf:** a tick of one-weapon units costs what it does now. The Director runs the A/B.

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- combat::` and the combat and orders programs (find them in `crates/sim/Cargo.toml`).
- **At the end, once each** (start them by about 62 of your calls; `cargo build` passing is not a check):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time.

## Running beside you
- **E6** (the Observer) adds a Colonists unit: `crates/sim/src/defs/colonists/`, `kind_registry!`, the client's `kinds/` and `templates/colonists/`, `templates/planned.rs`, the panel snapshot. Keep out of those.

## Commits
- **One commit:** `M3b: Multiple Weapons (0544)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once 0544's Verification test is green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its rules or numbers. Don't build the Warden, its torpedo's look, or any unit.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 8 lines: the def and the state; where the switch happens and the function; the turret and the scan; the threat; the check; the client; the tests; the checks and anything left; the handoff for the Warden's phase.
