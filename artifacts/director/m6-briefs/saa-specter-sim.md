# Task SAa: The Specter in the sim: live, its bomb's fixed fall, and its rearming

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist", "Goldens" and "X1's and X2's shapes". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 90 tool calls, a hard limit.**

This is the first of SA's three phases:
- **SAb**, after you: 0272's Attack-order rules, and the golden `syndicate_specter`;
- **SAc**: the client (the Specter's look, the Assembly's W in the panel) and the QA shots.

## Why
- **The design:** read these as they stand:
  - `factions/syndicate/units/specter.md`, all of it;
  - `systems/mechanics/aircraft_landing.md`: `> Landed aircraft (every archetype)`, `> Landing archetypes > Vertical` and `> Rearming archetypes > Network base`;
  - `systems/combat.md > DoublyDisjointed` and `> AoEDamage`;
  - `factions/syndicate/structures/aerospace_assembly.md` and `factions/syndicate/structures/vault.md`.
- **The plan:** `artifacts/director/m6-plan.md > §B > SA: The Specter`: its Goal, Code and Acceptance. This brief wins where they differ:
  - D46 (the approach) and D48 (the Vault's queue) are built (R6);
  - 0272's rules are SAb's;
  - its tags are void.

## What's built
- **R6** (merged before you): the Network base. Read its Built entry in `artifacts/director/plan.md` ("R6 …").
  - `AmmoDef.rearm: Rearm::{Assigned, Network { service }}`.
  - `Sim::send_home` gives an aircraft whose ammo says Network an `Enter` into `Sim::network_base`, its nearest own Tunnel that lets it in by its air doors. With none, it circles.
  - The Vault's queue rearms it: one round per `rearm_ticks_per_ammo`, `Service::rearm`.
  - A Glider approaches an air door with `Mover::approach_to`, stops over it, descends for its `air_door_ticks`, and lifts straight up leaving.
  - An air unit descending into a destroyed Tunnel dies with it (Q0213).
  - R6's handoff for SA: the Specter's def needs `ammo: Some(AmmoDef { max: 1, rearm_ticks_per_ammo: 160, rearm: Rearm::Network { service: ObjectKind::Vault } })` (one bomb, so 160 frames is the doc's re-arming time), its `air_door_ticks` (24), and its landing.
- **The Specter's def** (`defs/syndicate/units/specter.rs`): a Glider, out of play. Its bomb has two placeholders:
  - it flies at a speed (`projectile_speed: Some(SU_PER_GU / 24.0)`), in place of the fixed fall (`UnitDef::bomb_fall`, named in its doc but not built);
  - it reloads (`reload_ticks: 150`), in place of rearming.
- **The Aerospace Assembly** (`defs/syndicate/structures/aerospace_assembly.rs`): its W, the Specter behind a Vault and a Chemical Plant, isn't live.
- **DoublyDisjointed attacks** (`combat.rs`, `combat/projectiles.rs`): at the end of Aiming the projectile launches to the locked location, and lands in phase 5e of its `lands_at` tick (`SimEvent`'s projectile).

## Goal
1. **The fixed fall:** a DoublyDisjointed attack can have its projectile land a fixed number of frames after release, whatever the distance (the Specter's 24).
   - The shape is yours: for example, the projectile's flight as `Speed(su per frame) | Fall(frames)`.
   - Every other projectile keeps its flight and its bytes in the hash.
2. **The Specter live:**
   - its bomb with the fixed fall: Damage 400 over the circle, AoERadius 80 su, Range 1 GU, turret 20° (the doc's placeholder stats);
   - ammo 1, rearming at the network (above), with no reload;
   - `air_door_ticks` 24, and the landing it needs at an air door;
   - Attack Ground;
   - the rest of its placeholder stats as the doc gives them.

   Remove the two placeholders above.
3. **The Aerospace Assembly's W,** the Specter, live, behind a Vault and a Chemical Plant.
   - Take the Specter off `SK_KINDS` in `defs/syndicate/tests.rs`, the kinds still out of play, and fix its doc.
   - ST2a may take the burrowed Transport off the same list: if it has merged, the list is empty, and the test can go.
4. **Lift-off and landing:** 24 frames each, during which it is an air unit that can be hit. Test it; build it if R6's door approach doesn't give it.
5. **Hash tags:** new state hashes only while present. If you need a new tag, take the next above the highest in its namespace, `Object` 44, `OrderKind` 51, `Behaviour` 39 (the phases running hold the ones below), and for the projectiles' own namespace, its next free number. Name what you used.

## Tests
- **The bomb:**
  - it lands 24 ticks after release, at its full range and at half of it;
  - a target that leaves the 80 su circle in time is missed;
  - Attack Ground works.
- **Out of ammo** after its bomb, it flies to the nearest own Tier 3 Tunnel, descends for 24 ticks, rearms in 160 ticks with a Vault, and comes out armed.
- **Hit while it lifts off or lands:** a Phantom shoots it over the door.
- **The Assembly:** W trains it with a Vault and a Chemical Plant, and is refused without either.
- **The ruleset:** `structural_diff` tests for the new fields.
- **Goldens:** none moves (`cargo test --workspace --test sim_golden`). Say so if one does: a game with an Aerospace Assembly may.
- **Checks:**
  - `cargo test -p sc_sim --lib`;
  - the test programs with the air, projectile and Syndicate tests (`grep -lE 'air|projectile|syndicate' crates/sim/tests/sim_*.rs`);
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Check `git log --oneline -10 master` at your start, and `artifacts/director/plan.md > In progress`.
- **R7** (the targeted deploy): `vehicle_deploy.rs`, `deploy.rs`.
- **ST2a** (the Transport's burrowing), if it is running: `vision/hidden.rs`, `defs/units/bases.rs`, the Transport's defs.
- **OD** (one constructor for `Object`), if it hasn't merged: new `Object` state goes in its constructor once it has.

## Don't
- **SAb's parts:** 0272's rules, which cover what happens to an Attack ordered while unarmed, after its bomb, and with no Tunnel, and the golden `syndicate_specter`.
- **SAc's:** the client.
- **R6's rules:** the network's services, and the door approach. Use them; change them only if a test of yours proves a bug, and say so.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** once the core builds and its tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 8 lines:
- the fixed fall's shape;
- the Specter's def, and the placeholders left;
- the Assembly's W;
- lift-off and landing;
- the tags you used;
- placeholders for the Director to file as questions;
- **a handoff for SAb:** where 0272's three hooks go, and anything R6's handoff got wrong.

Commit in your worktree: `Specter: live, with its bomb's fixed fall and its rearming in the network (the sim)`.
