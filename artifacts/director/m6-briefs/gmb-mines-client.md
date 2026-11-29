# Task GMb: The Twister's mines in the client

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work". Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 60 tool calls, a hard limit.** This is a client phase (`crates/game`). The sim's mines are built and merged: change nothing in `crates/sim` but a read-only accessor, if one is needed. QA screenshots are a separate pass after you: take none.

## Why
- **The design:** read these as they stand:
  - `factions/gdo/units/twister.md > Mines` and its placeholder stats;
  - `systems/mechanics/spawned_objects.md > Deployed object`;
  - `systems/controls/selection.md > Priority tiers`;
  - the change entry 0426, part 1: the mine is selectable by its owner, with an empty command panel; Unit Control 0; Groupable true.
- **The plan:** `artifacts/director/m6-plan.md > §B > GM: The Twister's mines`, its client items.

## The sim (merged: GMa and GMa2)
- **Lay Mine:** `OrderKind::LayMine(Vec2)`, the point in su. The gate refuses it with `LacksAbility`, or with `StockEmpty` when the stock is empty. Every Twister of a group lays one (`Placeholder (Q0210 point 1)`).
- **Buy Mine:** the existing `Ability::Buy` with the stock's item (`PanelCommand::Buy(item)`), refused as `StockFull` once the mines held, under way and waiting fill the 3 (R4's queued rule).
- **A stock of mines:** `sc_sim::combat::mines::carried(kind)` is `Some` for a type whose `StockDef::item` has `ObjectDef::mine`.
- **The mine:** `ObjectKind::Mine`, 16×16, HP 40, `selectable` and `groupable`, and not a structure. The sim hides it from enemies (`Hiding::of`), so an enemy's client never has it. `Object::fuse` is `Some(tick)` once it is set off, and its blast arrives as a `SimEvent::Blast` whose `attacker` is the mine.
- **The client already has:**
  - the mine's kind module (`crates/game/src/kinds/gdo/mine.rs`, GK's placeholder look);
  - a placeholder row for LayMine in `command_ui/orders.rs` (a point mark in Move's colour);
  - the Twister's greyed R and F (`kinds/gdo/twister.rs`: `planned: &[(3, Planned::LayMine), (7, Planned::BuyMine)]`; `Planned::{LayMine, BuyMine}` in `command_ui/interface/templates/planned.rs`).

## Goal
1. **The Twister's R and F, live:**
   - **R Lay Mine:** awaits a target point anywhere and gives `LayMine(point)`. It greys with the gate's reason (`StockEmpty`) when the stock is empty.
   - **F Buy Mine:** gives the Buy. It greys with `StockFull` when the stock is full.
   - **How:** generalize the stock part (`command_ui/interface/templates/parts.rs`, `fn stock`, which today serves only a stock whose item is on a leash, the Drone Operator's) so a stock of mines gets Lay Mine in R and Buy in F. Read it by `mines::carried`, not by the Twister's kind.
   - Remove `Planned::{LayMine, BuyMine}`, and the Twister's `planned` entry.
2. **The mine in the client:**
   - **Selectable by its owner, its own selection group:** groups are by kind already (`selection/pick.rs`, `group_type`), so check rather than build.
   - **Box selection:** the design says a mine is selected "like a unit", so it goes in the own-units tier of `selection.md > Priority tiers`. If including mines in a box with the army reads badly against the doc, mark a placeholder and say so in your report.
   - **InfoPanel:** its name and HP. Its command panel is empty.
   - **The look:** its owner sees it; a fused mine (`fuse` set) looks set off: a placeholder look, such as a blinking or red mark.
   - **The blast** shows through the existing blast effect.
3. **The LayMine row:** keep the placeholder look in `command_ui/orders.rs`. The pointer while R awaits is Move over the ground, and Inactive where the gate would refuse the point, if any.
4. **The controls doc:** regenerate it, as m6-common says.

## Tests
- **Panels:**
  - the Twister's: R Lay Mine and F Buy Mine live with stock, R greyed with an empty stock, and F greyed with a full one;
  - the mine's: empty.
- **The panel snapshot** (`interface/tests/panels.snapshot.txt`, `SC_BLESS=1`): only the Twister's and the mine's rows change. Check the diff.
- **A click** with R awaiting gives `LayMine(point)`.
- **Box selection:** a box over own Peacekeepers and own mines selects them by the tiers' rule.
- `cargo test -p space_crystals`, `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets -- -D warnings`.

## Don't
- The sim's rules, and any other kind's panel or rows.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 8 lines:
- R and F, and the stock part's rule;
- the mine: selection, box tier, InfoPanel, look;
- the snapshot's changed rows;
- placeholders for the Director to file as questions;
- **a handoff for the QA pass:** the scene and key presses for the shots of a minefield as its owner and as the enemy see it, a selected mine's InfoPanel, and the Twister's R and F with three buys queued.

Commit in your worktree: `Mines: the client (the Twister's R and F, the mine's selection, panel and look)`.
