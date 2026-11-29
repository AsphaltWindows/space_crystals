# Task R6: The Network base (rearming inside a network), and the glider's approach to an air door

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist", "Goldens" and "X1's and X2's shapes". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 100 tool calls, a hard limit.** This is a mechanic phase, in the sim only, before the slice SA (the Syndicate's Specter). Build no Specter here: SA gives it its numbers, its bomb, its attack-order rules (0272) and its panel.

## Why
- **The design:** read these as they stand:
  - `systems/mechanics/aircraft_landing.md`: `> Landed aircraft (every archetype)`, `> Landing archetypes > Vertical` (a Glider at a tunnel's air door), and `> Rearming archetypes`, both the Assigned base and the Network base;
  - `factions/syndicate/structures/vault.md`, and `factions/syndicate/units/specter.md` (for what SA will compose, not to build);
  - the change entries 0424 (network services side by side), 0428 part 5 (the Dragonfly lands "as the Specter at an air door"), 0473 and 0474 (the landing doc; a Specter landing through the door of a Tunnel that is destroyed dies with it).
- **The audit:** `artifacts/director/x4-mechanics-audit.md > 2. The mechanics docs against the code > Aircraft landing and rearming`, and its §5 candidate "Ammo against its base".

## What's built
- **Ammo** (GH1, GH2):
  - `AmmoDef { max, rearm_ticks_per_ammo }` (`UnitDef::ammo`; only the Hornet has one);
  - `Object::aircraft: Option<AircraftState { ammo, base }>`, where `base` is always an Airfield;
  - the last round fired puts the aircraft in `emptied`, and `Sim::send_home` (`sim/aircraft.rs`) gives it `OrderKind::ReturnToBase` in place of its orders, only while it has a base;
  - `landing::rearm` (`landing.rs`) rearms an aircraft down on a slot, one round per `rearm_ticks_per_ammo`;
  - `aircraft::may_fire` holds fire while out of ammo or landed.
- **The landing capability** (R1a, R1b, R3a): `Object::landing: Option<Landing { at: Spot, descent, rearm }>`, with `Spot::{Structure, Field, Runway}` and no door; `LandingDef` (`UnitDef::landing`); `Sim::step_landings`. A Glider lands through `Mover::approach_to` and `is_over` (`mover/flight.rs`; `movement/approach.rs`: `holds`, `stale`).
- **The air doors** (SD), a separate path inside Enter:
  - `UnitDef::air_door_ticks` (the Phantom 16, the Prism 32), and `network::uses_air_doors` (any Air transit);
  - `orders/enter.rs`'s `air_door()`: `begin` and `run` fly to the door with a plain `go_to(MoveGoal::Point(door))`;
  - `Sim::fly_in` (`sim/network/entries.rs`): over the door and with the door free, `air_in` is set, `Enter::descent` steps, then `go_in` and `take_off_map`;
  - leaving: `Mover::rise` at the exit door (`sim/network/ejects.rs`).
- **The network's services** (`network/services.rs`, SB and SN):
  - two queues, the Vault's and the Null Chamber's, side by side, each first come, first served by `(owner, held.since, id)`;
  - the Vault (`VaultDef { slots }`, 2 a Vault, summed over the owner's operating Vaults) serves only the Shadebringer's refill (`waits_for_vault`);
  - **R5** (merged before you) has just changed that refill to a drain pool. Read its handoff in `artifacts/director/plan.md`.
- **Entering the network:** `Sim::take_off_map` wipes orders, the mover and the attack. It leaves `aircraft` and `landing` as they are.
- **The Specter's def** (`defs/syndicate/units/specter.rs`): a Glider, out of play, with no ammo, landing or air-door time yet.

## Goal
1. **The rearming archetype as a parameter** of the ammo: Assigned (today's, the Hornet's: it names it explicitly and is unchanged) or Network, naming the service structure that rearms it (the Vault).
2. **The Network base,** for an aircraft whose ammo says Network:
   - **Out of ammo** (where `send_home` acts today), it flies to the **nearest** own structure it can land in: a Tunnel whose air doors let it in, by the network's existing rules (`lets_in`, the air doors). It descends through the door and enters, in place of its orders. **With none,** it is given nothing and circles where it is.
   - **Inside,** the service rearms it: `rearm_ticks_per_ammo` × the missing ammo, in that service's queue. A Vault's slots serve the Shadebringers and the aircraft in one queue, first come, first served. A unit served for two needs (a pool and ammo) takes one slot. **Its rearming progress** is held state: hash and save it only while present.
   - **No service:** it lands anyway, and waits inside unarmed until a Vault is built, which then rearms it.
   - **Its orders on entering are wiped** (`take_off_map`, already), and it stays inside.
3. **The glider's approach to an air door** (the landing doc's Vertical, a Glider at a tunnel air door; 0428 part 5):
   - a Glider entering through an air door approaches it as at an Airfield slot (`approach_to`, then the descent once `is_over`), at IdleSpeed, and stops over the door while it descends;
   - leaving, it lifts straight up and leaves at IdleSpeed.
   - Other units' door entries (the Phantom, the Prism) are unchanged.
4. **Destroyed with its structure** (0474, and the doc's "Landed on a structure that is destroyed"):
   - an aircraft descending through a door when its Tunnel is destroyed is destroyed with it;
   - one already rising out of a door escapes.
   - If SD built this, a test proves it; if not, build it.
5. **Out of scope, SA's:** the doc's Network-base rules about Attack orders ("Ordered to attack while unarmed", "After its attack", ignoring Attack orders with no structure to land in), 0272, and the Specter's numbers.

## Hash tags
New `Object` or held state hashes only while present. If it needs a new tag, take the next above the highest in its namespace (`Object` 40, `OrderKind` 47, `Behaviour` 35: GMa holds 38, 45 and 33, and R5 may hold 39, 46 and 34). Name what you used in your report.

## Tests
Give a test kind (the Specter, say, through `test_defs`: R4's `crates/sim/src/stock/tests.rs` is an example) ammo with the Network archetype, a landing and an air-door time, and test:
- **the return:** out of ammo, it flies to the nearest of two own Tier 3 Tunnels, approaches its door at IdleSpeed, stops over it, descends and enters;
- **no Tunnel:** it is given nothing, and circles;
- **the rearm:** with a Vault, rearmed in `rearm_ticks_per_ammo` × the missing ammo. With no Vault, it waits unarmed, and a Vault built later rearms it. A Shadebringer refilling and the aircraft share the Vault's slots in arrival order;
- **destroyed with its Tunnel:** descending, destroyed; rising out, escapes;
- **unchanged:** the Hornet's return and rearm, and the Phantom's and the Prism's door entries.

Also:
- **The ruleset:** `structural_diff` tests for the new structural fields.
- **Goldens:** none moves (`cargo test --workspace --test sim_golden`). The Assigned base, the Phantom and the Prism keep their bytes.
- `cargo test -p sc_sim --lib`; the test programs that hold the aircraft, network and Phantom tests (`grep -lE 'aircraft|network|phantom' crates/sim/tests/sim_*.rs`); `cargo fmt --all -- --check`; and `cargo clippy --workspace --all-targets -- -D warnings`.

## Don't
- **The Specter's entity:** its def's numbers, its bomb, `bomb_fall`, 0272's rules, the Aerospace Assembly's W, and the client. Give its def nothing in this phase: your tests set what they need.
- **The Assigned base's behaviour** (the Airfield, `ReturnToBase`, `Rebase`).
- **R5's drain pool:** add to the Vault's queue without changing how it refills.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 10 lines:
- the archetype parameter and the Hornet's def;
- the return, the nearest structure, and "none";
- the rearm in the Vault's queue, and its state's hash;
- the glider's door approach, and what is unchanged for the Phantom and the Prism;
- destroyed with the Tunnel: built or proven;
- **a handoff for SA:** what the Specter's def needs to name, and where 0272's Attack-order rules would hook in;
- anything the docs don't settle, as a placeholder for the Director to file.

Commit in your worktree: `Aircraft: the Network base (rearming inside a network); a glider's approach to an air door`.
