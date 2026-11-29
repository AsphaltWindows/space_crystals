# Task R5: One drain pool for the Shadebringer's toggles, a table of ground fields, and one rule for who sees a field

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist", "Goldens" and "X1's and X2's shapes". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 90 tool calls, a hard limit.** This is a refactor with one behaviour change (0468), before the slice SC (the Shadebringer's Cover, smoke). Build no smoke behaviour here.

## Why
- **The design:** read these as they stand:
  - `systems/mechanics/energy_and_effects.md > Drain toggle` and `> Ground fields`;
  - `factions/syndicate/units/shadebringer.md`: its toggles, trail rules, charges and recharging, and placeholder stats;
  - `factions/syndicate/structures/vault.md > Throughput`;
  - the change entries 0468 (one shared tank), 0483 (the doc's Drain toggle and Ground fields) and 0425 (the trail rules).
- **The audit:** `artifacts/director/x4-mechanics-audit.md > 2. The mechanics docs against the code > The Drain toggle and Ground fields`, and its §5 candidates "The drain pool" and "Ground fields".

## What's built (M6-SB)
- **The tanks** (`crates/sim/src/patches.rs`):
  - state: `Tank { used, on, laid }`, with `used` in fixed point and 0 for full, and `Tanks { sludge, smoke }` (`Object::tanks`, the `TanksCapability` row, Object tag 24; each tank hashed only while it isn't full and off);
  - def: `TankDef { lays, capacity, drain, refill, life, width, slow }` (`crates/sim/src/defs/units/tanks.rs`), with `UnitDef::tanks: &[TankDef]`;
  - the Shadebringer (`defs/syndicate/units/shadebringer.rs`) has one: Sludge, capacity 100, drain 10/s, refill 5/s, life 10 s, width 48 su, slow 0.4 for 2 s after;
  - `patches::lay` drains and lays, and an empty tank switches its toggle off. `patches::switch` applies a press, and the gate's `check_charged` refuses an empty one (`Reject::TankEmpty`);
  - the Vault's refill is `network/services.rs` (`vaults`, `waits_for_vault`) and `patches::refill_tanks`. Entering the network switches the toggles off (`sim/network.rs`, `take_off_map`).
- **The smell:** `patches::def_of(kind)` reads every patch's numbers (its slow, its duration) from the Shadebringer's tank def by name. A second layer, or smoke, would need more such code.
- **The toggles:** `Ability::Sludge { on }` and `Ability::Cover { on }` (`command.rs`; `Ability::toggle()` maps each to its `PatchKind`). Cover is refused today (`LacksAbility`): no type has a smoke tank.
- **The fields:**
  - the patches (`Patches`, `Patch { kind, by, centre, radius, until }`; Sim tag 4; in a patch = its centre within the radius);
  - Shroud's cloud (`shroud.rs`: channelled, with a linger from `tuning/spells.rs`). Its sim stays as it is: one sim model for all fields comes after M6.
- **The client:**
  - the gauge: `HpBar::tanks` (`crates/game/src/combat_effects.rs`, `tank_bars`), drawn in `combat_effects/draw.rs`, one bar per tank;
  - **who sees a field:** `patches_view.rs` draws a whole sludge disc when its centre's tile is Visible to the local player (the filter in `sludge_discs`). `shroud_view.rs` draws the cloud's haze tile by tile, over the tiles Visible to the player. 0483 makes the second the rule for every field.

## Goal
1. **One drain pool** (0468, and the doc's Drain toggle):
   - the def: a pool per unit type (its size, whether it starts full, its refill inside a network with a Vault, its minimum charge to switch on) and its toggles, each naming the field it lays and its drain per second;
   - the state: one charge for the pool, and each toggle's on and last laid point;
   - each toggle that is on drains its own rate, so two drain twice as fast, and an empty pool switches every toggle off;
   - the Shadebringer's pool, by 0468: 200, starting full, 10/s per toggle on, a refill of 10/s with a Vault, and any charge to switch on. Its def lists the Sludge toggle only: SC adds Cover's;
   - the Vault refills the pool, and entering the network switches every toggle off, as now.
2. **A table of ground fields by kind** (`PatchKind`), in place of the numbers in the tank def:
   - each kind's def holds its radius, its life, its linger if any, and its effect: the sludge's slow and the bases it slows;
   - `def_of`'s lookup through the Shadebringer goes. `slow`, `slows`, `slow_duration` and the laying read the field's def by its kind;
   - **smoke's row:** the radius and life of `shadebringer.md`'s Cover, with no effect. SC adds smoke's effect;
   - the table is visible to the ruleset as the other defs are: numbers are def numbers, and a structural part (which kinds exist, which bases a slow takes) gets m6-common's `structural_diff` test.
3. **One rule for who sees a field** (0483): a field shows to each player over the tiles Visible to them, and nowhere else.
   - **One function** in the client, which `patches_view.rs` and `shroud_view.rs` both use: the tile test, with no fog meaning every tile.
   - **The sludge is drawn per tile,** clipped to the Visible tiles, as the haze is, instead of whole discs by their centre.
4. **One gauge** (0468's UI): the pool's bar in place of the tank bars, lit while any toggle is on.
5. **Unchanged:**
   - **The abilities:** keep `Ability::Sludge { on }` and `Ability::Cover { on }`. A press names its toggle by the field it lays (`Ability::toggle()`), so the commands, the replays' JSON and the panel's slots don't change.
   - **Hash tags:** the pool keeps Object tag 24, hashed only while it isn't full with every toggle off. If you need a new tag after all, the next free ones are `Object` 39, `OrderKind` 46 and `Behaviour` 34; name them in your report.

## Tests
- **0468's Verification,** in the sim's tests:
  - with only Sludge on, a full pool lasts 20 s;
  - with two toggles on, it lasts 10 s, and then both switch off;
  - inside the network with a Vault, an empty pool refills in 20 s;
  - either toggle switches on with any charge left.

  The Shadebringer has one toggle until SC, so give a test type a second, laying smoke, through `test_defs` (R4's stock tests are an example: `crates/sim/src/stock/tests.rs`).
- **The sludge's tests** (`crates/sim/tests/sludge/`) pass. Change a number in them only where 0468 changes it, and list those changes in your report.
- **Shroud's tests** (`crates/sim/tests/shroud/`) and the client's (`patches_view/tests.rs`, `shroud_view/tests.rs`) pass.
- **The client rule:** a test that a sludge patch over the edge between a Visible and an Explored tile is drawn over the Visible one only. Another that a patch whose centre is out of sight shows the part of it that lies on a Visible tile.
- **The ruleset:** `structural_diff` tests for the new structural fields.
- **Goldens:** `syndicate_sludge` moves with 0468: re-bless it alone, in its own commit, and give its old and new hashes and why it moved. `cults_shroud` and every other golden stay unchanged: `cargo test --workspace --test sim_golden`.
- **The panel snapshot** (`crates/game/src/command_ui/interface/tests/panels.snapshot.txt`) is unchanged: Cover stays planned.
- `cargo test -p sc_sim --lib`; the sludge, shroud and golden test programs (`grep -l 'sludge\|shroud' crates/sim/tests/sim_*.rs`); `cargo test -p space_crystals`; `cargo fmt --all -- --check`; and `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
- **GMa** (the Twister's mines, sim): `defs.rs` (`ObjectDef::mine`), a new row in `sim/capabilities.rs` (Object tag 38), `vision/hidden.rs`, `orders/registry.rs`, the Twister's def. Keep to your rows of shared files.
- **CF1** (client): `combat_effects.rs`'s `passenger_pips`, `command_ui/resolution/pointer.rs`, the Relay's placeholder marks. In `combat_effects.rs`, change only the tank bars.

## Don't
- **SC's parts:** the Cover toggle in the Shadebringer's def, smoke's effect on sight, the Scan, smoke's look, and `Planned::Cover`.
- **Shroud's sim** (`shroud.rs`, `combat/damage`'s absorb): only its client view takes the shared rule.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 10 lines:
- the pool's shape (def and state) and its hash;
- the fields table: where it lives, its rows, and how the ruleset sees it;
- the client rule and the gauge;
- the tests' changed numbers, and the golden's old and new hashes;
- **a handoff for SC:** how to add the Cover toggle and smoke's effect;
- anything the docs don't settle, as a placeholder for the Director to file.

Commit in your worktree: `Shadebringer: one drain pool (0468); a table of ground fields; one rule for who sees a field (0483)`.
