# Task GMa: The Twister's mines, in the sim

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist", "Goldens" and "X1's and X2's shapes". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 100 tool calls, a hard limit.** This is the sim's half of GM. The client is GMb's, after you: build no panel, row or drawing.

## Why
- **The design:** read these as they stand:
  - `factions/gdo/units/twister.md > Mines`, and its placeholder stats;
  - `systems/mechanics/spawned_objects.md`, the sections `> Stock and purchase`, `> Common rules for spawned objects` and `> Deployed object`;
  - the change entries 0426 (four placeholders replaced), 0457 (the mine's sight and armour, the Twister's TargetType) and 0481 (the mechanics doc).
- **The plan:** `artifacts/director/m6-plan.md > §B > GM: The Twister's mines` (its Code list, Acceptance and Owns), with T89 and T90 (`> §D`). This brief is newer, so it wins where they differ. Since the plan, the refactors and R4 have landed (below).

## What's built
- **The stock and its queued buying** (R4, `474b670a`): `StockDef::purchase` with `PurchaseRule::Queued`. A Buy goes through `stock::refusal`, `Ability::Buy` and the gate, with no other code.
- **The mine's kind** (GK): `ObjectKind::Mine` and `Category::Mine`, in `crates/sim/src/defs/gdo/mine.rs`. Its SightRange and armour still carry placeholder marks. 0457 gives SightRange 1 grid unit, PointArmor 12 and FullArmor 12: set them, and cite 0457 in place of the marks.
- **The Twister** (`defs/gdo/units/twister.rs`): no stock yet. If a placeholder mark for its TargetType is still there, replace it with 0457's citation.
- **How to add things, since the refactors:**
  - **An order kind:** a row in `order_registry!` (`crates/sim/src/orders/registry.rs`) with its facts, and its `impl Steps` in a module of its own. `orders/thrust.rs` is an example.
  - **A piece of `Object` state:** a `Capability` row in `crates/sim/src/sim/capabilities.rs`, in hash order.
  - **A number of a kind:** a field of its def, which the logic reads (m6-common's checklist).
- **Domains:**
  - `combat::kind_domain` gives a kind's `UnitDef::domain()`. `combat::object_domain` gives that too, except that a landed aircraft is Ground and a falling paradrop unit is Air.
  - The bases are in `defs/units/bases.rs`: the HoverVehicle's domain is Ground, the HoverCraft's Air, and the burrowed Transport's base's Underground.
- **Area damage** (`combat/area.rs`: `Blast`, `strike`, `hits_domain`): a Ground blast hits Ground and Underground objects, never Air. It has no owner filter, so friendly fire is on, and it hits hidden objects too.
- **Hiding** (`vision/hidden.rs`, `Hiding::of`): one arm per hidden kind. The owner sees it; the enemy's vision never shows or records it.
- **Defeat** (`economy/defeat.rs`): only structures count, so a player with only mines left is already defeated. Test it; change nothing.

## Hash tags
The next ones above the highest: `Object` **38** (the mine's state) and `OrderKind` **45** (`LayMine`). If a behaviour needs one, `Behaviour` **33**. Name what you used in your report.

## Goal
1. **The Twister's stock:** item `Mine`, the numbers of `twister.md > Mines`, and `PurchaseRule::Queued`. From 0 mines, three presses pay 75 Space Crystals at the presses, and the mines arrive at 5, 10 and 15 s.
2. **Lay Mine** (`OrderKind::LayMine` at a point, which a press of R gives, in GMb):
   - the Twister drives to the point and stops for the laying time;
   - then the mine stands there, and the stock holds one fewer;
   - the gate refuses it with an empty stock;
   - a Shift-queued order runs after it.
3. **The mine, a Deployed object:**
   - **What it is:** its owner's object, not a structure, using no Unit Control, selectable by its owner, and hidden from enemies.
   - **Its numbers:** a def part (`ObjectDef::mine`, say): the trigger radius, the delay, the Damage and the AoERadius.
   - **The trigger (0426 part 2):**
     - an enemy unit within the radius sets it off if its kind's domain (`kind_domain`) is Ground, and it isn't on a hover base. Units only: `kind_domain` gives Ground for any kind without a unit def, so a structure or another mine must never set one off;
     - read the hover bases by base, not by kind;
     - a landed aircraft is neither infantry nor a vehicle, so it never sets one off: don't use `object_domain` here;
     - a burrowed Transport (Underground) passes over a mine; a surfaced one sets it off.
   - **The fuse:** the delay after its trigger, the mine explodes through `combat/area.rs` as a Ground blast. Friendly fire is on, and air is never hit. Then it is gone.
   - **Destroyed by damage:** it is removed without exploding (0426 part 3).
   - **Its state** (the fuse, and anything else): `Object` tag 38, hashed and saved only while present.
4. **The ruleset:** the new numbers are def numbers. Each new structural field gets m6-common's `structural_diff` test.

## Tests
- **0426's Verification, the sim's side:**
  - lay a mine: the stock drops, and the mine stands at the point after the stop;
  - a Colonists Drone (a HoverVehicle) drives over a mine, and nothing happens;
  - a Recruit walks in: the mine explodes 8 frames later, and a Drone in the radius takes damage;
  - a mine killed by area fire disappears without a blast. Work out how many grenades a Grenadier's Attack Ground needs at armour 12/12, size the test by it, and give the number in your report;
  - a player with only mines left is defeated;
  - three presses from 0 mines, as in Goal 1.
- **0457's Verification:**
  - the owner sees a 1 GU circle around a laid mine, and the enemy's vision never shows it;
  - Peacekeepers shooting a mine do the minimum damage per hit. No player can see a mine yet (0267: detection comes later), so give the order through the test harness.
- **Unchanged:** the Drone Operator's tests and the golden `gdo_drones`.
- **A new golden,** `gdo_mines`: a mine laid, triggered, and exploding. No other golden moves.
- **Perf:** a new `mines_perf`, with 100 mines under a crowd of 200 units. Give its mean and p99 beside `movement_perf`'s, both measured on your build and on master's.
- **The computer players' games** are unchanged: none of them has a Twister.
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Don't
- **The client** is GMb's: the Twister's R and F, the `LayMine` row, and the mine's panel and selection.
- **Read-only:** `combat/area.rs` (use it) and `stock.rs` (R4's).
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 10 lines:
- laying, and the mine: hidden, selectable, not a structure;
- the trigger, the blast, destroying one, and the grenade count;
- the tags you used;
- the golden, perf, and the computer players' games;
- **a handoff for GMb:** the order's payload; how the client tells a stock of mines (for R's slot); and what the client needs to show a mine;
- placeholders for the Director to file as questions;
- a note for ST2: the burrowed Transport and mines.

Commit in your worktree: `Mines: the Twister lays them; triggered, they blast (the sim)`.
